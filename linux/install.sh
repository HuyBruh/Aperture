#!/usr/bin/env bash
# Aperture for Linux: installs the program for the current user.
#   ./install.sh          install or update (your trofeo.conf is kept)
#   ./install.sh --yes    answer yes to the optional questions
# Asks for sudo only for the udev rule and the optional sensor settings.
set -euo pipefail

SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEST="${APERTURE_HOME:-$HOME/.local/share/aperture}"
UNIT_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
APPS_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
YES=0
[ "${1:-}" = "--yes" ] && YES=1

say()  { printf '\033[1;36m==>\033[0m %s\n' "$*"; }
ok()   { printf '\033[1;32m ok\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m  !\033[0m %s\n' "$*"; }
ask()  { # ask "question" -> 0 for yes
    [ "$YES" = 1 ] && return 0
    local a; read -r -p "    $1 [Y/n] " a || true
    case "${a:-y}" in [yY]*) return 0;; *) return 1;; esac
}

if [ "$(id -u)" -eq 0 ]; then
    echo "Run ./install.sh as your normal user, not with sudo: it asks for sudo when it needs it."
    exit 1
fi
if [ ! -f "$SRC/aperture-display" ]; then
    echo "aperture-display was not found next to install.sh. Download aperture-linux-x86_64.tar.gz"
    echo "from https://github.com/HuyBruh/Aperture/releases/latest and run install.sh from it."
    exit 1
fi

say "Installing Aperture to $DEST"
mkdir -p "$DEST"
if [ "$SRC" != "$DEST" ]; then
    # new files are written next to the old ones and renamed over them, so a running
    # display keeps working until it restarts; trofeo.conf is never replaced
    (cd "$SRC" && find . -type f ! -path ./trofeo.conf ! -path ./trofeo.config ! -path './trofeo-*' -print0) |
        while IFS= read -r -d '' f; do
            mkdir -p "$DEST/$(dirname "$f")"
            cp -f "$SRC/$f" "$DEST/$f.new" && mv -f "$DEST/$f.new" "$DEST/$f"
        done
fi
chmod +x "$DEST/aperture-display" "$DEST/aperture" "$DEST/install.sh" "$DEST/uninstall.sh"
if [ ! -f "$DEST/trofeo.conf" ]; then
    cp "$DEST/defaults/trofeo.conf" "$DEST/trofeo.conf"
    ok "created trofeo.conf with the default settings"
else
    ok "kept your trofeo.conf"
fi

say "USB access to the display (udev rule, needs sudo)"
RULE=/etc/udev/rules.d/70-aperture-lcd.rules
# 4.3.1 installed it as 99-..., too late for "uaccess": replace it
[ -e /etc/udev/rules.d/99-aperture-lcd.rules ] && sudo rm -f /etc/udev/rules.d/99-aperture-lcd.rules
if cmp -s "$DEST/linux/70-aperture-lcd.rules" "$RULE"; then
    ok "already installed"
else
    sudo install -m 644 "$DEST/linux/70-aperture-lcd.rules" "$RULE"
    sudo udevadm control --reload-rules
    sudo udevadm trigger --subsystem-match=usb --attr-match=idVendor=0416 || true
    ok "installed $RULE (unplug and replug the display if it is not found)"
fi
if lsusb 2>/dev/null | grep -qiE '0416:540[89]'; then
    ok "Trofeo Vision display found on USB"
else
    warn "the Trofeo Vision 9.16\" display was not found on USB (check the cable)"
fi

say "Sensors"
if ls /sys/class/hwmon/*/name >/dev/null 2>&1 && grep -qsx -e k10temp -e coretemp -e zenpower /sys/class/hwmon/*/name; then
    ok "CPU temperature"
else
    warn "no CPU temperature driver loaded (k10temp for AMD, coretemp for Intel)"
fi
fan_found() {
    for d in /sys/class/hwmon/hwmon*; do
        case "$(cat "$d/name" 2>/dev/null)" in amdgpu|nouveau|nvidia|i915|xe) continue;; esac
        ls "$d"/fan*_input >/dev/null 2>&1 && return 0
    done
    return 1
}
if fan_found; then
    ok "motherboard fans"
else
    vendor="$(cat /sys/class/dmi/id/board_vendor 2>/dev/null || true)"
    mod=""
    case "$vendor" in
        *Micro-Star*|*MSI*) mod="nct6683"; opts="force=1" ;;
        *ASUS*|*ASRock*|*Gigabyte*|*GIGABYTE*) mod="nct6775"; opts="" ;;
    esac
    if [ -n "$mod" ] && ask "Motherboard fans are not readable. Load the $mod sensor driver now and at every boot?"; then
        sudo modprobe "$mod" ${opts:+$opts} || true
        echo "$mod" | sudo tee /etc/modules-load.d/aperture-sensors.conf >/dev/null
        [ -n "$opts" ] && echo "options $mod $opts" | sudo tee /etc/modprobe.d/aperture-sensors.conf >/dev/null
        fan_found && ok "motherboard fans ($mod)" || warn "still no fans: run 'sudo sensors-detect' (lm_sensors) to find your board's driver"
    else
        warn "no motherboard fans: run 'sudo sensors-detect' (lm_sensors) to find your board's driver"
    fi
fi
RAPL="$(ls -d /sys/class/powercap/intel-rapl:0 2>/dev/null || true)"
if [ -n "$RAPL" ] && [ ! -r "$RAPL/energy_uj" ]; then
    echo "    CPU power comes from the RAPL energy counter, which only root can read by default"
    echo "    (the kernel restricts it because fine-grained energy readings can leak information"
    echo "    to other local programs). Making it readable is fine on a personal computer."
    if ask "Allow reading the CPU energy counter (CPU power on the display)?"; then
        printf 'z /sys/class/powercap/intel-rapl:0/energy_uj 0444 - - -\n' | sudo tee /etc/tmpfiles.d/aperture-rapl.conf >/dev/null
        sudo chmod 0444 "$RAPL/energy_uj" || true
        ok "CPU power"
    else
        warn "CPU power will show --"
    fi
fi
command -v playerctl >/dev/null || warn "now playing needs playerctl: sudo pacman -S playerctl (Arch, CachyOS) / sudo apt install playerctl"

say "Start with your session (systemd user service)"
mkdir -p "$UNIT_DIR"
cat > "$UNIT_DIR/aperture-display.service" <<UNIT
[Unit]
Description=Aperture system display (Thermalright Trofeo Vision)
After=graphical-session.target

[Service]
WorkingDirectory=$DEST
ExecStart="$DEST/aperture-display" --keep-alive
Restart=on-failure
RestartSec=3

[Install]
WantedBy=default.target
UNIT
systemctl --user daemon-reload
systemctl --user enable aperture-display.service >/dev/null 2>&1
systemctl --user restart aperture-display.service
sleep 2
if systemctl --user is-active --quiet aperture-display.service; then
    ok "aperture-display is running"
else
    warn "the service did not start: journalctl --user -u aperture-display -n 30"
fi

say "App menu entry"
mkdir -p "$APPS_DIR"
cat > "$APPS_DIR/aperture.desktop" <<DESK
[Desktop Entry]
Type=Application
Name=Aperture
Comment=Settings for the Trofeo Vision display
Exec="$DEST/aperture"
Path=$DEST
Icon=$DEST/assets/brand/aperture.png
Terminal=false
Categories=Settings;HardwareSettings;System;
DESK
update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
ok "Aperture is in your app menu"

echo
say "Done. Open Aperture from the app menu (or run $DEST/aperture) to choose a layout."
