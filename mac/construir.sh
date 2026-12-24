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

# Paquetes que solo usa el navegador: ya van compilados en public/assets.
# De @scalar queda api-reference, que el servidor entrega en /reference.
SOLO_NAVEGADOR=(@tabler @phosphor-icons @vis.gl @codemirror @uppy maplibre-gl react-aria typescript)

panel() {
  local P="$C/panel"
  cd "$RAIZ/admin"
  # El generador reescribe estos archivos con otro formato; al final se dejan como estaban.
  rm -rf "$C/datos-originales" && cp -R app/data "$C/datos-originales"
  local bien=1
  { npm run --silent gen:curated-data && NODE_ENV=production node ace build; } || bien=0
  cp "$C"/datos-originales/*.ts app/data/
  [ "$bien" = 1 ]
  rm -rf "$P"
  cp -Rc build "$P" 2>/dev/null || cp -R build "$P"
  rm -rf build "$P/tests" "$P/inertia"
  find "$P" -name '*.js.map' -delete
  # Se parte de lo ya instalado: libzim no compila en rutas con espacios.
  cp -R node_modules "$P/node_modules"
  (cd "$P" && npm prune --omit=dev --ignore-scripts --no-audit --no-fund --loglevel=error)
  (cd "$P/node_modules" && rm -rf "${SOLO_NAVEGADOR[@]}" &&
    find @scalar -mindepth 1 -maxdepth 1 ! -name api-reference -exec rm -rf {} + && find . -name '*.map' -type f -delete)
  # Restos de compilar los módulos nativos: solo sirven los .node, y guardan rutas de este Mac.
  find "$P/node_modules" -path '*/build/*' \( -name '*.d' -o -name '*.o' -o -name '*.mk' -o -name Makefile -o -name config.gypi \) -type f -delete
  if grep -rlIF "$HOME" "$P/public" "$P/node_modules"; then echo "Error: quedaron rutas de este Mac" >&2; exit 1; fi
  # La firma de la app no admite enlaces rotos.
  find "$P/node_modules" -type l ! -exec test -e {} \; -delete
  cp -R docs "$P/docs"
  cp -R "$RAIZ/collections" "$P/collections"
  cp "$RAIZ/README.md" "$P/README.md"
  mkdir -p "$P/assets/calibre"
  cp "$RAIZ/install/calibre-empty-library/metadata.db" "$P/assets/calibre/"
  # Identifica esta construcción: al cambiar, la app actualiza la base de datos.
  echo "$(git -C "$RAIZ" rev-parse HEAD) $(date -u +%FT%TZ)" > "$P/CONSTRUCCION"
}

app() {
  cd "$RAIZ/mac/app"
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
mkdir "$R/licencias"
cp "$RAIZ/LICENSE" "$R/licencias/Alforja y Project NOMAD.txt"
cp "$RAIZ/CAMBIOS.md" "$RAIZ/mac/LICENCIAS.md" "$R/licencias/"
for p in kiwix mysql node ollama pmtiles qdrant valkey; do
  cat "$R/componentes/$p"/*LICENSE "$R/componentes/$p"/COPYING > "$R/licencias/$p.txt" 2>/dev/null || true
  [ -s "$R/licencias/$p.txt" ] || { echo "Error: falta la licencia de $p" >&2; exit 1; }
done
cp "$RAIZ/install/wikipedia_en_100_mini_2026-01.zim" "$R/semilla/zim/"

bash "$RAIZ/mac/firmar.sh" "$NUEVA" "${FIRMA:--}"
rm -rf "$APP"
mv "$NUEVA" "$APP"
rmdir "$(dirname "$NUEVA")"
echo "Lista: $APP ($(du -sh "$APP" | cut -f1))"
