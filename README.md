<p align="center">
  <img src="assets/opex-icon.png" alt="Opex" width="160" />
</p>

<h1 align="center">Opex v3.0</h1>

<p align="center">
  <img src="https://img.shields.io/badge/version-v3.0-orange.svg" alt="Opex v3.0" />
  <img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg" alt="GPL-3.0-or-later" />
  <img src="https://img.shields.io/badge/platform-Windows%2011%20x64%20D3D12-brightgreen.svg" alt="Windows 11 D3D12" />
</p>

**Opex** is a performance-focused Windows D3D12 compatibility runtime (`GPL-3.0-or-later`) tuned for modern **NVIDIA RTX (SM 6.2–6.6, DXR 1.2)** and high-throughput streaming on Windows 11 x64.

> **This repository contains no game files, code, or assets.** You must supply your own legal files. This project is independent and is not affiliated with or endorsed by any title developer or publisher.

---

## What's New in Opex v3.0

**Opex v3.0** rebases onto the modern promoted-binding, multi-threaded submission, and streaming architecture of [`skuza-oss/vodka`](https://github.com/skuza-oss/vodka) (`v0.7.6`) and layers Opex's unique shader-compiler, RT, VRAM, and CPU breakthroughs on top:

### Unique Opex v3.0 Additions (Beyond `Vodka v0.7.6` & Upstream)
1. **Native SM 6.2 `half` (`FP16`) Lowering (`LARP_FP16_FULL`, ON by default on NVIDIA RTX, `=0` disables):**
   - Lowers unmodified GFX10 scalar and packed 16-bit float arithmetic (`v_add_f16`, `v_sub_f16`, `v_subrev_f16`, `v_mul_f16`, `v_pk_add_f16`, `v_pk_mul_f16`) to native DXIL `half` (`SFI0` `NATIVE_LOW_PRECISION`) on GPUs reporting `D3D12_OPTIONS4::Native16BitShaderOpsSupported`.
   - Keyed cleanly into both `shader_cache` and `pipeline::manifest` so toggling `LARP_FP16_FULL=0|1` never corrupts caches.
2. **Per-Barrier `UAVMemoryFence` CFG Reachability Analysis (`#5513`, `vezlin1`):**
   - Computes view-aliasing CFG reachability per `s_barrier` so LDS-only compute barriers emit `GroupMemoryFence` without full-GPU `UAVMemoryFenceGlobal` stalls.
3. **Cold-Branch `memory()` Fault-Ring `URem` Hoist (`#5518`, `vezlin1`):**
   - Hoists fault-ring integer remainder & index math inside the cold missing-page guard branch, removing an integer division from every hot title-memory access.
4. **Device-Local `DEFAULT VRAM` Ray-Tracing Counts (`#2335`):**
   - Allocates RT shader atomic counter buffers in device-local VRAM in release builds instead of PCIe CPU-shared system memory (retains CPU mapping under `--features diagnostics`).
5. **4-Byte Heap-Word SRV Offsets (`#6846` / `#6847`, LarpCity Dec 15):**
   - Encodes 4/8/12-byte offset steps inside `BYTES_IN_HEAP` (`BYTES_PLACE = 0x3000_0000`) so raw SRVs at any 4-byte offset in the fed graphics heap read in place without creating per-frame host descriptors.
6. **Dynamic Kept-Mip Headroom Ceiling (`#100`, `ExzoTikStyle`, Dec 15):**
   - Unlocks up to **10% of target VRAM (up to 2048 MiB, 4× over the 512 MiB default cap)** on 16+ GB VRAM / 30+ GiB RAM systems with 250 ms throttled physical-RAM & commit hysteresis (`8/6 GiB` free RAM, `512/256 MiB` commit), slashing texture re-streaming stutters while preserving `LARP_KEPT_MIPS_MB` overrides and card-budget eviction.
7. **Thread-Exit Staging Slot Reclaim (`#6885`, LarpCity Dec 15):**
   - Holds `Weak<Mutex<Mine>>` in the sweep registry and returns unused staging descriptor slots immediately when recording threads exit.
8. **MiniXS v2.3 Moonshot v6 Draw & Barrier Breakthroughs (`Androtim/MiniXS`):**
   - **Batch Dynamic Descriptor Release (`release_dynamic_batch`):** holds `SHADER_HEAPS.read()` once per batch with cached heap-pointer lookup across `State::drop`, `State::tables_done`, `State::clear`, and rollback paths.
   - **3D Subresource Bracket Barrier Coalescing (`coalesce_texture_barriers_tail`):** collapses per-mip/slice texture bracket transitions into `WHOLE` or minimal 3D `[mip, slice, plane]` boxes.
   - **4-Slot `recent_tex` Ring Cache:** skips repeated `host_side` / `copies` / `depth_and_unordered` lookups when alternating subresource barriers across multiple textures.
9. **Default-ON Worker PSO Prebind for Startup & In-World Graphics/Mesh Pipelines (`Clancy v1.9.2` / `bandaid`):**
   - Finalizes newly compiled startup and in-world graphics/mesh PSOs on background worker threads via private direct command lists before publishing them to draw threads (opt-out with `LARP_PSO_PREBIND=0`), eliminating multi-second first-draw driving stalls.
10. **Atomic Seqlock `upload_snapshot` (`DILIH v1.4.2`):**
    - Captures readback buffer upload bytes and their BLAKE3 hash atomically under the `seq` seqlock so concurrent GPU landings cannot race with uploads or trigger false full-buffer resends.

### Inherited Core Architecture (`Vodka v0.7.6` + `LarpCity` + `DILIH`)
- **Promoted Direct Resource Bindings (`VSH5` + `.cbvs`/`.srvs`/`.tsrvs`/`.tuavs`)** & **202 HLSL replacement shaders** (with NVIDIA sun-tile `lean` routing and enhanced-barrier rain/particle fixes).
- **City CPU Waves 3–8 & Driving Freeze Fix (`#1896`):** multi-threaded deferred command lists, async compute queue, standing descriptor table fast paths, `byte_views` cache, lock-free `HostHeap`/`resource::hosted`/`rt::read`/`titleviews`, Dekker-epoch priority inheritance in `pipeline::make`.
- **GPU Submission & ReBAR Direct Writes:** dedicated `LARP_SUBMIT_AHEAD` worker, `LARP_HEAP_DIRECT` & `LARP_OBJECT_DIRECT` in-place `GPU_UPLOAD` writes, `dedup_globals` barrier merging.
- **Disk, Streaming & Memory:** vendored **`libdeflate 1.27`** (`larp-deflate`) + **`fast-bcpack 0.2.0`** (AVX2), GPU texture detiling, sparse textures, RT BLAS compaction, `O(log N)` NVIDIA `DXCache` working-set trimming, near-instant **`warm-manifest-v1.bin`** startup.
- **Display & Input:** dedicated raw-mouse thread, turn-rate clamp removal (`#3362`), Streamline DLSS Frame Gen 2-buffer pacing, NVIDIA Reflex 2 Frame Warp (`nvngx_latewarp.dll`), experimental DLSS 5 Neural Rendering (`openNR`), Fat LTO + `codegen-units = 1` release builds.

---

## Key Runtime Switches

All standard `LARP_*` environment variables remain supported (`docs/environment-variables.md`):

```powershell
# Opex v3.0 native FP16 lowering (ON by default on capable NVIDIA RTX)
# $env:LARP_FP16_FULL = '1'          # Set to '0' to disable / A-B benchmark

# Optional overrides (all tuned automatically by default)
# $env:LARP_KEPT_MIPS_MB = '1536'    # Explicit kept-mip cache ceiling in MiB (auto up to 2048 MiB on 16+ GB VRAM / 30+ GiB RAM)
# $env:LARP_INFLATE = 'zlib'         # Fallback from libdeflate 1.27 to zlib-rs
# $env:LARP_SUBMIT_AHEAD = '0'       # Disable submit-ahead worker
```

---

## Building from Source

Requirements: **Windows 10/11 x64**, **Rust `1.98.1` (`x86_64-pc-windows-msvc`)**, **Visual Studio 2022 C++ Build Tools**, and **Windows 10/11 SDK** (`dxc.exe` for `shaders/replace/`).

```powershell
cargo build --release -p larp
```

`[profile.release]` uses **whole-program Fat LTO (`lto = "fat"`, `codegen-units = 1`)** automatically.

Outputs:
- `target\release\larp.exe`
- `target\shader-replace\*.dxil` (plus `.cbvs`/`.srvs`/`.tsrvs`/`.tuavs` sidecars)

Copy `target\release\larp.exe` and `target\shader-replace\` into your existing `Larp\bin\` folder (alongside `D3D12\`, `dlss\`, and `fsr\`). On NVIDIA GPUs, raise the driver shader heap once from an Administrator PowerShell:

```powershell
.\bin\larp.exe nv-profile --mb 2048
```

---

## Credits & License

Opex v3.0 is built on the open-source community (`GPL-3.0-or-later`):
- **[`skuza-oss/vodka`](https://github.com/skuza-oss/vodka)** (`v0.7.6` base architecture, `VSH5` promoted bindings, CPU Waves 3–8, `#1896` driving fix, `larp-deflate`, Reflex 2 / DLSS 5).
- **[LarpCity (`larp`)](https://git.larpcity.xyz/larpcity/larp)** and its contributors (including `vezlin1` for `#5513`/`#5514`/`#5516`/`#5518`, `ExzoTikStyle` for `#100`, and upstream PR authors).
- **[`Androtim/MiniXS` (`MiniVI`)](https://git.gtahub.st/github/Androtim--MiniVI)** (`v2.3` Moonshot v6 `release_dynamic_batch` & VRAM research).
- **[`RicerBoy/DropItLikeItsHot`](https://github.com/RicerBoy/DropItLikeItsHot)** (`submit-ahead`, `GPU_UPLOAD` direct writes, `drivercache` trim) and **[`ka1qux/clancy-larp`](https://github.com/ka1qux/clancy-larp)**.

Licensed under **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**. See [LICENSE](LICENSE).
