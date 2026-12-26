# NightCoderScreenSaver

A screen saver for Windows, written in Rust: a robot working late at its desk, seen from behind.
It types, stops now and then for a sip of coffee, thinks, and when its ideas and the computer's fall into step the whole room lights up.
Outside the window the weather changes from night to night, and sometimes an owl drops by.
The scene is on the main monitor, and the others stay black.

<p align="center">
  <a href="https://github.com/CodeGator/NightCoderScreenSaver/actions/workflows/check.yml?query=branch%3Amain"><img alt="Check status" src="https://img.shields.io/github/actions/workflow/status/CodeGator/NightCoderScreenSaver/check.yml?branch=main&style=flat-square&label=check&labelColor=16222c&logo=github&logoColor=white"></a>
  <a href="https://github.com/CodeGator/NightCoderScreenSaver/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/CodeGator/NightCoderScreenSaver?style=flat-square&label=release&labelColor=16222c&color=fad21e"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-fad21e?style=flat-square&labelColor=16222c"></a>
  <br>
  <img alt="Runs on Windows x64" src="https://img.shields.io/badge/runs%20on-Windows%20x64-fad21e?style=flat-square&labelColor=16222c">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-fad21e?style=flat-square&labelColor=16222c&logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="https://github.com/CodeGator/NightCoderScreenSaver/releases/latest"><img alt="Download NightCoderScreenSaver for Windows" height="40" src="https://img.shields.io/badge/Download%20for%20Windows-16222c?style=for-the-badge"></a>
</p>

![A robot at its desk, with ideas circling its head and the monitor](docs/images/nightcoder.png)

## Install

Download the `.msi` from the
[latest release](https://github.com/CodeGator/NightCoderScreenSaver/releases/latest) and run it,
then choose **NightCoderScreenSaver** in Windows' screen saver settings. The
installer is not code-signed, so Windows may warn before running it.

## Build

```powershell
cargo build --release
Copy-Item target\release\NightCoderScreenSaver.exe target\release\NightCoderScreenSaver.scr
```

Copy `NightCoderScreenSaver.scr` somewhere permanent, then right click it and choose
**Install**. Windows runs the file from where it is.

To build the installer (`.msi`), run `tools\build-installer.ps1`. It needs the WiX Toolset v5.

## Switches

| Switch | Does |
| --- | --- |
| `/s` | Run full screen |
| `/p <handle>` | Draw in the preview box |
| `/c` or none | Show the settings |
| `/shot <seconds> <file.png> [width height [weather]]` | Save one moment as a picture, to look at a change |

## Where things are

| Path | Holds |
| --- | --- |
| `src/model.rs` | What happens from one moment to the next |
| `src/sky.rs` | The weather and the owl |
| `src/art.rs` | The painted room, desk and robot |
| `src/text.rs` | The computer screen and the ideas |
| `src/scene.rs`, `src/nightcoder.wgsl` | Drawing |
| `src/gpu.rs` | The graphics device |
| `src/saver.rs` | Windows, timer and input |
| `src/shot.rs` | `/shot` |
| `src/solo.rs` | Keeps CodeGator screen savers from running on top of one another |
| `src/host.rs` | Whether the computer is on its battery |
| `src/settings.rs` | The Settings dialog |
| `src/options.rs` | Settings stored in the registry |
| `src/about.rs` | The About window |
| `assets/` | The About icon |

The lettering is drawn with Consolas, which comes with Windows.

## Settings

| Setting | Does |
| --- | --- |
| Quality | Low, Medium or High. Choose a lower one if it stutters or the computer runs hot |
| Failed Syncs | Never, now and then or often |
| Activity | From 1, calm, to 5, lively |
| Go Dark After | 15 minutes, 30 minutes, 1 hour, or never, to protect the display |
| Dim and slow down on battery | Dimmer, and half as much work, while unplugged |

<img alt="The Settings window" src="docs/images/settings.png" width="304">

Each night brings its own weather: clear, cloudy, rain, a thunderstorm, snow or fog. The owl
comes on most nights, except stormy ones. There is no sound.

## Battery

With **Dim and slow down on battery**, the screen saver is dimmer, coarser and draws half as often
while the computer is unplugged.

## License

MIT; see [LICENSE](LICENSE).

Copyright (c) 2026 CodeGator
