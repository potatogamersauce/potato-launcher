# Potato 6.0.0 — Native PC Engine (`native/`)

This isolated workspace brings the **Native PC renderer** architecture into Potato 6.0.0 alongside **Classic** (`crates/`), toggled from `potato-launcher/` via `[potato] engine=classic|native` (`LARP_ENGINE`).

## Upstream Basis & License
- Modeled on **Tequila v1.0.0** (`recompdev/tequila`, commit `4d90112`, **GPL-3.0-or-later**). Original attributions are preserved in [UPSTREAM-ATTRIBUTION.md](UPSTREAM-ATTRIBUTION.md) and [LICENSE](LICENSE).
- Sibling helper crates (`larp-modman`, `larp-wide`) are vendored inside `native/crates/` so `native/` is self-contained and never touches Classic's `crates/`.
- Memory-pressure cooldown ideas are adapted from **AMER v7.0.0** (`MorizBrasco/amer`, commit `5681768`, **GPL-3.0-or-later**).

## Potato 6.0.0 Improvements Over Upstream Blueprint
1. **4 GB VRAM Governor Tier** (`crates/potato-pc/src/render/governor.rs`):
   - Upstream reserved `640 MiB` across all `0..=6 GiB` cards and hardcoded `urgent = 400 / 750 MiB`. On a 4 GB card (~3.3 GiB DXGI budget), that permanently pinned the governor in `tight`/`urgent` eviction loops.
   - Potato 6.0.0 splits `0..=4 GiB` into its own tier (`384 MiB` reserve, `256 / 448 MiB` urgent thresholds), leaving `5..=6`, `7..=9`, `10..=13`, and `14+ GiB` tiers at their proven budgets.
2. **Urgent-State Cliff Hysteresis (`URGENT_HOLD = 2 s`)** (`crates/potato-pc/src/render/governor.rs`):
   - Prevents rapid flapping in and out of `urgent` heap eviction when free VRAM hovers right at the WDDM cliff.
3. **Self-Contained Launcher Routing**:
   - `potato-launcher/` exposes the live **Engine** segmented switch (`Classic` | `Native PC`) on the Play page and displays live engine state in the hero badge (`Engine: Classic 6.0` vs `Engine: Native PC 6.0` / amber `Engine: Native PC (not built)`).
   - Never silently launches the wrong binary when `engines/native/` has not yet been packaged.

## Staging & Branding
- User-facing launcher executable is **`potato-native.exe`** and the Native PC library is **`potato_native.dll`**, and the F9 HUD / F10 menu / screenshots / driver profile are branded **Potato Native 6.0.0**.
- All required GPL-3.0-or-later upstream attributions remain in [UPSTREAM-ATTRIBUTION.md](UPSTREAM-ATTRIBUTION.md) and [LICENSE](LICENSE).
