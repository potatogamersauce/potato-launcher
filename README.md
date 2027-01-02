<p align="center"><img src="launcher/setup/pictures/banner.jpg" alt="Potato" width="100%"></p>

<p align="center"><img src="launcher/potato.png" alt="" width="96"></p>

<h1 align="center">Potato</h1>

<p align="center"><b>An Xbox Series compatibility launcher for Windows with two engines, made so that modest graphics cards can play too.</b><br>Made by Alyong</p>

<p align="center">
<a href="https://github.com/potatogamersauce/potato-launcher/releases/latest"><img src="https://img.shields.io/github/v/release/potatogamersauce/potato-launcher?label=download&color=e8862e" alt="Download the latest version"></a>
<a href="https://github.com/potatogamersauce/potato-launcher/releases"><img src="https://img.shields.io/github/downloads/potatogamersauce/potato-launcher/total?color=3b6ea8" alt="Downloads"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0-555" alt="GPL-3.0"></a>
</p>

<p align="center">
<a href="#start">Start</a> &nbsp;·&nbsp; <a href="#two-engines">Two engines</a> &nbsp;·&nbsp; <a href="#modes">Modes</a> &nbsp;·&nbsp; <a href="#will-it-run-on-my-card">My card</a> &nbsp;·&nbsp; <a href="#keys">Keys</a> &nbsp;·&nbsp; <a href="#if-something-goes-wrong">Help</a> &nbsp;·&nbsp; <a href="#build">Build</a> &nbsp;·&nbsp; <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center"><img src="launcher/setup/pictures/launcher.png" alt="The Potato launcher" width="85%"></p>

> **Unofficial fan project.** There are no game files here, and Potato does not get you a game: you need your own copy. It is not made,
> approved or supported by Microsoft, by the makers of any game, or by the authors of the projects it is based on.

## Start

1. Get **`Potato-Setup.exe`**, or the portable zip, from [Releases](https://github.com/potatogamersauce/potato-launcher/releases/latest).
2. Choose the folder of your game: the one with `game_scarlett_master.exe`. Potato is built for and tested with that one game only.
3. Potato looks at your graphics card and picks the mode and the settings. **Auto-Configure** does that again at any time, and there is an undo.
4. Press **Play**. The first start prepares the shaders once. That takes half an hour to an hour on a laptop, and only once.

Windows may warn about an unknown publisher, as the files are not signed. `SHA256SUMS.txt` in the release lets you check them.

## Two engines

You switch between them on the Play page. Both use the same saves, settings, keys and mods, and the small performance bar in the game (`F9`)
says which one is running.

| | Native PC | Classic |
| --- | --- | --- |
| Best for | More fps, above all on cards with 4 GB | The older, longer tested engine |
| First start | Makes its own shaders on your PC once, 52 minutes on my laptop | Prepares shaders once, 32 minutes on my laptop |
| On my RTX 3050 laptop, 1280x720, Balanced | about 23 to 30 real fps | about 17 to 21 real fps |
| Frame Warp, Neural Rendering | yes | no |

"Real fps" is what the game itself draws, before frame generation.

## What you get

- **Settings that fit your card.** Five modes, and one button that sets all of it
- **Ray tracing is never needed.** Cards without it get shadow maps and a light estimate of their own, so rooms and streets are still lit
- **Frame generation.** XeSS 2x by default on every card, with FSR and DLSS as options
- **Lighter heavy scenes.** When the frame rate drops, far and small things become simpler until the scene is light again
- **Its own menu in the game** for settings, mods, restart and quit, and a performance panel
- **Trophies** with pop-ups, **first person** on foot and driving, **free camera**
- **Mods.** Turn them on and off, get updates, and see which of their keys clash
- **Save copies.** One is made at every start

## Modes

| Mode | For | Ray tracing |
| --- | --- | --- |
| Ultra Performance | GTX 16 series, any card that needs the most fps | off |
| Performance | RTX 2050, RX 6400 to 6600 series, or any RTX for more speed | on |
| **Balanced** | RTX 20 to 50 series with 4 to 6 GB, RX 6700 to 9060 series, Arc | on |
| Quality | 8 to 10 GB | on |
| Ultra Quality | 12 GB and more | on |

On a card without ray tracing every mode runs without it by itself.

## Will it run on my card?

The game needs **mesh shaders**. Windows 11 and a current driver are needed too.

| Card | Runs? | What was checked |
| --- | --- | --- |
| RTX 3050 Laptop, 4 GB | yes | **Played**, both engines, with and without ray tracing |
| Other RTX 20, 30, 40 and 50 | should | Settings chosen and checked by program, not played by me |
| GTX 16 series | should, without ray tracing | The same path was played on my RTX card with ray tracing off |
| RX 6000, 7000, 9000 | should | Settings chosen and checked by program, not played by me |
| Arc A and B series | should | Settings chosen and checked by program, not played by me |
| GTX 10 and older, RX 5000 and older | **no** | They have no mesh shaders |

If you play on a card I have not got, please tell me how it goes.

## Keys

| Key | What it does |
| --- | --- |
| `F9` | Performance panel: off, small, full |
| `F10` | The Potato menu: settings, mods, restart, quit |
| `F7` or `V` | First person |
| Share + Options | The Potato menu on a controller |

Everything can be changed on the Keyboard page. If a mod wants one of these keys, Potato moves its own.

## If something goes wrong

- **Low fps or stutter on 4 GB:** use the Native PC engine, 1280x720 and Balanced or Performance, and close browsers
- **"Windows restarted the graphics driver":** the message in the launcher says what to try on your PC first
- **Strange picture:** Settings page, *Reset to Recommended*. Then try with mods off
- **Anything else:** Sessions page, *Export Logs (.zip)*, and send it with your card, mode and engine in an
  [issue](https://github.com/potatogamersauce/potato-launcher/issues)

Prepared shaders and textures take up to 20 GB.

## Based on

The engines are **modified versions of open source code** (GPL-3.0), based on [larp](https://github.com/larpcity/larp) and other projects. This is
not an official release of any of them. What was changed, and when, is in [engine/POTATO-CHANGES.md](engine/POTATO-CHANGES.md); every author and
project is named in [NOTICE](NOTICE) and [CREDITS.md](CREDITS.md).

## Thanks

- [Kerosene](https://github.com/ACDevkit/Kerosene) by ACDevkit and [ViceHook](https://github.com/0x000NULL/vicehook) by 0x000NULL: the trainer and script hook
  that the Mods tab can get for you (both MIT). They are not part of Potato and come from their own pages
- [Native First Person](https://github.com/0xAuro/NativeFirstPerson) by 0xAuro (GPL-3.0): the first person view width and its button in the camera menu

## Build

<details><summary>For developers</summary>

You need Windows 11, Rust (the version in `engine/rust-toolchain.toml`), the Visual Studio C++ build tools, a Windows SDK with
`dxc.exe`, the .NET 8 SDK and Git Bash.

```
bash build.sh engine       # Classic: engine/target/release/larp.exe
bash build.sh native       # Native PC: potato_native.dll, potato-native.exe and potato-pack.exe
bash build.sh launcher     # out/Potato.exe
```

`engine/` has both engines, in Rust (`engine/native` is the Native PC one). `launcher/` is the launcher, in C# (WPF, .NET Framework 4.8, which
Windows includes), and `launcher/setup/` the installer, which `launcher/setup/pack.sh` puts together from finished builds. The installer also needs
a few files from Microsoft and SDL; [redist/README.md](redist/README.md) says which. NVIDIA's, Intel's and AMD's upscaling files are not part of
this project: the launcher gets them from their makers when the player agrees, and checks every file.

The replacement shaders in the release are not byte for byte what a build of these sources makes. If lamps look wrong with your own build,
take the folders `shader-replace` and `shader-replace-no-rays` from the portable version.

</details>

## Licence

GPL-3.0-or-later, see [LICENSE](LICENSE). If you pass Potato on, pass on its source code, the notices and the credits as well.
