APERTURE for Linux
A quieter view of your system, on the Thermalright Trofeo Vision 9.16" LCD.

INSTALL (Arch, CachyOS, Fedora, Ubuntu, ... x86_64)
  tar xzf aperture-linux-x86_64.tar.gz
  cd aperture
  ./install.sh

install.sh copies the program to ~/.local/share/aperture, installs the udev rule that
lets you use the display without root, offers to load the motherboard fan driver and
to allow the CPU power counter, starts the display as a systemd user service and adds
Aperture to your app menu. Run it again from a newer package to update; your
trofeo.conf is kept. The app can also update itself (Sensors > Updates).

USE
  Aperture (app menu)                      settings, live view of the panel
  systemctl --user status aperture-display the display service
  journalctl --user -u aperture-display    its log

NEEDS
  playerctl for now playing (sudo pacman -S playerctl).
  The app runs on Wayland and X11.

NOT ON LINUX
  Game FPS (Windows ETW only). Everything else: CPU temperature and power (k10temp,
  coretemp, RAPL), AMD GPU via amdgpu, NVIDIA via NVML, motherboard fans via hwmon,
  weather, now playing, every layout.

REMOVE
  ~/.local/share/aperture/uninstall.sh   (--keep-config keeps your trofeo.conf)

Source and license: https://github.com/HuyBruh/Aperture (GPL-3.0-or-later).
