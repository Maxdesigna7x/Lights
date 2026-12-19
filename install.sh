#!/bin/bash
set -eu
cd "$(dirname "$0")"
base="$HOME/.local/share"
dir="$base/focotron"
cargo build --release --locked
install -Dm755 "${CARGO_TARGET_DIR:-target}/release/focotron" "$dir/focotron"
# Ajustar el área visible al icono completo sin alterar el PNG original.
theme="$base/icons/hicolor"
mkdir -p "$theme/scalable/apps"
icon=$(mktemp "$theme/scalable/apps/.focotron-XXXXXX")
trap 'rm -f "$icon"' EXIT
cat > "$icon" <<SVG
<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="512" height="512" viewBox="0 0 824 824">
  <image x="-100" y="-100" width="1024" height="1024" xlink:href="data:image/png;base64,$(base64 -w0 focotron.png)"/>
</svg>
SVG
chmod 644 "$icon"
mv -f "$icon" "$theme/scalable/apps/focotron.svg"
if cmp -s focotron.png "$theme/512x512/apps/focotron.png"; then
    rm -f "$theme/512x512/apps/focotron.png"
fi
touch "$theme"
if command -v gtk-update-icon-cache >/dev/null; then gtk-update-icon-cache -qtf "$theme"; fi
mkdir -p "$base/applications"
launcher="$base/applications/io.github.Maxdesigna7x.Focotron.desktop"
tmp=$(mktemp "$base/applications/.lights-XXXXXX")
trap 'rm -f "$tmp"' EXIT
cat > "$tmp" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Lights
Comment=Controla las luces RGB de tu PC
Exec="$dir/focotron"
Icon=focotron
StartupWMClass=io.github.Maxdesigna7x.Focotron
Terminal=false
Categories=Utility;GTK;
Keywords=RGB;LED;Luces;Focotrón;Focotron;OpenRGB;
Actions=On;Off;Night;

[Desktop Action On]
Name=Encender
Exec="$dir/focotron" on

[Desktop Action Off]
Name=Apagar
Exec="$dir/focotron" off

[Desktop Action Night]
Name=Modo noche
Exec="$dir/focotron" 240903
DESKTOP
chmod 644 "$tmp"
mv -f "$tmp" "$launcher"
legacy="$base/applications/focotron.desktop"
if grep -Fqx "Exec=\"$dir/focotron\"" "$legacy" 2>/dev/null; then
    rm -f "$legacy"
fi
if command -v update-desktop-database >/dev/null; then update-desktop-database "$base/applications"; fi
echo "Lights instalada en $dir"
autostart="${XDG_CONFIG_HOME:-$HOME/.config}/autostart"
mkdir -p "$autostart"
cat > "$autostart/lights.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Lights
Comment=Restaurar las luces de la RAM al iniciar sesión
Exec="$dir/focotron" restore
Icon=focotron
Terminal=false
StartupNotify=false
DESKTOP
