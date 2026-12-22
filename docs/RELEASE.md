## Aperture 4.4

**Windows:** download **aperture-windows.zip**, unzip over your Aperture folder and restart the display (from 4.3 on the app offers the update itself). Your `trofeo.conf` is kept. First install: run `scripts\install.bat`.
**Linux** (Arch, CachyOS, Fedora, Ubuntu 24.04+, x86_64): download **aperture-linux-x86_64.tar.gz**, unpack it and run `./install.sh`.

### Reported problems, fixed
- CPU temperature, power and fan showing "--" (#3): the app now says why and has a **Fix it** button; the driver is tried again every 20 seconds.
- Songs from jetAudio, Winamp, foobar2000, VLC and other players without Windows media controls (#2).
- NVIDIA cards: name, load, VRAM and fan (#1). With two graphics cards, choose one in Sensors.
- Song titles in Japanese, Korean, Chinese and Cyrillic on Linux.

### New
- Four layouts: **Skyline** (living sky and city), **Blocks**, **Heat**, **Ticket**.
- Eight palettes: Aurora, Sunset, Cobalt, Matcha, Nord, Dracula, Gruvbox, Mocha.
- Pick exactly which layouts rotate.

### Lighter
- Layouts draw 3 to 4 times faster, memory use is about half (77 MB to 40 MB on the author's PC).

The NVIDIA, two-GPU, jetAudio and Fix it changes could not be tested on that hardware here: if something is still wrong, open an issue and paste **Sensors > Copy diagnostics**.
