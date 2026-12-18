#!/bin/bash
set -eu
cd "$(dirname "$0")"
base="$HOME/.local/share"
dir="$base/focotron"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
g++ -fPIC -O2 -Wall -std=c++17 main.cpp -o "$tmp/focotron" $(pkg-config --cflags --libs Qt6Widgets Qt6Network)
install -Dm755 "$tmp/focotron" "$dir/focotron"
install -Dm644 focotron.png "$dir/focotron-draw.png"
mkdir -p "$base/applications"
cat > "$base/applications/focotron.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Focotrón
Comment=Controla las luces RGB de tu PC
Exec="$dir/focotron"
Icon=$dir/focotron-draw.png
Terminal=false
Categories=Utility;Qt;
Keywords=RGB;LED;Luces;OpenRGB;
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
if command -v update-desktop-database >/dev/null; then update-desktop-database "$base/applications"; fi
echo "Focotrón instalado en $dir"
