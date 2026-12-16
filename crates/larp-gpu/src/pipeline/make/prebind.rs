//! Optional CPU-side startup experiment. Record just SetPipelineState on a
//! private direct list. Nothing here is submitted or shared with gameplay.

use std::sync::atomic::Ordering;
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};
use windows::Win32::Graphics::Direct3D12::{
    D3D12_COMMAND_LIST_TYPE_DIRECT, ID3D12CommandAllocator, ID3D12Device, ID3D12GraphicsCommandList,
};
use windows::core::Interface;

use super::{HostPipeline, Pending, startup_active};

const SLOW: Duration = Duration::from_millis(1);

/// Enabled by default in Opex v3.0 (opt-out with `LARP_PSO_PREBIND=0`) so newly
/// compiled startup and in-world graphics/mesh pipelines are finalized by the
/// driver on the background worker thread before their first gameplay draw
/// (Clancy 1.9.2 / bandaid).
pub(super) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        !std::env::var_os("LARP_PSO_PREBIND")
            .is_some_and(|v| v == "0" || v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("false"))
    })
}

fn eligible(pending: &Pending, compute: bool) -> bool {
    if startup_active() {
        pending.asked.load(Ordering::Relaxed) == u64::MAX
    } else {
        !compute
    }
}

// Drop the list before its allocator. Only successfully closed lists go
// back into the pool, at most one pair per concurrently recording worker.
struct Scratch {
    list: ID3D12GraphicsCommandList,
    allocator: ID3D12CommandAllocator,
    device: ID3D12Device,
}

fn exercise(
    idle: Option<Scratch>,
    pending: &Pending,
    p: &HostPipeline,
    elapsed: &mut Option<Duration>,
) -> Result<Scratch> {
    let mut owner: Option<ID3D12Device> = None;
    // SAFETY: the still-private PSO is alive throughout recording. Query its
    // actual device, including when the host is using a device interposer.
    unsafe { p.pso.GetDevice(&mut owner) }.context("PSO GetDevice")?;
    let device = owner.context("PSO GetDevice returned no device")?;
    let scratch = if let Some(scratch) = idle {
        ensure!(device == scratch.device, "PSO and prebind list have different devices");
        // SAFETY: exclusive ownership, last recording closed and never
        // submitted. Reclaim the allocator before reopening its only list.
        unsafe {
            scratch.allocator.Reset().context("allocator Reset")?;
            scratch.list.Reset(&scratch.allocator, None).context("list Reset")?;
        }
        scratch
    } else {
        // SAFETY: CreateCommandList returns an already open list.
        unsafe {
            let direct = D3D12_COMMAND_LIST_TYPE_DIRECT;
            let allocator: ID3D12CommandAllocator =
                device.CreateCommandAllocator(direct).context("CreateCommandAllocator")?;
            let list = device.CreateCommandList(0, direct, &allocator, None).context("CreateCommandList")?;
            Scratch { list, allocator, device }
        }
    };
    // A request may have arrived during setup. Close even an empty list.
    if eligible(pending, p.compute) {
        let start = Instant::now();
        // SAFETY: an open direct list and a live PSO of its device.
        unsafe { scratch.list.SetPipelineState(&p.pso) };
        *elapsed = Some(start.elapsed());
    }
    // SAFETY: exactly one close per open. SetPipelineState returns void,
    // so count a successful warm only if Close also succeeded.
    unsafe { scratch.list.Close() }.context("list Close")?;
    Ok(scratch)
}

#[derive(Default, Clone, Copy)]
struct Totals {
    attempts: u64,
    calls: u64,
    warmed: u64,
    failed: u64,
    slow: u64,
    set_time: Duration,
    max_set: Duration,
    worker_time: Duration,
}

impl Totals {
    fn add(&mut self, elapsed: Option<Duration>, success: bool, worker_time: Duration) {
        self.attempts += 1;
        self.failed += u64::from(!success);
        self.worker_time += worker_time;
        if let Some(time) = elapsed {
            self.calls += 1;
            self.warmed += u64::from(success);
            self.slow += u64::from(time >= SLOW);
            self.set_time += time;
            self.max_set = self.max_set.max(time);
        }
    }

    fn log(self) {
        tracing::info!(
            attempts = self.attempts,
            calls = self.calls,
            warmed = self.warmed,
            failed = self.failed,
            slow = self.slow,
            slow_us = SLOW.as_micros() as u64,
            set_us = self.set_time.as_micros() as u64,
            max_set_us = self.max_set.as_micros() as u64,
            worker_us = self.worker_time.as_micros() as u64,
            "PSO prebind: startup totals"
        );
    }
}

#[derive(Default)]
struct Pool {
    idle: Vec<Scratch>,
    active: usize,
    ended: bool,
    totals: Totals,
}

static POOL: LazyLock<Mutex<Pool>> = LazyLock::new(Mutex::default);

pub(super) fn record(pending: &Pending, p: &mut HostPipeline) {
    if !eligible(pending, p.compute) {
        return;
    }
    let idle = {
        let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
        if pool.totals.failed != 0 {
            return;
        }
        pool.active += 1;
        pool.idle.pop()
    };
    // A failed experiment must not turn a valid PSO into a failed make.
    let start = Instant::now();
    let mut elapsed = None;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        exercise(idle, pending, p, &mut elapsed)
    }))
    .unwrap_or_else(|_| Err(anyhow::anyhow!("prebind panicked")));
    let worker_time = start.elapsed();
    let (scratch, error) = match result {
        Ok(scratch) => (Some(scratch), None),
        Err(error) => (None, Some(error)),
    };
    let success = error.is_none();
    let mut dropped = None;
    {
        let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
        pool.totals.add(elapsed, success, worker_time);
        pool.active -= 1;
        // Post-startup: keep at most 2 warm scratch pairs for in-world mesh/graphics PSOs.
        let cap = if pool.ended { 2 } else { usize::MAX };
        if let Some(scratch) = scratch {
            if pool.idle.len() < cap {
                pool.idle.push(scratch);
            } else {
                dropped = Some(scratch);
            }
        }
    }
    drop(dropped);
    if let Some(error) = error {
        tracing::warn!(error = ?error, key = %pending.key(), "PSO prebind: disabling after failure");
    }
    if let Some(time) = elapsed {
        if success && let Some(trace) = p.bind_trace.as_deref_mut() {
            trace.prewarmed = true;
        }
        if time >= SLOW {
            tracing::info!(
                elapsed_us = time.as_micros() as u64,
                success,
                kind = if p.compute { "compute" } else { "graphics" },
                pso = format_args!("{:p}", p.pso.as_raw()),
                key = %pending.key(),
                blob = p.bind_trace.as_deref().map(|trace| trace.blob.as_str()),
                shaders = %p.name,
                "PSO prebind: slow SetPipelineState"
            );
        }
    }
}

/// Log startup prebind totals and trim excess idle pairs down to 2 warm pairs
/// for in-world newly compiled graphics/mesh pipelines.
pub(super) fn finish() {
    if !enabled() {
        return;
    }
    let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
    pool.ended = true;
    let excess = if pool.idle.len() > 2 { pool.idle.split_off(2) } else { Vec::new() };
    let totals = pool.totals;
    drop(pool);
    drop(excess);
    if totals.attempts > 0 {
        totals.log();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setup_failure_cancelled_bind_and_failed_close_have_distinct_counts() {
        let mut totals = Totals::default();
        totals.add(None, false, SLOW);
        totals.add(None, true, SLOW);
        totals.add(Some(SLOW), false, SLOW);
        totals.add(Some(SLOW / 2), true, SLOW);
        assert_eq!((totals.attempts, totals.calls, totals.warmed, totals.failed), (4, 2, 1, 2));
        assert_eq!(totals.slow, 1);
        assert_eq!(totals.max_set, SLOW);
        assert_eq!(totals.set_time, SLOW + SLOW / 2);
        assert_eq!(totals.worker_time, SLOW * 4);
    }
}
