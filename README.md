<p align="center"><img src="docs/img/aperture/brand.png" alt="Aperture â€” a quieter view of your system" width="100%"></p>

<p align="center"><b>A native system display for the Thermalright Trofeo Vision 9.16â€³.</b><br>Large type. Complete readings. A little less noise.</p>

<p align="center"><a href="#the-collection">The collection</a> Â· <a href="#get-started">Get started</a> Â· <a href="docs/CONFIGURATION.md">Configuration</a> Â· <a href="docs/DEVELOPMENT.md">Build & contribute</a></p>

## New in 4.4

| Layout | Idea |
| :-- | :-- |
| **Skyline** | A living sky: time of day, real weather, sun and moon, and a city whose buildings are the last two minutes of CPU and GPU load. Windows light up at night. |
| **Blocks** | Fields of color with huge figures. |
| **Heat** | The last two minutes as a heat map per section. |
| **Ticket** | Boarding passes; the barcode fills with the load. |

![Skyline](docs/img/aperture/skyline.png)
![Blocks](docs/img/aperture/blocks.png)
![Heat](docs/img/aperture/heat.png)
![Ticket](docs/img/aperture/ticket.png)

- **Eight palettes**: Aurora, Sunset, Cobalt, Matcha, Nord, Dracula, Gruvbox, Mocha.
- **Reported problems fixed**: missing CPU temperature / power / fan now explain themselves and have a *Fix it* button; jetAudio, Winamp, foobar2000, VLC and other players without media controls show their song; NVIDIA cards show name, load, VRAM and fan; choose the card with two GPUs.
- **Lighter**: layouts draw 3 to 4 times faster and memory use is about half.

## New in 4.3.1

- **Linux.** A package for Arch, CachyOS and other x86_64 distributions with a one-command installer (udev rule, fan driver, systemd user service, app menu). The settings app runs natively on Wayland and X11.
- The Windows updater keeps your `trofeo.conf` in every case.

## New in 4.3

- **See the real panel in the app.** "Live display" under the preview shows exactly what the screen shows, once a second.
- **One-click updates.** The app tells you when a new release is out, downloads and verifies it, keeps your `trofeo.conf` and restarts the display by itself, with no administrator prompt.
- **Restart without UAC**, quick looks (six ready-made layout and palette pairs), a smooth crossfade between layouts, pump and case fan widgets, and a "Copy diagnostics" button for bug reports.

![Settings: layouts](docs/img/aperture/app-layouts.png)

## New in 4.2

| Layout | Idea |
| :-- | :-- |
| **Board** | An airport departure board: every number on split-flap tiles, one row per section. |
| **Studio** | Paper and ink: a light spec sheet with black numbers, hairlines and one orange accent. |
| **Pulse** | A live chart of the last two minutes for CPU, GPU and network, the readings under it. |
| **Cluster** | A car instrument cluster: three dials with a real scale, the album cover on the side. |

![Board](docs/img/aperture/board.png)
![Studio](docs/img/aperture/studio.png)
![Pulse](docs/img/aperture/pulse.png)
![Cluster](docs/img/aperture/cluster.png)

- **CPU fan without other software.** The fan speeds are read straight from the motherboard's Super I/O chip (Nuvoton, ITE, Fintek; MSI boards with their header names) through the PawnIO driver already used for the CPU temperature. HWiNFO or LibreHardwareMonitor are only needed on boards that cannot be read.
- **Accurate game FPS.** Rewritten the way PresentMon measures: frames are timed from Windows' own present events (DirectX 9-12, plus Vulkan / OpenGL through the graphics kernel), averaged over the last second of the game's frames. Browsers, launchers, Discord and the desktop are never shown as "the game"; the GPU driver's fullscreen counter is no longer used while real measurement works.
- **Sharp album covers.** The cover keeps its full resolution and is resized once per size with Lanczos / Catmull-Rom, instead of being shrunk to 160 px and stretched back.
- **A new settings app.** Side navigation, every layout (38) and every palette (20) visible with filters, a live Sensors page (temperatures, fans, FPS and where each comes from), a cleaner Customize page, a restart button that finds the real autostart task.

![Settings: sensors](docs/img/aperture/app-sensors.png)

## The collection

Seven compositions built for the panel's 1920 × 462 canvas share one information model, next to Focus, Grid and the Signature set (Stack, Mosaic, Mixer, Chart, Player, Tint, Glass, Gauge, Swiss) and the Classic set (Classic, Cockpit, Bento, Terminal, Chamfer, Rings, Dots). Five portrait layouts are available for a vertically mounted panel.

| Layout | Composition |
| :-- | :-- |
| **Panorama** | Three large instruments and a compact context footer. |
| **Cinema** | Large album artwork and a dense hardware console. |
| **Axis** | A shallow context bar above three equal hardware instruments. |
| **Ledger** | Three precise hardware rows with a separate context column. |
| **Duet** | CPU and GPU across two wide stages; memory has its own rail. |
| **Orbit** | Fine gauge arcs around the hardware numbers; a central clock and music column. |
| **Atelier** | Album art leads, with a complete hardware desk alongside it. |

![Axis](docs/img/aperture/axis.png)
![Orbit](docs/img/aperture/orbit.png)

*Images are rendered by the program using sample data, not measurements from a live PC.*

**Palettes.** Soft: Mineral, Frost, Blush, Sand, Iris, Lagoon (one accent on neutral surfaces). Vivid: NZXT, Graphite, Crimson, Arctic, Ember, Neon (a color per section on black). Or pick your own color: a whole matching palette is built from it.

## What you can see

- **CPU:** temperature, load, power, clock, fan RPM, uptime and network throughput.
- **GPU:** temperature, hotspot, load, power, fan, clock, VRAM and FPS with frame time.
- **Memory & storage:** memory use, free memory, SSD temperature, disk capacity use and read/write throughput.
- **Context:** clock, date, current weather, a three-day forecast, album art, track title, artist and elapsed/total time.

Readings depend on the hardware and sensor source. Unavailable sensors show `--`; they are never replaced with invented values. The display does not replace VRAM with FPS when a game starts.

## Get started

### Windows

1. Download **`aperture-windows.zip`** from [Aperture releases](https://github.com/HuyBruh/Aperture/releases/latest). The source ZIP is for developers and contains no executable.
2. Extract the entire package into a permanent folder. Close Thermalright TRCC so it releases the USB display.
3. Run **`Aperture.bat`** to open settings. Run **`scripts/install.bat`** if you want sensor-driver setup and automatic startup. Windows may ask for elevation.
4. Select a layout and palette. Settings are saved in `trofeo.conf` and picked up by the display program.

The package contains two executables: `aperture.exe` for settings, and `aperture-display.exe` for the USB display. The display service is now named `ApertureDisplay`. Existing `trofeo.conf` settings remain supported; the installer replaces the previous scheduled task.

**Upgrading from HuyBruh Dash:** back up your current folder and keep your existing `trofeo.conf`. The new default configuration is only for fresh installs. See [migration](docs/MIGRATION.md) before replacing a running installation.

### Sensors

| Reading | Source |
| :-- | :-- |
| CPU temperature / power | PawnIO on supported AMD/Intel CPUs; external sensor fallback |
| CPU fan / case fans | The motherboard's Super I/O chip through PawnIO; LibreHardwareMonitor or HWiNFO as a fallback |
| GPU telemetry | GPU interfaces and supported external sensor sources |
| Game FPS | ETW present events (DirectX 9-12, Vulkan, OpenGL); the display service runs elevated |
| Weather | Open-Meteo; a configured city or IP-based location |
| Now playing | Windows media controls; `playerctl` on Linux |

Open **Sensors** in the settings app to see live readings, their source, and to pick the CPU fan (or an AIO pump). Availability varies by machine. Weather needs an internet connection.

### Linux (Arch, CachyOS, Fedora, Ubuntu, x86_64)

```sh
tar xzf aperture-linux-x86_64.tar.gz
cd aperture
./install.sh
```

`install.sh` copies Aperture to `~/.local/share/aperture`, installs the udev rule for USB access without root, offers to load the motherboard fan driver and to allow the CPU energy counter (CPU power), starts the display as a systemd user service and adds Aperture to the app menu. Run it again from a newer package to update (your `trofeo.conf` is kept), or update from the app. Install `playerctl` for now playing. Game FPS is Windows-only. `~/.local/share/aperture/uninstall.sh` removes everything.

To build from source, see [development](docs/DEVELOPMENT.md); `tools/package-linux.sh` makes the package.

## Project structure

```text
src/dashboard/       Aperture collection renderer and generated geometry
design/              Canonical layout geometry and palette specifications
assets/brand/        Vector mark and application icons
windows/             Portable defaults, launchers and installation scripts
tools/               Design generation, checks, rendering and packaging
docs/                Configuration, migration, development and release evidence
```

Legacy renderers and upstream integrations remain in `src/` for compatibility. The new collection is isolated so a layout change does not require changes to sensor collection or the USB protocol.

## Performance & validation

The 3.x performance measurements were for older layouts on one PC at idle. They are [preserved as history](docs/history/v3.3-README.md), not presented as benchmarks of this rework. A fresh measurement is required before claiming a CPU or RAM budget for Aperture.

See [validation](docs/VALIDATION.md) for the exact checks performed and remaining hardware coverage. A successful preview render verifies the renderer, not every physical LCD or sensor configuration.

## Credits & license

By **Huy**, previously HuyBruh Dash. Built on [haven80/trofeo-lcd-rs](https://github.com/haven80/trofeo-lcd-rs), [sukualam/trofeo-lcd](https://github.com/sukualam/trofeo-lcd) and the protocol work in [Lexonight1/thermalright-trcc-linux](https://github.com/Lexonight1/thermalright-trcc-linux). AI-assisted implementation includes Claude and Codex. Full provenance is in [NOTICE.md](NOTICE.md).

Inter and Chakra Petch are distributed under the SIL Open Font License; their notices remain in `assets/`. **[GPL-3.0-or-later](LICENSE)**. Not affiliated with Thermalright.
