#!/bin/bash
# Construye la carpeta Alforja para Windows de 64 bits.
# Uso, desde Git Bash: bash windows/construir.sh CARPETA_DE_CONSTRUCCION
# Requiere Rust, Node 22, Visual Studio con C++, MSYS2 y haber corrido windows/modulos.sh.
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
C="${1:?Falta la carpeta de construcción}"
mkdir -p "$C"; C="$(cd "$C" && pwd)"
CARGO_TARGET_DIR="$(cygpath -m "$C/target")"; export CARGO_TARGET_DIR
source "$RAIZ/app/construir-comun.sh"

app() {
  cd "$RAIZ/app"
  # crt-static: el ejecutable no depende de que el PC tenga la biblioteca de Visual C++.
  RUSTFLAGS="-C target-feature=+crt-static --remap-path-prefix=$(cygpath -w "$HOME")=/construccion" \
    npx -y @tauri-apps/cli@2.13.1 build --no-bundle
}

# Las tres partes no dependen entre sí.
panel > "$C/panel.log" 2>&1 & P1=$!
app > "$C/app.log" 2>&1 & P2=$!
bash "$RAIZ/windows/componentes.sh" "$C" > "$C/componentes.log" 2>&1 & P3=$!
falla=0
wait $P1 || { tail -40 "$C/panel.log" >&2; falla=1; }
wait $P2 || { tail -40 "$C/app.log" >&2; falla=1; }
wait $P3 || { tail -60 "$C/componentes.log" >&2; falla=1; }
[ "$falla" = 0 ] || exit 1

APP="$C/Alforja"; R="$APP/Programa"
# `Alforja Datos` vive en esta misma carpeta y no se toca. Con la app abierta, Windows no
# deja borrar el ejecutable y la construcción se detiene aquí.
rm -f "$APP/Alforja.exe"; rm -rf "$R"; mkdir -p "$R"
cp "$C/target/release/alforja.exe" "$APP/Alforja.exe"
mv "$C/componentes" "$R/componentes"
mv "$C/panel" "$R/panel"
cp -R "$C/semilla" "$R/semilla"
mkdir -p "$R/semilla/zim"
cp "$RAIZ/install/wikipedia_en_100_mini_2026-01.zim" "$R/semilla/zim/"
cp "$C/crt/"*.dll "$R/panel/node_modules/@openzim/libzim/build/Release/"
licencias "$R" "$RAIZ/windows/LICENCIAS.md" kiwix mysql node ollama pmtiles qdrant valkey

# Todo programa que pida la biblioteca de Visual C++ debe tenerla al lado. Los que traen
# Ollama y sus tarjetas gráficas ya vienen completos.
falta=0
while IFS= read -r -d '' f; do
  for dll in $(grep -aoiE '(vcruntime140|vcruntime140_1|msvcp140|msvcp140_[a-z0-9_]+|vcomp140|concrt140)\.dll' "$f" | tr A-Z a-z | sort -u); do
    [ -e "$(dirname "$f")/$dll" ] || { echo "Falta $dll junto a ${f#"$APP/"}" >&2; falta=1; }
  done
done < <(find "$R" -path '*/componentes/ollama/*' -prune -o \( -name '*.exe' -o -name '*.dll' -o -name '*.node' \) -type f -print0)
[ "$falta" = 0 ] || exit 1

# Windows no abre rutas de más de 260 letras; quedan 90 para la carpeta del usuario.
largas="$(cd "$C" && find Alforja/Programa | awk 'length > 170')"
[ -z "$largas" ] || { echo "Error: rutas demasiado largas" >&2; echo "$largas" | head >&2; exit 1; }
echo "Lista: $APP ($(du -sh "$R" | cut -f1))"
