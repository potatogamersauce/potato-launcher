<p align="center"><img src="launcher/setup/pictures/banner.jpg" alt="Potato" width="100%"></p>

<h1 align="center">Potato</h1>

<p align="center"><b>An Xbox Series compatibility launcher and engine for Windows, made for modest graphics cards.</b><br>Made by Alyong</p>

<p align="center">
<a href="https://github.com/potatogamersauce/potato-launcher/releases/latest"><b>Download the installer or the portable zip</b></a>
&nbsp;·&nbsp; <a href="#start">Start</a> &nbsp;·&nbsp; <a href="#modes">Modes</a> &nbsp;·&nbsp; <a href="#good-to-know">Good to know</a> &nbsp;·&nbsp; <a href="#build">Build</a>
</p>

<p align="center"><img src="launcher/setup/pictures/launcher.png" alt="The Potato launcher" width="85%"></p>

> **Unofficial fan project.** There are no game files here, and Potato does not get you a game: you need your own copy. It is not made,
> approved or supported by Microsoft, by the makers of any game, or by the authors of the projects it is based on.

## What you get

- **Five modes, one engine.** Every mode starts from the game's own settings and changes only what the card needs
- **One button for everything.** "Set everything for me" picks the mode, settings and frame cap for your card, with an undo
- **Lighter heavy scenes.** When the frame rate drops, far and small things become simpler until the scene is light again
- **Frame generation.** XeSS by default, with FSR and DLSS as options
- **Fewer stutters.** Shaders are prepared before you play
- **Its own menu in the game.** `F10` for settings, restart and quit, `F9` for the performance panel
- **First person view,** on foot and driving, as wide as you like. The width is based on [Native First Person](https://github.com/0xAuro/NativeFirstPerson) by 0xAuro
- **Update check for your mods** from their own GitHub pages
- **Save copies.** One is made at every start

## Start

1. Get `Potato-Setup.exe`, or the portable zip, from [Releases](https://github.com/potatogamersauce/potato-launcher/releases/latest).
2. Choose the folder of your game: the one with `game_scarlett_master.exe`. Potato is built for and tested with that one game only.
3. Keep the mode it suggests, let it prepare the shaders once, and press **Play**.

Windows may warn about an unknown publisher, as the files are not signed. `SHA256SUMS.txt` in the release lets you check them.

## Modes

| Mode | For | Ray tracing |
| --- | --- | --- |
| Ultra Performance | GTX series, any VRAM<br>RX 400 to 5000 series, any VRAM<br>any card that needs the most fps | off |
| Performance | RTX 2050, or any RTX for more speed<br>RX 6400 to 6600 series | on |
| **Balanced** | RTX 20 to 50 series, 4 to 6 GB<br>RX 6700 to 9060 series, 8 to 12 GB<br>Arc series, 6 to 16 GB | on |
| Quality | RTX 20 to 50 series, 8 to 10 GB<br>RX 6000 to 7000 series, 16 GB | on |
| Ultra Quality | RTX 30 to 50 series, 12 to 32 GB<br>RX 7900 to 9070 series, 16 to 24 GB | on |

## Good to know

- Tested on one PC: an RTX 3050 laptop with 4 GB, mostly in Balanced. The other modes have not been played on the cards they are for
- There the game itself drew about 22 frames a second in the last test, before frame generation. Very busy places can be much slower;
  the [changelog](CHANGELOG.md) has the figures
- The card needs mesh shaders. GTX 10 and older, and RX 5000 and older, do not have them and will most likely not work
- Prepared shaders and textures take up to 20 GB

## Based on

The engine is a **modified version of open source code** (GPL-3.0), based on [larp](https://github.com/larpcity/larp). It is not an
official release of any other project. What was changed, and when, is in
[engine/POTATO-CHANGES.md](engine/POTATO-CHANGES.md); the authors are named in [NOTICE](NOTICE) and [CREDITS.md](CREDITS.md).

## Thanks

- [Kerosene](https://github.com/ACDevkit/Kerosene) by ACDevkit and [ViceHook](https://github.com/0x000NULL/vicehook) by 0x000NULL: the trainer and script hook
  that the Mods tab can get for you (both MIT). They are not part of Potato and come from their own pages
- [Native First Person](https://github.com/0xAuro/NativeFirstPerson) by 0xAuro (GPL-3.0): the first person view width and its button in the camera menu

## Build

<details><summary>For developers</summary>

You need Windows 11, Rust (the version in `engine/rust-toolchain.toml`), the Visual Studio C++ build tools, a Windows SDK with
`dxc.exe`, the .NET 8 SDK and Git Bash.

```
bash build.sh engine       # engine/target/final/release/larp.exe and engine/target/shader-replace*
bash build.sh launcher     # out/Potato.exe
bash build.sh installer    # out/Potato-Setup.exe
```

`engine/` is the engine, in Rust. `launcher/` is the launcher, in C# (WPF, .NET Framework 4.8, which Windows includes), and
`launcher/setup/` the installer. The installer also needs a few files from Microsoft and SDL; [redist/README.md](redist/README.md)
says which. NVIDIA's, Intel's and AMD's upscaling files are not part of this project: the launcher gets them from their makers when
the player agrees, and checks every file.

The replacement shaders in the release are not byte for byte what a build of these sources makes. If lamps look wrong with your own build,
take the folders `shader-replace` and `shader-replace-no-rays` from the portable version.

</details>

## Featured mods

**Mods and add-ons** includes installers for [Adaptive FPS Guardian](https://github.com/nocturnalworship5-glitch/gta6-adaptive-fps-guardian)
and [AllGarages99](https://github.com/psd8p9czyk-lang/AllGarages99). Potato checks the pinned download hashes before installing.
Guardian installs the [VISE](https://github.com/letilav0/VISE) Luau runtime if needed. Enable the script from the same page when
you want to test it. The stock Guardian profile targets 8 GB cards. AllGarages99 requires ViceHook and a compatible game build.
Back up your save before enabling it, and enable Potato's **Use mods** switch to load it.

## Licence

GPL-3.0-or-later, see [LICENSE](LICENSE). If you pass Potato on, pass on its source code, the notices and the credits as well.
