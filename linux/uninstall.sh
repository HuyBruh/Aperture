#!/usr/bin/env bash
# Removes Aperture for the current user: the service, the menu entry, the udev rule and the
# optional sensor settings. ./uninstall.sh --keep-config keeps the folder with trofeo.conf.
set -uo pipefail
DEST="${APERTURE_HOME:-$HOME/.local/share/aperture}"
UNIT_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user"
APPS_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
systemctl --user disable --now aperture-display.service >/dev/null 2>&1
rm -f "$UNIT_DIR/aperture-display.service" "$APPS_DIR/aperture.desktop"
systemctl --user daemon-reload
for f in /etc/udev/rules.d/70-aperture-lcd.rules /etc/udev/rules.d/99-aperture-lcd.rules /etc/tmpfiles.d/aperture-rapl.conf \
         /etc/modules-load.d/aperture-sensors.conf /etc/modprobe.d/aperture-sensors.conf; do
    [ -e "$f" ] && sudo rm -f "$f"
done
sudo udevadm control --reload-rules 2>/dev/null
if [ "${1:-}" = "--keep-config" ]; then
    echo "Kept $DEST (your trofeo.conf is there)."
else
    rm -rf "$DEST"
fi
echo "Aperture removed."
