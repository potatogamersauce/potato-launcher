# Potato 6.0.1

An Xbox Series compatibility launcher for Windows with two engines, Native PC and Classic. Made by Alyong.

It is built for and tested with **one game**, the one whose program is `game_scarlett_master.exe`. You need your own copy of it.

Unofficial fan project. It contains no game files and does not get you the game. Not made, approved or supported by Microsoft, the
makers of the game, or the authors of the projects it is based on.

## Before you update

- **Native PC makes its shader file again, once, and then compiles it for your card.** From an empty folder that took 52 minutes on my laptop
  (i5-11400H): 17 for the file and 35 for the card. An update can be shorter. Keep a laptop plugged in and let it finish
- **Classic** keeps its prepared shaders if you come from 5.0.10. If you come from 6.0.0 it makes a part of them again, once. A new install needs about half an hour on a laptop like mine
- Your saves, settings, keys and mods stay
- On a card with 4 GB I suggest **Native PC at 1280x720**

## New in 6.0.1

**Speed**

- **Native PC no longer gets stuck at 15 fps with XeSS 2x.** The waiting of the game and of frame generation got in each other's way, mostly
  in the fast modes and in the first seconds after loading
- Native PC uses about 200 MB less video memory on 4 GB cards
- Quality and Ultra Quality use 1600x900 on 4 GB cards. 1920x1080 does not fit there, and System check now says so and puts it right

| RTX 3050 laptop, 4 GB, XeSS 2x, standing still | Real fps in 6.0.1 |
| --- | --- |
| Native PC, Ultra Performance, 1280x720 | 38 to 39 (it was locked at 15) |
| Native PC, Performance, 1280x720 | 31 to 32 |
| Native PC, Balanced, 1280x720 | 23 to 30 |
| Native PC, Quality, 1600x900 | about 21 |
| Classic, all modes, 1280x720 | 17 to 21 |

Real fps is what the game itself draws; with frame generation you see about twice that. These are short runs at one place, and a warm laptop is at the
lower end.

**Light and shadows**

- **Classic: big square shadows over you, the car and the road.** They came in about half of the starts on my PC and have not come back in any
  start since the fix. This is probably the wide shadow that followed you and kept you out of the sun
- **Classic has the shaders of 5.0.10 back.** 6.0.0 came with newly made ones, and such a set gave me black squares once before
- **Classic: lamps that lit only the upper part of the picture**, above a straight line. Very large shadow jobs were thrown away whole, and
  now they run in parts. I could not make this happen on my own card, so please tell me if you still see it
- **Cards without ray tracing, Native PC:** a new light estimate that remembers what it saw around you, so colours are right and daylight is no longer washed out
- **Cards without ray tracing, both engines:** lamps, cars and people get shadow maps, and the sun all its shadow layers
- Classic: saves get their full waiting time above 30 fps, shallow water moves at one speed, and street lamps are seen from far away

**First start**

- **Classic: a new install of 6.0.0 wanted to make all 83,000 shaders before it let you in, and seemed stuck at 2 %.** The list of the
  shaders the game really draws was missing from the download. It is back, so it is about 7,000. On my laptop a first start from an empty
  folder took 32 minutes, most of it in the first half of the bar, and the second start 2 minutes. If you close it, it goes on where it was
- The Play page shows the settings Potato picked for your card right away

**Less in your way**

- Native PC shows the **video memory warning** once for about ten seconds, and you can turn all these warnings off on the Settings page
- Native PC **skips the intro videos** when you ask for it. The switch did nothing there before
- No more "Controller disconnected" at every start of Native PC
- The performance panel **says which engine is running**

**Launcher and menus**

- One settings list for both engines, which shows what each engine can do
- Native PC has Potato's own menu and performance panel, with picture looks, lens effects and aim assist. Classic got the picture, weather
  and view settings that Native PC had
- **Mod hotkeys** are read from the mods' own files, you can change them in the launcher, and Potato moves its own key when a mod needs it
- A new mod browser, and mods are installed and removed correctly
- **Trophies** have their real names, and the pop-up works in both engines
- Making the Native PC shader file is no longer stopped after 15 minutes
- New icon and cover. Thank you to everyone who sends me ideas and pictures

## What I tested, and what I did not

| | |
| --- | --- |
| **Played in the game** | RTX 3050 laptop 4 GB, driver 621.47, Windows 11: both engines, with and without ray tracing, all modes in Native PC, by day and night, outside and inside |
| **Checked by program only** | The settings for other RTX, GTX 16, RX 6000 to 9000 and Arc cards |
| **Not tested** | A real GTX, AMD or Intel card. HDR, ultrawide and 4K. Online play |

Does not run: GTX 10 and older, RX 5000 and older. They have no mesh shaders, which the game needs.

**Still open**

- 4 GB is very little for this game. Both engines ask for more than the card has, so expect late textures and short stutters, above all
  after fast travel. Once, in a test that jumped from place to place, Windows restarted the graphics driver in Native PC
- A bright flash for a moment after a jump from a dark room into the sun
- A yellow-green sky on an RTX 2060 and a blue picture at the club stairs, from your reports: I could not make them happen yet
- "The game closed while it was starting (code 1)" on another RTX 3050 laptop: I need your logs (Sessions page, *Export Logs (.zip)*)

## Files

`Potato-Setup.exe` is the installer and the way to update. The portable zip needs no installing. The source code is in the source zip (GPL-3.0).
`SHA256SUMS.txt` lets you check the files. The projects and people this is based on are in `CREDITS.md`.

---

# Potato 6.0.0 — Full Patch Notes

Potato 6.0.0 is a major release introducing the **Native PC** engine alongside **Classic**, a unified warm Potato UI across the launcher and both engines, improved 4 GB VRAM budgeting, a full Mod Browser & Mod Hotkey manager, embedded 3D trophy support, and hardware-adaptive presets for both RT and Non-RT GPUs.

### Downloads
- **`Potato-Setup.exe`** — Standard installer (recommended; installs Launcher, Classic Engine, Native PC Engine, and uninstaller).
- **`Potato-6.0.0-portable.zip`** — Portable archive (extract and run `Potato.exe`).
- **`Potato-6.0.0-source.zip`** — Full GPL-3.0 source code snapshot.
- **`SHA256SUMS.txt`** — SHA-256 verification checksums for all release files.

*(Proprietary vendor libraries — DLSS, FSR, XeSS, Streamline — are not bundled in release archives; the launcher checks and downloads them on demand from System Check.)*

---

### Dual-Engine Architecture (Classic + Native PC)
- **Highlighted Engine Selector (Play Tab):** Switch cleanly between **Classic** and **Native PC** right from the Play tab.
- **Engine-Aware Launcher Settings:** Settings dynamically adapt to the active engine, with bidirectional sync for Native PC upscaling, Neural Rendering, and Frame Warp options (`fsr4_int8`, `frame_warp`, `frame_warp_reach`, `neural_rendering`, `neural_rendering_scale`, `nr_passes`, `nr_color_tone`).
- **Per-Engine Shader Preparation:** Dedicated **Classic** and **Native PC** shader preparation cards with live progress tracking.
- **System Check & Runtimes:** Detects missing upscaler/engine runtimes and guides one-click installation before launching either engine.

---

### Launcher UI & Features
- **Full Resolution Dropdown:** Replaced the two-button picker with an aspect-aware resolution dropdown (`1280x720`, `1366x768`, `1600x900`, `1920x1080`, `2560x1440`, `3840x2160`, plus `16:10`, `21:9`, `32:9`, and `4:3` presets).
- **5 GPU-Adaptive Performance Modes:**
  - **Ultra Performance** — Maximum FPS, **No RT** (always Non-RT on every card; recommended for GTX / Non-RT GPUs).
  - **Performance** — High FPS with Hardware Ray Tracing.
  - **Balanced** — Balanced visuals & stability with Hardware Ray Tracing.
  - **Quality** — High fidelity for 8 GB+ GPUs.
  - **Ultra Quality** — Maximum fidelity for 12 GB+ GPUs.
  - *Non-RT cards automatically run Non-RT across all 5 modes; RT-capable cards keep Hardware RT ON in Performance through Ultra Quality.*
- **Mod Browser & Mod Manager:**
  - Live browsing across all 8 community categories with thumbnails, descriptions, screenshots, infinite scroll, and debounced live search.
  - Automatic GitHub release and direct HTTPS archive/plugin installation into the shared `mods` folder (works on both Classic and Native PC), with browser fallback for protected download pages.
  - **SixM Online Multiplayer** moved into **Mods & Add-ons**, with automatic `bin` → `engines\fast` junction support so SixM detects the Classic engine cleanly.
- **Mod Hotkeys & Conflict Resolution:**
  - New **Mod Hotkeys** editor bar on the Mods tab.
  - Deterministic conflict resolver gives enabled mods priority over engine shortcuts (`F9`/`F10`/`F11`), automatically remaps conflicting engine keys, persists them in `potato.ini`, and restores defaults when a mod is disabled.
- **Trophies Tab & In-Game Popups:**
  - Embedded 3D trophy cup icons (Bronze, Silver, Gold, Platinum, Locked) with progress bars in the Launcher.
  - Animated in-game top-center trophy popup with 3D cup icon and chime sound.
- **Unified Controls Sync:**
  - `controls.ini` (including `engines\fast\controls.ini`) automatically syncs to both Classic and Native PC (`bindings.ini`) along with keyboard/mouse and controller prompt preferences (`PlayStation`, `Xbox`, `Keyboard & Mouse`).

---

### Native PC Engine
- **Original Potato UI & Overlay Redesign:**
  - Replaced the old polyline sparkline with Potato's vertical amber/orange/red bar-chart frame-time histogram.
  - Redesigned the F9 mini bar into a rounded capsule pill with clean pixel bounds (fixes right-edge flicker during cutscenes).
  - Refined the F10 in-game settings menu with warm amber-bordered rounded pill row highlights and updated the F9 full card header to `v6.0.0`.
- **Mod Discovery Fixed:** F10 → Mods now scans `LARP_MODS_DIR` (including disabled mods) so installed `.asi` / `.dll` mods appear accurately instead of showing `"No mods found"`.
- **4 GB VRAM Optimization:**
  - Lowered default `<= 4 GB` streaming target to `LARP_STREAM_BUDGET_MB=1792` to reduce shared GPU memory spill.
  - Skips heavy optional RT extra hooks (`pt_plants`, `tree_reflections`, `hair_tile_shadows`) on `<= 4 GB` GPUs while keeping base Hardware RT active.
  - Respects explicit user resolution choices from `settings.ini`.

---

### Classic Engine
- **Indoor Graphical Fixes:** Resolved blocky indoor wall/ceiling pixelation (`volumetrics_raymarch_resolution_unclamped=off`, `volumetrics_lighting_quality=default`, `directional/local/rt_local_shadows=medium`).
- **Non-RT Interior Lighting Fix:** Tightened `roomlight.rs` bounds (`USUAL=[0.65, 0.35, 0.65, 0.5, 0.25]`, `most=2.2`) exclusively for `Ultra Performance` and Non-RT GPUs to tame indoor sky leaks, blown-out highlights, and exposure pumping.
- **Smoother Mouse Camera & Minigames:**
  - Raised direct-camera liveness timeout from `100 ms` to `500 ms` (eliminating stop-and-go pauses during frame spikes).
  - Added `[-240, 240]` per-frame outlier spike clamping to reduce camera jitter at low FPS while preserving 1:1 mouse feel and right-stick minigame support.
- **4 GB Memory & Streaming Tuning:** Lowered Classic 4 GB `--stream-budget` to `2560 MB` and `texture_upgrades_a_frame` to `32` (with `LARP_PSO_LRU=1`, `LARP_DEFER_DEPTH_TWINS=1`, `LARP_COMPACT_BACKOFF=0`) to reduce VRAM eviction thrashing and CPU spikes.

---

### Important Notes & Tips
- **First Native PC Launch:** Automatically builds its local `render.pack` shader archive and compiles pipelines once (takes several minutes). Running once as Administrator allows NVIDIA's driver to expand its shader cache ceiling.
- **4 GB Laptop GPUs (e.g., RTX 3050 4 GB):** Playing at `1080p` with Hardware RT exceeds the ~3.3 GB Windows DXGI VRAM budget. For steadier 15–20+ base FPS under laptop thermal throttling, use **`1280x720` or `1600x900`**, **`1080p + DLSS Performance`**, or **`Ultra Performance (No RT)`**.
- **Feature Availability:** Reflex 2 Frame Warp and Neural Rendering are **Native PC** features only.
- **Validation Disclosure:** Physical testing was performed on an **RTX 3050 Laptop (4 GB, 75 W TGP, i5-11400H, 24 GB RAM)**. Multi-GPU profiles across Entry-level Non-RT, 6 GB, 8 GB, 12 GB, and 24 GB cards were software-validated via `--test-profiles` (35/35 checks passed) rather than physically benchmarked on high-end hardware.

---

### License & Credits
Licensed under **GNU GPL v3.0 or later**. Full upstream and community attributions are included in `CREDITS.md`, `NOTICE`, and `LICENSE`.

---

# Potato 5.0.10

## New in 5.0.10

**Crashes: "Windows restarted the graphics driver" (0x887A0005)**

I could not make this crash happen on my PC, so I cannot promise that it is gone. This is what Potato now does against it:

- **Warning for NVIDIA drivers that start with 621.** Of the PCs that sent crash reports, about one in three crashed inside a 621 driver, and
  far fewer with 617. When you press Play, Potato tells you once and can open NVIDIA's page. **If you have a 621 driver, install 617.42 first**
- **Advice for your PC after a crash.** The message now names only what is still open on your PC, the most likely cause first
- **A calmer restart.** After such a crash Potato can start the game once without extra frames, which leaves the card more memory and time.
  Your settings stay as they are
- **Crash recorder.** After such a crash the next three sessions note which step the card stopped at. If it happens again, press "Save logs as a
  zip" on the Sessions page and send it to me. That is how I can find the cause

**A wider window with less scrolling**

- The window is bigger, and the cards stand side by side: modes in three columns; Play, Mods, Saves, Sessions, System check and Setup in two
- On a small screen everything goes back to one or two columns by itself

**Smart boost**, a new switch on the Play page and in System check. It is off until you turn it on

- While you play, Discord, Spotify, game stores and browsers get less processor time and give idle memory back
- Windows runs at Best performance while the PC is plugged in, and goes back afterwards
- Open browsers are asked to close when you press Play. Nothing is forced to close, but save your work first
- On my laptop it gave no extra fps, because little else was running. It is meant for PCs with little memory or many open programs

**The game engine is the same as in 5.0.9**, so fps, delay and picture are the same as before.

| Balanced on my RTX 3050 laptop, jumps and a drive | Real fps | Lowest | Time for one frame |
| --- | --- | --- | --- |
| 5.0.9 (2 runs) | 23.2 | 16.8 | 43 ms |
| 5.0.10 (2 runs) | 23.7 | 18.3 | 42 ms |
| 5.0.10 after a crash, without extra frames (1 run) | 26.0 | 20.3 | 38 ms |

The small difference between the first two is chance. I did not measure the delay from button to screen.

**Tested on my PC** (RTX 3050 laptop, 4 GB, driver 617.42): the new window in two sizes, Smart boost with stand-in programs and in the game, the
crash advice, the game without extra frames, a new install and the update from 5.0.9.

**Not tested, please tell me how it goes:** a real driver crash with the recorder on, the switch of Windows' power mode (my PC was on Best
performance already), Smart boost with real browsers, and all of this on GTX, AMD and Intel cards.

**Still open**

- The map or pause menu closes the game on some GTX cards. I opened the map 17 times with my card acting as a GTX and it did not crash
- Ghosting with frame generation at 2x and more
- Sunlight and shadows near you that go dark or are missing
- Late textures, low fps after missions and things that vanish when you drive fast, on cards with 4 GB
- What was open in 5.0.9 is still open

Updating: your saves, settings, keys, mods and prepared shaders stay, and nothing has to be prepared again.

## New in 5.0.9

**Five modes, and one button that sets everything**

- **New modes: Ultra Performance, Performance, Balanced, Quality and Ultra Quality.** Every mode now starts from the game's own settings and
  changes only what your card needs. Before, all modes came from the settings I had made for a 4 GB card, so strong cards got less picture
  than they could show
- **Balanced** is the old Performance Quality. **Performance** is new: it keeps ray tracing, but draws a smaller picture and fewer people and
  cars. **Ultra Performance** is the old Performance: no ray tracing
- **Set everything for me:** one click on the Play page picks the mode for your card and sets the picture, upscaler, frame generation, frame
  cap and console mode. **Undo** brings your own settings back
- **Your settings stay.** The modes are renamed for you, and what you changed yourself is kept until you press the button

Real frames a second on my RTX 3050 laptop, at the same place with the same save, before frame generation:

| Mode | Real fps | Ray tracing |
| --- | --- | --- |
| **Ultra Performance** | about 27 | off |
| **Performance** | about 21 | on |
| Balanced | 17 to 18 | on |
| Quality | about 15 | on |
| Ultra Quality | about 14 | on |

Frame generation roughly doubles what you see. Balanced is about as fast as 5.0.8. The extra speed is in the two modes below it.

**"5.0.8 is slower than 5.0.7":** I took that seriously and measured both five times. On average 5.0.7 had 18.1 real fps
(16.5 to 19.7 in single runs) and 5.0.8 had 17.3 (16.5 to 17.8). So 5.0.8 was a little lower, but the same version differs by more than that from
one start to the next, so I can neither prove nor rule out a small loss. 5.0.8 changed only the controls, nothing in the graphics. But there was a
real mouse bug since 5.0.7, see below.

**First person view**

- **It is in the game's own camera menu now:** hold Z, or D-pad down on a controller, and press the button shown for first person. F7, V and the
  F10 menu still work
- You can now choose how wide you see in first person, on foot and while driving, from 70 to 120 degrees. It is 90 at first. Find it in Settings
  under Effects, or in the F10 menu, and change it while you play.
- Aiming, cutscenes and camera changes keep the game's own view
- This is based on **[Native First Person](https://github.com/0xAuro/NativeFirstPerson) by 0xAuro** (GPL-3.0). It is built into the engine, so you
  need no plugin for it. Thank you, 0xAuro!

**Mouse**

- **Fixed: the camera lost the mouse for a moment while walking, which felt like jitter.** It came in with 5.0.7. The game switches its camera
  control off for a few tenths of a second now and then, and Potato took that for a minigame. Thank you for the report!

**Play page and System check**

- **Frame cap** (30, 40 or 60, and 120 on fast screens) and **console mode** (Series S or X) are now on the Play page. Series X needs a card with
  8 GB or more, and Potato says so
- **Fix everything** in System check shows what your PC lacks and does it for you: settings for your card, the fast graphics card for the game,
  graphics scheduling, a longer driver time limit, missing upscaling files and shaders. It asks before it changes anything in Windows
- Picture look and far detail moved from the Play page to Settings, so that Play shows only what matters
- Settings say "(default)" for the value your mode uses

**Mods**

- **Get Kerosene and ViceHook with one click** on the Mods tab. The newest version comes straight from its maker's page and is checked before it
  is used. Mods stay off until you want them
- **Credits:** [Kerosene](https://github.com/ACDevkit/Kerosene) is made by ACDevkit and [ViceHook](https://github.com/0x000NULL/vicehook) by 0x000NULL. Thank you both!
- **Update check for every mod you use, when Potato opens.** The Mods tab shows how many are new. Kerosene, ViceHook, VISE and Native First Person
  are known. For other mods Potato looks for the GitHub page in the mod's own file, and if there is none you can enter it. Nothing is
  updated until you click it, every file is checked, and the old version is kept so you can undo it
- ViceHook that came with Kerosene is still updated together with Kerosene, because the two have to match

**Tested on my PC** (RTX 3050 laptop, 4 GB): all five modes, 15 minutes in Balanced through the city, drives, night, the club and the swamp without a
crash or an error, first person on foot and driving, the camera menu, the automatic button with undo, getting Kerosene and ViceHook, and the
update from 5.0.8. My card reached 87 degrees and slowed itself down in the longer drives, down to about 14 real fps

**Not tested, please tell me how it runs:** the mouse fix with a real mouse over a long time, the parts of Fix everything that change Windows, and the modes on the cards they are made for (GTX, RTX 2050, RTX with 6 GB or more, AMD, Intel Arc). Their
settings are my best estimate. Also first person together with the Native First Person plugin: use only one of the two.

**Still open**

- Sometimes the sunlight near you goes dark and the dark area follows you. I have seen it, but could not find the cause yet. If you get it,
  press "Save logs as a zip" on the Sessions page and send it to me
- Wide dark edges behind the character near walls, and shadows that flicker while driving
- Road textures that load late, and rough trees far away, on cards with 4 GB
- Button delay in heavy scenes. I tried a new way to read buttons later in the frame. It cost frames, so I left it out
- What was open in 5.0.7 and 5.0.8 is still open

Updating: your saves, settings, keys, mods and prepared shaders stay, and nothing has to be prepared again.

## New in 5.0.8

A small update for everyone who plays with a controller. The picture, speed and settings are the same as in 5.0.7.

- **Fixed: button pictures jumped between keyboard and controller.** They now follow the device you used last and stay there until you really
  use the other one. Before, one key that Windows reports as held down (on my PC the Play/Pause key, which nobody was pressing) took the
  pictures back to the keyboard half a second after every press on the controller
- **Fixed: aim assist switched off with a controller in your hand.** It went by the same wrong sign. With **Aim assist** on automatic, it is on
  with the controller, off with the mouse, and your own choice in the game's settings (full, partial or free aim) comes back by itself
- **Fixed: the F10 menu showed keyboard keys while you used the controller**
- **What counts as "used" now:** a newly pressed key, mouse button or controller button, a trigger or stick you move, and a real movement of
  the mouse. Keys that are stuck, media and volume keys, a worn stick that rests off its middle and a small knock on the mouse do not count
- **Controls set to controller only:** the keyboard no longer takes over the pictures
- **For bug reports:** the log now says which device took over and why

Tested on my PC with a PlayStation 4 controller (through DS4Windows), keyboard and mouse, with that key still stuck. Please tell me how it
runs with an Xbox or DualSense controller, I could not try those.

**Tip for heavy fights and chases:** if your buttons feel late there, press F10 and turn frame generation off. In the busiest scenes on my RTX
3050 the game then drew about 11 real frames a second instead of 9 (a short measurement). The number shown is lower, because generated
pictures are no longer counted. It stays on by default.

Updating from 5.0.7: your saves, settings, keys, mods and prepared shaders stay, and nothing has to be prepared again.

## New in 5.0.7

**Missions: low frame rate and card memory that stays full**

- **Fixed: missions ran as if they were one long cutscene.** In a cutscene Potato gives the game its full distance and crowd back. The sign it
  went by stays on until the mission ends, so all driving and fighting in between was drawn that way too, on a card that was already full.
  Now only real cutscenes get the full treatment. In the same minute of the same mission on my RTX 3050: 13.1 to 15.0 real frames a second
  (without generated ones), a quarter fewer things to draw, and about 190 MB less card memory. Missions stay heavier than free roam.
  Your own settings stay as you set them
- **Fixed: streets emptier than your setting.** Below 18 real frames a second Potato took away up to 40 % of the people and half of the cars
  on top of the sliders, unless you had moved them yourself. Now crowd and traffic are what the sliders say, in every mode. If fuller
  streets are too slow for you, lower the two sliders
- **Trees no longer dissolve right in front of you.** Below 18 real frames a second Potato halved the distance at which trees and buildings
  change to their simple versions, so a palm at the roadside was still turning into a tree as you passed. It leaves that distance alone now
- **Textures ahead of you load sooner.** The game may only sharpen a set number of textures per frame, so slow cards waited up to four times
  longer. Performance and Performance Quality now allow 80 a frame, Quality and Ultra Quality 40 (was 20). If you had changed it, yours stays
- **Grass, small things, people and cars keep their full shape further away** in heavy scenes. Slow cards got everything at its shortest
  distance all the time, so it all came up right in front of the car
- **More memory for a new area, four times faster,** when what you drive into does not fit
- **Is there a memory leak?** I looked for one. Walking around for 25 minutes, card memory went up at first and then stayed level. What I
  found is the mission problem above. If yours still grows, press F9 and send me a picture of the panel after a long session

**Crashes: "Windows restarted the graphics driver" (0x887A0005)**

This code only says that the driver was reset, and it has more than one cause. I could not make it happen on my PC with this version, so
tell me if you still get it. What is new against it:

- **Full card memory:** a shadow map Potato brought back while the card was full could be missing when the card needed it. It now waits for room
- **Radeon cards, crash when the city loads:** safer shaders leave out a step this crash was found with on AMD. New players on AMD get them from
  the start. With shaders already prepared, they turn on by themselves after such a crash and are prepared once more. You can also switch them on
  the System check page. Not tried on a real Radeon yet: tell me how it goes
- **More time for the driver:** Windows resets it when one piece of work takes over 2 seconds. A button on the System check page makes that
  10 (needs administrator approval and a restart, and can be undone)
- **The report names what the card was reading** when it happened. Save it on the Sessions page and send it to me
- **A larger page file:** one player who crashed every 15 to 20 minutes set 60 GB, went back to driver 617.42, and reports no crash since. The
  message after such a crash now says so
- NVIDIA: keep shader memory at 1 GB (System check page). Players report 616.92 and 617.42 as the most stable drivers
- **Shadow maps that are needed again are no longer taken off the card first.** My graphics card stopped once in a test with the old way.
  Once is no proof
- **"Screen-space samples: 1" is gone from the choices.** It stopped the graphics card on my PC

**AMD cards and laptops with two graphics cards**

- **The right card is chosen.** On laptops with an RTX card and AMD graphics in the processor, Potato could take the slow one and say the
  game will not run. A card that can run the game now always comes first
- **RX 6400, 6500 and 6550M** start in Performance, which suits their 4 GB. "Fit to this PC" on the System check page does it for you
- The System check page shows the version of your AMD driver, and the advice after a crash is made for AMD

**Picture**

- **XeSS 2x: no second mini map any more, and far less tearing.** Mini map and texts were bent together with the scenery in the generated
  pictures, so driving fast showed a shifted second mini map, and trees and road signs broke apart at the edge. They are now kept out.
  At about 20 real frames a second a generated picture can still go wrong now and then
- **Far less grain with DLSS.** The sharpening made single dark dots stand out along edges, in leaves and in shadow. It now takes them away
- **Distance blur and distance haze are experimental** and off in every mode. You can still pick them in Settings or on the Play page
- **Leaving first person: the splash of water is much quieter.** The game plays it by itself about a second later. Potato turns the sound down
  for that moment
- **New picture filter "OLED":** deep blacks and full colors, while skin stays natural. Menus are not changed. It is off unless you pick it:
  Settings > Effects > Picture filter, with seven other looks. The others are stronger now, and Noir is really black and white
- **Distance blur is lighter and cleaner:** no more dark flickering blocks at skylines, wires and tree tops
- **New setting "Distance haze"** (off, light, medium, strong): a thin haze over what is far away. It is off unless you pick it.
- **Rooms on GTX cards look right.** Without ray tracing, rooms were washed out and hazy, with shining floors. They now get soft light of
  their own, by day and at night. It costs RTX cards nothing: it only runs where ray tracing is off
- **The road is no longer black at the bottom of the picture in Performance.** The game darkens the edges, and more the faster you drive.
  Performance and cards without ray tracing leave that out. The other modes keep the game's own look: Settings, Camera lens, Vignette

**Keyboard and mouse**

- **The camera behind the car follows by what you use:** with a controller it swings back behind the car, with mouse and keyboard it stays
  where you turn it. F8 changes it while driving
- **Minigames take diagonals:** W+D, W+A, S+D and S+A move the left stick to the corners
- **The wheelchair scene in the hospital:** you can aim and shoot with keyboard and mouse. Before, it had the keys of a car
- **Safe drill:** how long you hold a mouse button sets how hard the drill pushes
- **The mouse is the right stick in minigames by itself,** without holding a key
- **The right button pictures from the first screen on:** keys with keyboard and mouse, controller pictures once you use a controller.
  They change when you change the device. In a vehicle the hints show the driving keys, and where the mouse is the stick they show a mouse

**Launcher**

- **Every page is tidied up.** Settings has its pages on the left and headings within them, and the search looks through all of them
- **Horn / nitro** is on E. **Keyboard:** press Set and then the key you want. Keys used twice are marked, and "Standard keys" brings everything back
- **ANR frame generation** is one click on the Play page, like the others, and in Settings under "Frame generator" (RTX cards). Both show the same choice. Nothing else needs switching on
- **Potato picks the mode that fits your card, and the modes are set up new.** GTX cards and RX 400 to 5000 start in Performance (no ray
  tracing), RTX cards with 4 to 6 GB in Performance Quality, 8 GB in Quality, 12 GB or more in Ultra Quality. Slower cards start one lower. The Play page names the cards of
  each mode, and Settings marks each mode's own value as "(default for ...)". Your old settings stay as backups
- **Choose your graphics card:** the Play page lists every card found in your PC, under "Screen and upscaler". Automatic takes the best
  one, as before. When you pick another, Potato offers to fit the mode and settings to it
- **Ultra Quality** is now a button under "Upscaler quality" on the Play page. "Sharper" on 4 GB cards now draws 1600x900 with Quality instead
  of 1920x1080 with Performance
- **New art:** the Potato hero flies over the city, on the Play page, in the installer and on the start screen in the game
- **Short card lists on the four modes:** series and VRAM. "For your card" marks the mode Potato picks. The warning for a too small card now starts below 8 GB in Quality and 12 GB in Ultra Quality (before: 6 and 8)
- **Performance Quality looks better on 4 GB:** DLSS now runs at Ultra Quality instead of Quality, textures are one step sharper, sharpening
  is softer, and depth of field, motion blur, film grain and the lens effects are the game's own. I also measured 1600x900 and 1920x1080 with DLSS
  Quality on my RTX 3050: 15.0 and 12.7 real frames a second against 16.1, and more card memory, so 1280x720 stays the default.
  Updating from 5.0.6 changes this by itself if you never touched these settings. Otherwise yours stay
- **Back to the game, Restart game and Quit game** work from the launcher, also when the game is minimized
- **The loading bar** follows the game while it starts and fills up to the end
- **The game opens on your main screen,** not on the one Windows happens to pick
- **More frame rate caps:** 30 to 360 and uncapped. Cutscenes that run at 30 stay at 30
- **Controller, keyboard and mouse are all on "Automatic" from the start,** and so are the PlayStation features. What you chose yourself stays
- **Settings that did nothing are gone** from the launcher and the F10 menu
- **Quick setup on the Play page:** screen, upscaler and picture, only what matters for a fast start
- **More screen sizes:** 1920x1200, 1280x800, ultrawide and more. The world fills the screen, the map and menus stay undistorted in the middle
- **A second keyboard layout** to choose from on the Keyboard page. In a vehicle it has no key for the shoulder button on X
- **Updates for plugins:** Potato looks for newer versions of the plugins and upscaler files it knows, and you choose what to update
- **DualSense speaker (Medium by default, can be turned off):** Settings, PlayStation controller, Controller speaker. The controller sounds also play on the pad's
  own speaker, over USB. This version of the game has no separate speaker sounds, so it is the vibration sound without the rumble. Not
  tried on a real DualSense yet: tell me how it sounds
- **A damaged game file is named** when the game stops at the start because of it, instead of a bare crash code

**Performance panel**

- **Card memory by what uses it,** ray tracing included, plus temperature, clock, power and memory of the PC
- **The badge shows the frame generation that is really running** (XeSS 2x, ANR 4x and so on) and follows every change

**What I looked at and did not change**

- **ANR or XeSS?** On my RTX 3050, 2x in the same scene: XeSS 45 frames a second and even, ANR 41 with jumps. XeSS stays the default.
  ANR starts to make sense at 3x and 4x or on a faster card
- **Still open:** pauses of about a tenth of a second now and then, drops when a cutscene starts, grainy wheel edges, a plain brown bathroom
  mirror, textures that load late on 4 GB cards, a character who stays invisible in one mission of chapter 3
- **Hot laptops lose frames.** Mine runs at 80 to 87 degrees and slows itself down. Raise the back, clean the fans, use the strong fan mode
- **Cutscenes are still heavy.** The game draws more there than in free roam, and at every camera cut it redraws all shadows at once
- **XeSS at 3x and 4x: black lines and ghosting.** Intel makes XeSS for 2x on cards that are not its own. Use 2x, or ANR for 3x and 4x on RTX cards.
  The Play page says so now when you choose it
- **A 6 GB card shows only 4.2 GB in use:** that is what the scene needs, not a limit. From 6 GB on Potato works out the size by itself

**Untested, please tell me how it runs**

I only have one PC to test on: a laptop with an RTX 3050 (4 GB). These parts are built in, but I could not try them:

- **Other graphics cards:** NVIDIA GTX, other RTX, AMD and Intel Arc. Their settings and the mode Potato picks are worked out from the
  card's memory and speed
- **Quality and Ultra Quality mode:** too heavy for my card, so only worked out
- **Missions:** the lag in the missions was not played through again with this version
- **The wheelchair scene in the hospital and the safe drill** with keyboard and mouse
- **DLSS frame generation:** needs an RTX 40 or 50
- **DualSense:** trigger effects, vibration and the controller speaker, which are now on by default
- **Xbox controller:** no real one here
- **More than 60 real frames a second:** the caps above 60 and "uncapped" take effect, but my card cannot get there
- **Choosing between two fast graphics cards:** my laptop only has the RTX and slow graphics in the processor, which cannot run the game
- **Real HDR monitors**
- **Crashes some of you reported:** I changed what most likely causes them, but could not make each one happen here

Is something wrong? Send me your card's name, the mode and the newest log from the Sessions page.

## New in 5.0.6

Fixes for what you reported. The fixes from 5.0.5 are still in.

**Picture**

- **Much less flicker while driving.** The sharpening made single grains of the road brighter, different ones in every frame, so the
  shadow under a moving car crawled. It no longer does that while you move. Standing still looks as sharp as before
- **MVFG frame generation no longer leaves ghosts:** the second wheel and the pieces of car beside it are gone
- **Blocky, burnt-out light at night on GTX cards is fixed.** Cards without ray tracing got it in every mode but Performance. They now
  use the light made for them in all four
- **New setting "Distance blur"** (off, light, medium, strong): softens far trees, signs and houses, so they look clean instead of
  grainy. People, cars and the interface stay sharp. Off by default. In the launcher under Settings, or in the game with F10

**Frame generation**

- **3x to 6x now really run on every card.** XeSS, FSR and DLSS on older cards make only 2x, whatever you chose. From 3x on,
  MVFG takes over, and the performance panel (F9) shows the right number
- **ANR frame generation, a beta from another team,** can be switched on under Settings > Upscaling. It is off by default, not part of the
  download, and Potato asks before it fetches it (12 MB). I ran it on an RTX 3050 laptop, at 2x and 4x. Other cards are untested

**Settings**

- **What you choose stays.** When the game ran slowly, Potato still thinned the crowd, the traffic and the distances you had set
  yourself. It now leaves your own choices alone. Automatic values are still thinned in heavy scenes
- **I tried every live setting in the running game:** all 97 reach it, and none broke the picture. Four
  values the game never looks at are no longer offered

**Crashes**

- **Potato checks before the start** whether the card can run the game at all, and whether game files are missing or cut short
- **It tells you why the game closed** where it can: an old graphics driver, the wrong graphics card, a driver that stopped, missing
  files. If your driver starts with 621, the System check suggests a version players found more stable

**Tested, and still open**

- Played for 17 minutes in one go on an RTX 3050 laptop with 4 GB (driving, chases, beach, club), and shorter in all four modes: no crash, and
  no pause over 0.12 seconds in the measured parts. Performance Quality draws 16 to 30 frames a second there before frame generation
- The GTX fix was tested with ray tracing switched off on that laptop, not on a real GTX card. AMD and Intel cards are untested too
- **I have not found the cause of the crashes with `0x887A0005` and `0x80000003`.**
  If you still get one, use **Save logs as a zip** in the launcher and send the file on Discord

## New in 5.0.5

The biggest update so far. Most of it comes from what you reported.

**Picture**

- **The shadow that followed you is gone.** If the graphics driver refused to build one of the shadow shaders, Potato left it out for
  the whole session, and everything near you stayed in shade. It now tries again until it works
- **No more bright blue specks and outlines** on swamps and rivers
- **Much less tree flicker.** Trees no longer lose parts of their crown while you move, they keep their shape in heavy scenes, and
  with frame generation their leaves no longer switch between grainy and smooth so strongly while you turn. Palms and trees no
  longer throw large solid shadows
- **Lights no longer blind you:** lamps, neon and club lights glow about a third as strongly, and so do
  the star-shaped rays around them. Change it with **Light glow** on the
  Settings page or live in the game (F10). Coloured beams in clubs and bars are clean again
- **Black squares are gone,** in Performance mode and in cutscenes. Nights and interiors without ray tracing look much better too
- **Performance Quality upscales with the "Quality" preset** on 4 GB cards now: 1280x720 is the picture the game draws
- **Sharper on 4 GB cards** by default, and **1920x1080** is now a choice that works on them
- **Textures on cards with 8 GB or more** load at full size sooner: Potato used only part of the card's memory

**Streets and speed**

- **The big slowdown in missions and after opening the map is fixed** (cards with 4 GB). Windows moved a few small pictures the
  game writes in every frame out of the card's memory, and the speed stayed down until you restarted. On my RTX 3050 laptop:
  after the map 20 frames a second instead of 11, in a crowded mission 16 instead of 7, before frame generation
- **People are back.** When the game ran slowly, Potato removed up to nine in ten people and never gave them back. It now keeps most
  of them: 56 people instead of 15 on the test street, at the same speed
- **When the game runs out of its memory for streaming, it gets more for a while.** Before, it was refused thousands of times a
  minute in long sessions, which can leave models and textures missing and freeze the picture. In a test with far too little of
  it, the longest freeze went from 0.9 to 0.1 seconds
- **Less PC memory while others need it:** with the PC short of memory, the game gives back what it does not use, up to 9 GB in
  my test, so a browser beside it has room
- **More people and cars by default:** 65 % in Performance Quality instead of 40 %, 50 % in Performance, 75 % in Quality, 85 % in
  Ultra Quality. Both sliders work: 100 % is the full number the game itself asks for. If you chose a value yourself, it stays
- **DLSS frame generation** needs an RTX 40 card or newer. On other cards Potato now uses FSR's instead of none, and says so

**Cards without ray tracing (GTX 16 and others)**

- **Rooms are lit.** Without ray tracing, what no lamp reached was black, windows were white and rooms full of haze. Performance mode
  now has soft light, clean floors and clear air indoors. Outdoors looks as before
- **New setting "Software ray tracing in Performance"** (`SoftwareRTMode` in `potato.ini`): `auto` leaves ray tracing out only on
  cards that lack it, `on` always, `off` never. The other three modes are not affected
- In Performance the game thins crowds and far things only below 20 frames a second
- On NVIDIA cards Potato offers to give the driver 1 GB of shader memory if yours is smaller. Windows asks you before it changes

**Automatic settings**

- Potato looks at your card, its memory and your monitor and sets the game up by itself: the picture size follows the card's speed,
  the textures its memory, and neither goes past your monitor

**Keyboard, mouse and controllers**

- **Move the mouse and the camera turns,** with no click or key first
- **Keys as in other PC games:** W A S D, F to get in, R to reload, Space, Shift, Tab for the weapon wheel, M for the map, V for first
  person, H for headlights, E for the horn. If you changed your keys yourself, they stay as they are. See the Keyboard page
- **Minigames that ask for the right stick should take the mouse by themselves,** while W A S D, the other keys and the mouse
  buttons go on working. I have not met one in my own tests yet, so please tell me which work. If one does not, hold N and move
  the mouse
- **The button pictures follow what you use:** keyboard, Xbox or PlayStation controller, also when you switch while playing
- **Aim assist follows your hands:** off with keyboard and mouse, the game's own with a controller. Change it with **Aim assist**
- **Short presses count in heavy scenes too:** a quick tap could get lost when the frame rate was low
- **DualSense:** adaptive triggers and the light bar were switched off by mistake. Controller buttons are unchanged

**Settings and saves**

- **Export and import all settings,** checked against your card first: what does not fit is left out
- **Export and import save games** on the Saves page. Your current saves are backed up first

**Crashes**

- **`0xC0000409` and `0xC0000005` in NVIDIA's driver:** the driver threw away old shader versions while other threads
  were still using them. All of them now take turns, and the driver no longer replaces shaders while you play
- **AMD cards with 8 GB** now start in Quality instead of Ultra Quality, a safer fit for them
- **`0x80000003`, one cause of it:** the game closes itself when it gets no memory for streaming. It now gets more. Other causes
  of this code are possible
- Clearer crash messages: Potato names the file, and the mod if one was involved, and can start the game once without mods

**OptiScaler (new, off by default)**

- Switch it on under Settings, Upscaling, to swap the upscaler while you play: XeSS, FSR or DLSS. **Insert** opens its menu. It works
  with DLSS or XeSS chosen as the upscaler
- OptiScaler is a free program by [other people](https://github.com/optiscaler/OptiScaler). Potato asks first, then gets version 0.9.5
  from their page and checks the file. If your game runs well, you do not need it

**Full screen and version**

- **The game fills the whole screen again.** With a picture smaller than your monitor it could sit in a corner of the desktop. The
  setting is now called "Borderless full screen" and is on by default
- **The version is shown** in the launcher, the F10 menu, the performance panel, the loading screen and the window title

**Launcher**

- The window no longer covers the taskbar when maximized
- The same logo everywhere: launcher, game window, menu and panel

**After this update Potato prepares some shaders again,** because they changed. That happens once.

## New in 5.0.4

- **New logo** in the launcher, the installer and the program icon
- Nothing else changed. The engine is the same as in 5.0.1 to 5.0.3

**Coming from 5.0.1 or later?** Press "Update now" when Potato offers it.

## New in 5.0.3

- **Rollback:** go back to an earlier version when a new one gives you trouble. Your saves are backed up first, and settings, keys
  and mods stay. Versions from 5.0.1 on can be chosen
- **Check updates** is now at the bottom left, on every page, next to Rollback
- The engine is the same as in 5.0.1 and 5.0.2, so your prepared shaders stay

## New in 5.0.2

- **Join Discord** and **Buy me a coffee** buttons in the launcher. Both open the Potato Discord server in your browser
- The engine is the same as in 5.0.1, so your prepared shaders stay

## New in 5.0.1

- **Crash fix:** the game could close by itself with code `0xC0000409` in NVIDIA's driver. The driver was replacing shaders while
  the game was using them. It now does that work while the game loads and in menus, and rests while you play
- **Quit and Restart in the launcher work:** before, the game kept running after Quit
- **Updates:** Potato looks here for a new version when it opens and tells you. It installs only when you say so, and only if the
  file is the one published here. Turn it off on the Setup page. It sends nothing about you
- **No more preparing shaders at every update:** prepared shaders stay, unless a version really changes how they are made. A new
  graphics driver still needs it

**Coming from 5.0?** Close the game and Potato, then run the new `Potato-Setup.exe` and choose the same folder. Your saves, settings,
keys, mods and prepared shaders stay. With the portable version, unzip over the old folder but keep your own `potato.ini`,
`controls.ini` and `data` folder. From now on Potato tells you about updates itself.

## Download

| File | What it is |
| --- | --- |
| `Potato-Setup.exe` | Installer. Choose a folder, then your game's folder |
| `Potato-5.0.9-portable.zip` | The same without installing: unzip it into an empty folder and start `Potato.exe` |
| `Potato-5.0.9-source.zip` | The complete source code of this release |

The files are not signed, so Windows SmartScreen may warn about an unknown publisher. Compare the file with `SHA256SUMS.txt` before
you run it.

## First start

1. Open Potato and choose the folder with `game_scarlett_master.exe`.
2. Keep the mode it suggests for your card.
3. Let it prepare the shaders once. This takes several minutes.
4. Potato offers to get the upscaling files from NVIDIA, Intel and AMD. It asks first and checks every file.

## What it does

- Five modes: Ultra Performance (no ray tracing, GTX), Performance (RTX 2050 and other light cards), Balanced (RTX 4 to 6 GB), Quality (RTX 8 to 10 GB),
  Ultra Quality (RTX 12 GB and more), and one button that sets everything for your card
- In heavy scenes far and small things become simpler until the scene is light again
- The world map and menus run at up to 60 frames a second
- Frame generation with XeSS (default), FSR or DLSS, its own menu (F10) and performance panel (F9)
- Automatic copies of your saves, mods folder, rain fix

## Know before you use it

- Tested on one PC only: RTX 3050 laptop 4 GB, i5-11400H, 24 GB RAM, mostly in Balanced, drawn at 1280x720 and shown at 1920x1080
- There the game itself draws about 20 to 29 frames a second on foot, 15 to 19 on drives and 12 to 14 in a five-star chase with
  explosions. Frame generation roughly doubles what you see. In 37 minutes without a break it did not crash or get slower
- Streets are fuller than in 5.0.6 while driving, and that costs frames. If you prefer speed, lower **Crowd density** and
  **Traffic density** in Settings
- Now and then the character does not raise a weapon for a few seconds after switching. The cause is not known yet
- The other modes have not been played on the cards they are meant for
- OptiScaler was tested on the same PC with DLSS, XeSS and FSR as its upscaler, not on AMD or Intel cards, and not with its own frame
  generation
- **Laptops: heat costs frames.** On my test laptop the card reaches 87 degrees and then uses only about half of its power. A cooling
  pad, clean fans and the fan profile of your laptop's maker can give more frames a second than any setting
- **GTX 10 and older, and RX 5000 and older, have no mesh shaders, which the game needs.** They belong to Ultra Performance by their speed, but
  Potato will most likely say that the game cannot run on them. GTX 16, RTX, RX 6000 and Intel Arc have them
- The crash `0xC0000409` came only now and then, so no test can prove it is gone for good. If the game still closes by itself, send
  the crash code Potato shows

## Licence

GPL-3.0-or-later. The engine is a modified version of open source code, based on [larp](https://github.com/larpcity/larp); it is not an official
release of any other project. The changes are listed in `POTATO-CHANGES.md`, the authors in `NOTICE` and `CREDITS.md`. If you
pass Potato on, pass on its source code, notices and credits too.
