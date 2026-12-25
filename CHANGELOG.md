# Potato 5.0.4

An Xbox Series compatibility launcher and engine for Windows, tuned for graphics cards with 4 GB. Made by Alyong.

It is built for and tested with **one game**, the one whose program is `game_scarlett_master.exe`. You need your own copy of it.

Unofficial fan project. It contains no game files and does not get you the game. Not made, approved or supported by Microsoft, the
makers of the game, or the authors of the projects it is based on.

## New in 5.0.4

- **New logo** in the launcher, the installer and the program icon
- Nothing else changed. The engine is the same as in 5.0.1 to 5.0.3, so your prepared shaders stay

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
| `Potato-5.0.4-portable.zip` | The same without installing: unzip it into an empty folder and start `Potato.exe` |
| `Potato-5.0.4-source.zip` | The complete source code of this release |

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
- The crash fix in 5.0.1 removes the cause found in two crash records. In the last test, a drive of 15 minutes that
  ran by itself, there was no crash. It came only now and then, so that does not prove it is gone for good. If the game still closes by itself, send the crash code Potato shows

## Licence

GPL-3.0-or-later. The engine is a modified version of [AMER](https://github.com/MorizBrasco/amer) v6.0.3 by Moriz Brasco, based on
[larp](https://github.com/larpcity/larp); it is not an official AMER release. The changes are listed in `POTATO-CHANGES.md`. If you
pass Potato on, pass on its source code, notices and credits too.
