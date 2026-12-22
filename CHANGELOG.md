# Changelog

## 4.4.0

Fixes for problems people reported:

- **CPU temperature, power and fan showing "--"** (issue #3). All three come through the PawnIO driver. The display now tries it again every 20 seconds instead of giving up at the start, reports why it fails (not installed, no administrator rights, not running), and the app shows a banner on every page with a **Fix it** button that repairs the installation. Setup downloads PawnIO from its own releases (signature checked) when winget is missing.
- **No song from jetAudio** (issue #2). Players that do not register with the Windows media controls are read from their window title: jetAudio, Winamp, foobar2000, AIMP, VLC, MusicBee, MediaMonkey, MPC, PotPlayer, KMPlayer, XMPlay and others. A paused browser tab no longer hides a player that is playing.
- **NVIDIA cards** (issue #1): the real name, the card's own load, VRAM, fan percent and fan RPM; several cards supported; NVML and nvidia-smi on Linux too.
- **Choosing the graphics card**: a list in Sensors (`pro_gpu`). The load is that card's own; an iGPU and a graphics card are no longer added together.
- Song titles in Japanese, Korean, Chinese, Cyrillic and more, from the system's fonts (Linux showed "?").
- Linux: name, VRAM and clock of AMD cards and the SSD temperature. The udev rule is numbered before `73-seat-late.rules`.
- After an update the old program file is removed at once instead of at the next restart of the PC.

New:

- Four layouts: **Skyline** (a living sky with the real time and weather over a city built from the CPU and GPU load), **Blocks** (fields of color, huge figures), **Heat** (the last two minutes as a heat map) and **Ticket** (boarding passes).
- Eight palettes: Aurora, Sunset, Cobalt, Matcha, Nord, Dracula, Gruvbox and Mocha.
- Rotation: pick exactly which layouts take part.
- Sensors shows what Aperture itself uses; "Copy diagnostics" includes the time per step and per thread.

Faster:

- Layouts draw 3 to 4 times faster, the JPEG encoder uses AVX2, the frame is turned and dimmed in one pass, the spectrum is only computed when it is shown, and the GPU load comes from the driver instead of a counter over every process. Measured on one PC: see docs/VALIDATION.md.
- Long titles scroll once every 20 seconds instead of without a break.
- Memory roughly halved (system fonts are only opened for characters that need them).

## 4.3.1

- **Linux package** (`aperture-linux-x86_64.tar.gz`, tested build on glibc 2.39; runs on Arch / CachyOS): `install.sh` installs to `~/.local/share/aperture`, adds the udev rule for USB access without root, offers to load the motherboard fan driver (`nct6683 force=1` on MSI, `nct6775` on other Nuvoton boards) and to allow the RAPL CPU energy counter, starts the display as a systemd user service under `--keep-alive`, and adds Aperture to the app menu. `uninstall.sh` removes it all.
- The settings app on Linux: native Wayland and X11, restart through the user service, live view, self-update from the Linux package, Linux-specific sensor help; game FPS is marked Windows-only.
- Updater fix (Windows): the 4.3.0 install step lost a path separator, so it would have copied the default `trofeo.conf` over yours. Packages now ship the default as `defaults/trofeo.conf`, copied to `trofeo.conf` only on the first start, and the updater skips `trofeo.conf` by name on both systems.
- The udev rule is `70-aperture-lcd.rules` (before systemd's `73-seat-late.rules`, where `uaccess` is applied) and also opens the device to local users, so the display works without root.
- "Display not running" fits the side bar in both languages.

## 4.3.0

- **Live view.** The settings app can show exactly what the panel shows, once a second ("Live display" under the preview).
- **Updates from the app.** Aperture checks GitHub for a newer release when it opens (`update_check = false` turns it off), downloads `aperture-windows.zip`, verifies it against `SHA256SUMS.txt`, replaces the program files while keeping `trofeo.conf`, and restarts the display. No administrator prompt.
- **Restart without UAC.** Under the autostart task (`--keep-alive`) the display program restarts on a request from the app; the app falls back to the elevated restart only for an older or unsupervised display program, and starts the autostart task (or the installer) when nothing runs.
- **Quick looks**: six one-click combinations of a layout and a palette.
- **Smooth layout changes**: a 0.6 s crossfade when the layout, palette or custom canvas changes.
- **Pump and case fans** as canvas widgets (`pump_fan`, `case_fan`), read from the motherboard headers.
- Copy diagnostics for bug reports, app and display versions in the side bar (a mismatch is shown in amber), an Updates section on the Sensors page.
- Unchanged frames are sent to the panel again without rotating and re-encoding them; files left by an update (`*.old.exe`) are removed at the next start.
- Chamfer: the weather sits in the middle of its panel and the album cover is larger. Terminal, Receipt and Blueprint carry the Aperture name.

## 4.2.1

- The seven Aperture layouts redrawn on the Grid kit: equal 12 px gaps and equal columns, room between every value and the next label, heroes sized to the panel, hotspot and core count always shown.
- One weather block for every layout: one line when it fits, the next days as a list in tall panels, no overlapping text.
- One music block: the text always starts at the cover's own edge; large covers carry the title on a soft shade inside the cover.
- Pulse and Cluster show the GPU hotspot (and the core count / total memory).
- Chart's table reads label and value on one line; Dots' weather no longer overlaps.

## 4.2.0

- New layouts: Board (split-flap departure board), Studio (light paper and ink), Pulse (live two-minute charts) and Cluster (car instrument cluster).
- CPU and case fan speeds read directly from the motherboard (Nuvoton NCT67xx/NCT668x, ITE IT86xx/IT87xx, Fintek F718xx) through PawnIO; MSI boards show their header names. HWiNFO / LibreHardwareMonitor remain an optional fallback.
- Game FPS rewritten: QPC time stamps of DXGI, D3D9 and graphics-kernel present events, the busiest swap chain of the game, one-second window anchored on the newest frame; non-games are ignored (`fps_ignore` adds more); the AMD driver counter is only a fallback when ETW cannot start.
- Album covers kept at full resolution and resized once per drawn size with Lanczos / Catmull-Rom.
- Settings app redesigned: side navigation, every layout and palette visible with filters, live Sensors page, cleaner Customize page (English and Vietnamese), restart finds the real autostart task, encoded elevated commands.
- Custom colors build a full multi-hue palette again.
- The status file carries live readings for the settings app and the program version.

## 4.0.0 — Aperture

- Rebrand the settings app, icon, startup mark and portable launchers to Aperture.
- Add Axis, Ledger, Duet, Orbit and Atelier with a complete shared reading model.
- Add Mineral, Frost, Blush, Sand and Iris, using one coordinated accent and contrast-checked secondary text.
- Use Inter in Focus as well as the new collection and Grid.
- Put the curated collection first in settings, enlarge previews and group older landscape layouts separately.
- Make `all` rotate the seven-layout collection and the five new palettes. Explicit old layout and palette keys remain compatible.
- Replace the sprawling default configuration with a documented fresh-install file. Keep the device executable and task names for compatibility.
- Separate design geometry, the new renderer, brand sources, development tooling and migration documentation.
- Prepare a release workflow that builds and packages the actual Aperture settings binary and native preview evidence.

Earlier release notes are preserved in [history](docs/history/v3.3-CHANGELOG.md).
