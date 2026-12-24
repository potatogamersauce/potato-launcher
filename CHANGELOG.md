# Potato 5.0

An Xbox Series compatibility launcher and engine for Windows, tuned for graphics cards with 4 GB. Made by Alyong.

It is built for and tested with **one game**, the one whose program is `game_scarlett_master.exe`. You need your own copy of it.

Unofficial fan project. It contains no game files and does not get you the game. Not made, approved or supported by Microsoft, the
makers of the game, or the authors of the projects it is based on.

## Download

| File | What it is |
| --- | --- |
| `Potato-Setup.exe` | Installer. Choose a folder, then your game's folder |
| `Potato-5.0-portable.zip` | The same without installing: unzip it into an empty folder and start `Potato.exe` |
| `Potato-5.0-source.zip` | The complete source code of this release |

The files are not signed, so Windows SmartScreen may warn about an unknown publisher. Compare the file with `SHA256SUMS.txt` before
you run it.

## First start

1. Open Potato and choose the folder with `game_scarlett_master.exe`.
2. Keep the mode it suggests for your card.
3. Let it prepare the shaders once. This takes several minutes.
4. Potato offers to get the upscaling files from NVIDIA, Intel and AMD. It asks first and checks every file.

## What it does

- Four modes: Performance (no ray tracing, GTX), Performance Quality (RTX 4 GB), Quality (RTX 6 GB), Ultra Quality (RTX 8-24 GB)
- In heavy scenes far and small things, people and cars become simpler until the scene is light again
- The world map and menus run at up to 60 frames a second
- Frame generation with XeSS (default), FSR or DLSS, its own menu (F10) and performance panel (F9)
- Automatic copies of your saves, mods folder, rain fix

## Know before you use it

- Tested on one PC only: RTX 3050 laptop 4 GB, i5-11400H, 24 GB RAM, in Performance Quality at 1280x720
- There the game itself drew 22 frames a second on average in the last played test, with short dips to 14; frame generation roughly
  doubles what you see. That test was 12 minutes. An earlier, longer one, before the last changes, fell to about 9 in the busiest
  places, and those have not been played again since
- The other three modes have not been played on the cards they are meant for
- GTX 10 and older cards have no mesh shaders and will probably not run the game
- One crash in NVIDIA's driver, seconds after the world appeared, was seen in an earlier version and is not proven gone

## Licence

GPL-3.0-or-later. The engine is a modified version of [AMER](https://github.com/MorizBrasco/amer) v6.0.3 by Moriz Brasco, based on
[larp](https://github.com/larpcity/larp); it is not an official AMER release. The changes are listed in `POTATO-CHANGES.md`. If you
pass Potato on, pass on its source code, notices and credits too.
