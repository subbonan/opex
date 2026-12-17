<p align="center">
  <img src="assets/opex-icon.png" alt="Opex" width="160" />
</p>

<h1 align="center">Opex v3.2</h1>

<p align="center">
  <img src="https://img.shields.io/badge/version-v3.2-orange.svg" alt="Opex v3.2" />
  <img src="https://img.shields.io/badge/base-VODKA%20v0.7.7-blue.svg" alt="VODKA v0.7.7 base" />
  <img src="https://img.shields.io/badge/build-LLVM%20PGO%20%2B%20Fat%20LTO-purple.svg" alt="LLVM PGO + Fat LTO" />
  <img src="https://img.shields.io/badge/license-GPL--3.0--or--later-green.svg" alt="GPL-3.0-or-later" />
  <img src="https://img.shields.io/badge/platform-Windows%2011%20x64%20D3D12-brightgreen.svg" alt="Windows 11 D3D12" />
</p>

**Opex** is a performance-focused Windows D3D12 compatibility runtime (`GPL-3.0-or-later`) tuned for modern **NVIDIA RTX (SM 6.2–6.6, DXR 1.2)** and high-throughput streaming on Windows 11 x64.

> **This repository contains no title files, proprietary code, or assets.** You must supply your own legal files. This project is independent and is not affiliated with or endorsed by any title developer or publisher.

---

## What's New in Opex v3.2

**Opex v3.2** rebases cleanly onto [`skuza-oss/vodka`](https://github.com/skuza-oss/vodka) **`v0.7.7`** (`6a4f304a` — Wave 1–3 CPU/GPU submit overhaul, `CopyBatch` G2, restored async-compute overlap, `StagedMemo`, `FlatBundleCache`, `TransientTableCache`, `4 MiB` copy slabs, `16 MiB` Geometry heaps, wait-free RT BLAS compaction, AVX2 audio/Opus, persistent DirectStorage cache, and `VSH5` shader cache), layers Opex's shader-compiler, rendering, stability, and memory improvements on top, absorbs three verified community fixes, and ships as a **matched single-CGU Fat LTO + LLVM PGO** Windows x64 binary (`OPEX-BUILD-ID:v3.2-9f7b8baa;`).

### Key Opex v3.2 Additions (Beyond Stock `VODKA v0.7.7`)

1. **Native SM 6.2 `half` (`FP16`) Shader Lowering (`LARP_FP16_FULL`, ON by default on capable RTX adapters; `=0` disables):**
   - Lowers GFX10 scalar and packed 16-bit float ops (`v_add_f16`, `v_sub_f16`, `v_subrev_f16`, `v_mul_f16`, `v_pk_add_f16`, `v_pk_mul_f16`) to native DXIL `half` (`NATIVE_LOW_PRECISION`) on GPUs reporting `D3D12_OPTIONS4::Native16BitShaderOpsSupported`.
   - Integrated directly into `v0.7.7` `TranslatorPolicy`, `EffectiveSettings`, and `VSH5` cache separation so toggling `LARP_FP16_FULL=0|1` never mixes incompatible cache entries.
2. **Wave 1 & Wave 3 DXIL Compiler Passes (`dd42e0c6`):**
   - Bypasses redundant `f16` pack/mask sequences and keeps float-only CBV rows typed as `float` with late load reuse, trimming unnecessary bitcasts and register pressure in hot shaders.
3. **5 Native Recording Workers + 4-Way Lighting & Phase-11 Async Splits (`08809f4f`):**
   - Enables 5 native recording workers with 4-way lighting and phase-11 splits alongside native async compute by default, plus A1-before-A2 synchronization (`#3666`) to prevent shoreline flicker.
4. **NVIDIA 1-Frame Material Color-Flicker Fix (`#2396` / `#3213`) & Readback Seqlock Hardening (`9a996bf9`):**
   - Applies the dynamic `USER_ZERO` row-index workaround on NVIDIA promoted graphics CBV rows while keeping root promotion and compute paths intact.
   - Hardens readback upload snapshots against concurrent landing races.
5. **Rendering, Shadows, Reflections & Stability Fixes (`4f315574`, `3512f7af`, `0e4a6060`):**
   - Local shadow isolation (`#3392`), reflection/half-res shadow refinements (`#2259`, `#3543`, NVIDIA `-Od` variant `191ecaed`), NVIDIA ping-pong exchange handling, `nvprofile --mb 2048` (`#1124`).
   - Eager clean-state reuse, packed descriptor counters (`#3432`), and thread-affine allocators (`#3474`).
   - Texture-page `MEM_DECOMMIT`, early commit-pressure guard, and prewarmed open-world PSO keys while keeping `v0.7.7` VRAM pools intact.
   - Per-barrier CFG reachability analysis (`#5513`), cold-branch fault-ring `URem` hoist (`#5518`), device-local `DEFAULT` VRAM RT counts (`#2335`), and 4-byte heap-word SRV offsets (`#6846`/`#6847`).
6. **Verified Community Fixes Absorbed (`0bb0634d`, `804f064c`, `b2e33a46`):**
   - **#3847 (`life2015`):** Normalizes 9-sample wide local shadow visibility before packing the atlas byte.
   - **#3816 (`HombaGay420`):** Junction-aware NVIDIA `DXCache` view detection when cache folders are relocated via directory junctions.
   - **#3656 (`amazedturnip`):** Preserves urgent message logging and flush ordering (`continue` instead of `break`).
7. **Matched Single-CGU Fat LTO + Open-World & Indoor LLVM PGO:**
   - Both PGO instrumentation (`-Cprofile-generate`) and final production (`-Cprofile-use`) are built with identical `lto = "fat"` + `codegen-units = 1` (`100% cgu.0` symbol match), trained with post-startup counter resets across both dense open-world driving (up to `14,494 draws/frame`, `10,403` RT BLAS compactions) and 4K indoor workloads.

---

## Verified Hardware Benchmarks

**Test System:** Intel Core i5-14600KF · **NVIDIA RTX 4070 Ti SUPER 16 GB** (Driver `610.88`) · Windows 11 x64 · NVMe SSD (`C:`) · **3840×2160 Native (4K)** · 60 FPS Cap · Upscaler OFF · Frame Generation OFF · Reflex OFF · High BVH & Soft Shadows · Warm isolated caches · GPU idle `≤ 2%` preflight.

### Head-to-Head Alternating ABAB (4K Native, Matched `+15–90 s` Scene Window, 30 vs 30 Windows)

| Build | Mean FPS | Median (`p50`) | `p95` | `p99` | CPU Prep | Errors / Dropped |
|---|---:|---:|---:|---:|---:|---:|
| Stock `VODKA v0.7.6` *(historical baseline)* | `46.96 FPS` | — | — | — | `6.50 ms` | `0` |
| Official Stock `VODKA v0.7.7` *(LLVM PGO)* | `49.75 FPS` | `20.08 ms` | `21.48 ms` | `22.29 ms` | **`3.89 ms`** | `0` |
| **Opex v3.2** *(Matched Fat LTO + LLVM PGO)* | **`50.84 FPS`** | **`19.61 ms`** | **`20.89 ms`** | **`21.55 ms`** | `4.23 ms` | **`0`** |
| **Opex v3.2 vs Stock `VODKA v0.7.7` PGO** | **`+1.10 FPS (+2.20%)`** | **`−0.47 ms`** | **`−0.59 ms`** | **`−0.74 ms`** | `+0.34 ms` | **`0`** |
| **Opex v3.2 vs Stock `VODKA v0.7.6`** | **`+3.88 FPS (+8.26%)`** | — | — | — | **`−2.27 ms (−34.9%)`** | **`0`** |

- **Opex v3.2 Exact Frame Lows (`frames.csv`, matched `+15–90 s`):** **`1% low = 43.62 FPS`**, **`0.1% low = 36.85 FPS`** (`+1.73 FPS` on trimmed `1% low` and `+1.91 FPS` on trimmed `0.1% low` over mismatched Thin-LTO PGO).
- **Release Candidate `v3.2-9f7b8baa` Confirmation (2 clean hot 4K SSD runs after absorbing `#3847`, `#3816`, `#3656`):** up to **`51.36 FPS`** trimmed (`p95 20.81 ms`, `p99 21.46 ms`, `CPU prep 4.10 ms`, `1% low 42.69–43.94 FPS`, `0` errors / `0` `LOW MEMORY` / `0` dropped draws / `2,821` unit tests passed).

> **Tip (SSD Cache):** `v0.7.7+` introduces a persistent DirectStorage decoded-ZLIB cache (up to 8 GiB). Always keep your `LARP_CACHE_DIR` on an **NVMe / SATA SSD**, never on a mechanical HDD — placing the cache on an HDD can stall asset loading.

---

## Quick Start (Windows 11 x64)

1. Download **`Opex-v3.2-win64-pgo-lto.zip`** from the [Releases](../../releases) page and verify its SHA-256 checksum.
2. Extract to a folder on an **SSD** (can be used standalone or dropped into an existing `VODKA v0.7.7` runtime folder — replace `bin/larp.exe` / `vodka.exe` and `bin/shader-replace/`).
3. *(Optional, NVIDIA)* Supply your own `nvngx_dlss.dll` / `nvngx_dlssd.dll` in `bin/dlss/` if you want DLSS Super Resolution / Ray Reconstruction.
4. *(Optional, NVIDIA Administrator)* Increase the driver shader heap once per executable path:
   ```powershell
   .\bin\larp.exe nvprofile --mb 2048
   ```
5. Launch from your preferred launcher or CLI (`LARP_CACHE_DIR` on SSD recommended). Press **`F9`** for the performance overlay and **`F10`** for runtime settings.

---

## Useful Environment Variables

| Variable | Default | Description |
|---|---|---|
| `LARP_FP16_FULL` | `1` (RTX) | Native SM 6.2 `half` lowering (`0` disables, separate cache key) |
| `LARP_LAZY_PIPELINES` | `0` | Set `1` to defer non-drawn startup pipelines for fast boot |
| `LARP_LAZY_DRAWN_REPLAY` | `0` | Set `1` alongside `LARP_LAZY_PIPELINES=1` to preload previously drawn pipelines |
| `LARP_DSTORAGE_STORE_ZLIB` | `1` | Persistent DirectStorage ZLIB disk cache (`0` disables if cache must live on HDD) |
| `LARP_RESOLUTION` | *(from `settings.ini`)* | Override output resolution, e.g. `3840x2160` or `3440x1440` |
| `LARP_FRAME_RATE` | *(from `settings.ini`)* | Override frame cap, e.g. `60` |

---

## Building From Source

Requires Rust `1.98.1` (`x86_64-pc-windows-msvc`), MSVC Build Tools `14.41+`, Windows SDK `10.0.22621.0+`, and release `dxc.exe` (`1.8.2502.11+`):

```powershell
cargo +1.98.1-x86_64-pc-windows-msvc build --locked --release --bin vodka --target x86_64-pc-windows-msvc
```

---

## Credits & License

Opex builds directly on open-source work from the wider community (`GPL-3.0-or-later`):
- **[`skuza-oss/vodka`](https://github.com/skuza-oss/vodka)** (`v0.7.7` base architecture, Wave 1–3 CPU/GPU submit pipeline, `CopyBatch` G2, `VSH5` cache, VRAM pools, AVX2 audio/Opus, `pgo-flush`).
- **Community PR contributors:** `shiroaki193` (`#3213`), `life2015` (`#3847`), `HombaGay420` (`#3816`), `amazedturnip` (`#3656`), plus authors of `#3392`, `#2259`, `#3543`, `#3666`, `#3432`, `#3474`, `#1124`.
- **Upstream & ecosystem contributors:** `vezlin1` (`#5513`, `#5518`), `ExzoTikStyle`, `Androtim`, `RicerBoy`, and `ka1qux`.

Licensed under **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**. See [LICENSE](LICENSE).
