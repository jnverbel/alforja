#!/bin/bash
# Construye Alforja.app para Mac con chip Apple.
# Uso: bash mac/construir.sh CARPETA_DE_CONSTRUCCION [CARPETA_DE_DESTINO]
# Requiere Rust, Node 22 y haber corrido `npm ci` en admin/.
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
C="${1:?Falta la carpeta de construcción}"
mkdir -p "$C"; C="$(cd "$C" && pwd)"
DESTINO="${2:-$C}"
if lsof "$DESTINO/Alforja Datos/.candado" > /dev/null 2>&1; then
  echo "Error: Alforja está abierta desde $DESTINO. Ciérrala primero." >&2; exit 1
fi
export CARGO_TARGET_DIR="$C/target"

source "$RAIZ/app/construir-comun.sh"

app() {
  cd "$RAIZ/app"
  RUSTFLAGS="--remap-path-prefix=$HOME=/construccion" npx -y @tauri-apps/cli@2.13.1 build --bundles app --no-sign
}

# Las tres partes no dependen entre sí.
panel > "$C/panel.log" 2>&1 & P1=$!
app > "$C/app.log" 2>&1 & P2=$!
bash "$RAIZ/mac/componentes.sh" "$C" > "$C/componentes.log" 2>&1 & P3=$!
falla=0
wait $P1 || { tail -20 "$C/panel.log" >&2; falla=1; }
wait $P2 || { tail -20 "$C/app.log" >&2; falla=1; }
wait $P3 || { tail -20 "$C/componentes.log" >&2; falla=1; }
[ "$falla" = 0 ] || exit 1

APP="$DESTINO/Alforja.app"
NUEVA="$DESTINO/.nomad-armando/Alforja.app"
rm -rf "$(dirname "$NUEVA")" && mkdir -p "$(dirname "$NUEVA")"
cp -R "$C/target/release/bundle/macos/Alforja.app" "$NUEVA"
R="$NUEVA/Contents/Resources"
# `-c` clona en APFS: no ocupa espacio dos veces.
cp -Rc "$C/componentes" "$R/componentes"
cp -Rc "$C/panel" "$R/panel"
cp -Rc "$C/semilla" "$R/semilla"
mkdir -p "$R/semilla/zim"
licencias "$R" "$RAIZ/mac/LICENCIAS.md" kiwix mysql node ollama pmtiles qdrant valkey
cp "$RAIZ/install/wikipedia_en_100_mini_2026-01.zim" "$R/semilla/zim/"

bash "$RAIZ/mac/firmar.sh" "$NUEVA" "${FIRMA:--}"
rm -rf "$APP"
mv "$NUEVA" "$APP"
rmdir "$(dirname "$NUEVA")"
echo "Lista: $APP ($(du -sh "$APP" | cut -f1))"
