# Credits & Copyright

## AMER Project

- **[MorizBrasco/amer](https://github.com/MorizBrasco/amer)** (GNU GPL v3.0 or later)
  Copyright (C) 2026 **Moriz Brasco**.
  Original AMER Launcher (`AmerLauncher.exe`), AMER shader/runtime optimizations, VRAM management, Frame Generation & Game Filter integrations, release packaging, and Potato 6.0.0's ported `hiwait.rs`, `menucap.rs`, `corepolicy.rs`, `LARP_VRAM_RESERVE`, `REPROMOTE_COOLDOWN`, 6 GB adaptive kept-floor decay, `PRE_RT_BUILD_GLOBAL`, `LARP_TWIN_NARROW_SYNC`, and Streamline-off guard (from AMER v7.0.0).
  Any fork, copy, or redistribution of AMER code or binaries must preserve this attribution, `NOTICE`, `CREDITS.md`, and `LICENSE` per **GNU GPL v3.0 (Sections 4, 5 & 7b)**.

AMER is built on top of the work of upstream developers and community contributors. Full credit goes to the projects and authors below.

## Native PC Blueprint

- **[recompdev/tequila](https://github.com/recompdev/tequila)** (GNU GPL v3.0 or later) — Source basis for Potato 6.0.0's isolated `native/` PC renderer workspace (including vendored `larp-modman` and `larp-wide`, D3DKMT VRAM governor, and F1/F10 overlay architecture). Original attributions are preserved in `native/UPSTREAM-ATTRIBUTION.md` and `native/LICENSE`.
- **[DKSus17/Suspect](https://github.com/DKSus17/Suspect)** (GNU GPL v3.0 or later) — Multi-vendor launcher design reference and crash-guard checklist.

## Upstream

- **[larpcity/larp](https://github.com/larpcity/larp)** (GNU GPL v3.0)
  Core runtime, DirectX 12 backend, and shader translator. Original commit authorship is preserved in Git history.

## Community Projects

- **[skuza-oss/vodka](https://github.com/skuza-oss/vodka)** (GNU GPL v3.0) — Runtime optimizations, shader fixes, and launcher UX inspiration.
- **[ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene)** (MIT), Copyright (c) 2026 **ACDevkit and the Kerosene contributors** — trainer. Not part of Potato: the launcher gets it from its own page when the player asks.
- **[0x000NULL/vicehook](https://github.com/0x000NULL/vicehook)** (MIT) by **0x000NULL** and contributors — the script hook Kerosene and other mods run on. Not part of Potato: it comes in Kerosene's package.
- **[0xAuro/NativeFirstPerson](https://github.com/0xAuro/NativeFirstPerson)** (GNU GPL v3.0 or later), Copyright (C) 2026 **0xAuro** — the width of the first-person view on foot and in vehicles, from version 0.7.0, changed for Potato on 2026-12-29.
- **[ClemEsBot1/vodka-continued](https://codefloe.com/ClemEsBot1/vodka-continued)** (GNU GPL v3.0) — Wheelchair controls, minigame detection and the drawn mouse and key prompts (drawings by `xafters`, `Lucas_M54` and `PengVIn`, drill marks by `Strykus`).
- **[flirsys/larp-fox](https://github.com/flirsys/larp-fox)** (GNU GPL v3.0) — Shader optimizations.
- **[nogueiraaaabb/aura](https://github.com/nogueiraaaabb/aura)** (GNU GPL v3.0) — Non-RT indoor ambient/reflection/air lighting stand-in (`ambient_rdna1.rs`, integrated as `roomlight.rs` in Potato Classic), derived from **Fall3D2/Larp-Fall**, **Victory-Dub**, **Androtim/MiniXS**, and **lobomfz/VIctory-xmem**.
- **[CheatoOfficial/pascalvodka](https://github.com/CheatoOfficial/pascalvodka)**, **[cicicitroen/pascal-gtx10](https://github.com/cicicitroen/pascal-gtx10)**, **[DanShag/deVIant](https://github.com/DanShag/deVIant)**, **[paulotoddy234-coder/larp-pascal-gtx1050ti](https://github.com/paulotoddy234-coder/larp-pascal-gtx1050ti)**, and **[cgz12345/larp-nomesh-patch](https://github.com/cgz12345/larp-nomesh-patch)** (GNU GPL v3.0) — No-RT and legacy GTX GPU compatibility work (including contributors `beloooo` and `avatarmanz`).
- **meshemu** — Mesh-shader compatibility layer by **JamieTheAnything** and **JimmyMcThiccus** (GNU GPL v3.0), bundling Microsoft DirectX Shader Compiler (`dxcompiler.dll`, LLVM/MIT/Microsoft licenses included alongside the binary).

## New in Potato 6.0.1

- **[recompdev/tequila](https://github.com/recompdev/tequila)** 1.1.0 (GNU GPL v3.0 or later) — the state the Native PC engine was brought up to: the tier for 4 GB cards, what is given back when memory runs short, crash and Radeon fixes. Every author named there is in `native/UPSTREAM-ATTRIBUTION.md`.
- **nerofrizzy (Whiskey)**, by way of Tequila (GNU GPL v3.0 or later) — the sun's tiled shadows in lane pairs, which are on by default in Classic now (`LARP_SUN_TILE_PACK`).
- **Darner** by **TrustNo1** and contributors (`git.gtahub.st/TrustNo1/Darner`) and its continuation **[nogueiraaaabb/aura](https://github.com/nogueiraaaabb/aura)** (GNU GPL v3.0 or later) — for cards without ray tracing: the light estimate of the Native PC engine with its probes (`native/crates/potato-pc/src/render/estimate.rs`, `shaders/estimate.hlsl`), and what is drawn as shadow maps where nothing is traced (`LARP_NO_RAYS_MAPS`, both engines).

## Third-Party Libraries

- **SDL3** (`SDL3.dll`) — zlib License (https://libsdl.org/)
- **DirectX 12 Agility SDK** (`D3D12Core.dll`) — Microsoft Corporation
- **NVIDIA DLSS / AMD FSR / Intel XeSS** — Proprietary vendor libraries owned by NVIDIA, AMD, and Intel; downloaded on demand by the launcher with SHA-256 verification and not redistributed in release archives.
- **[dashdogy/MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker)** (MIT License) — Optional Multi-Frame Generation unlocker; downloaded on demand with SHA-256 verification and not redistributed in release archives.

If any attribution was missed, please open an issue on [potatogamersauce/potato-launcher](https://github.com/potatogamersauce/potato-launcher) and it will be added right away.
