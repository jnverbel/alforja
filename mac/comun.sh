# Lo que comparten mac/ y windows/ al construir. Se carga con `source`; quien lo usa define
# RAIZ (el repositorio) y C (la carpeta de construcción).
D="$C/descargas"; O="$C/componentes"
mkdir -p "$D" "$O"

huella_de() {
  # macOS trae uno y Git para Windows el otro.
  { command -v sha256sum > /dev/null && sha256sum "$1" || shasum -a 256 "$1"; } | cut -d' ' -f1
}

bajar() {
  local archivo="$1" huella="$2" url="$3"
  # Una descarga de otra versión se descarta.
  if [ -f "$D/$archivo" ] && [ "$(huella_de "$D/$archivo")" != "$huella" ]; then
    rm "$D/$archivo"
  fi
  if [ ! -f "$D/$archivo" ]; then
    curl -fsSL -C - --retry 5 --retry-all-errors --connect-timeout 20 --speed-limit 1000 --speed-time 30 -o "$D/$archivo.parcial" "$url"
    mv "$D/$archivo.parcial" "$D/$archivo"
  fi
  [ "$(huella_de "$D/$archivo")" = "$huella" ] || {
    echo "Error: $archivo no coincide con su huella" >&2; return 1; }
}

# Baja en paralelo los archivos de una lista.
bajar_lista() {
  local pids=() p
  while IFS=$'\t' read -r _ archivo huella url; do
    bajar "$archivo" "$huella" "$url" & pids+=($!)
  done < <(grep -v '^#' "$1")
  for p in "${pids[@]}"; do wait "$p"; done
}

abrir() { # nombre archivo argumentos-de-tar...
  local destino="$O/$1" archivo="$D/$2"; shift 2
  rm -rf "$destino"; mkdir -p "$destino"
  "${TAR:-tar}" -xf "$archivo" -C "$destino" "$@"
}

# Portada de la biblioteca: la de Kiwix más el encabezado y el estilo de biblioteca.html.
portada() {
  local PUERTO=48999 KIWIX
  echo '<library version="20110515"/>' > "$C/vacia.xml"
  # Ruta relativa: en Windows, Kiwix no entiende las que llevan `/` después de la unidad.
  (cd "$C" && exec "$O/kiwix/kiwix-serve" --library vacia.xml --address=127.0.0.1 --port=$PUERTO > portada.log 2>&1) & KIWIX=$!
  curl -fsS --retry 20 --retry-delay 1 --retry-connrefused "http://127.0.0.1:$PUERTO/" \
    | awk -v pieza="$RAIZ/mac/biblioteca.html" '/<\/head>/ { while ((getline l < pieza) > 0) print l } { print }' \
    > "$O/kiwix/portada.html" || true
  kill $KIWIX || true; rm "$C/vacia.xml"
  grep -q 'class="cabecera"' "$O/kiwix/portada.html" || { cat "$C/portada.log" >&2; echo "Error: no se generó la portada de la biblioteca" >&2; exit 1; }
}

# Mapa del mundo de baja resolución, el mismo que descarga el panel.
mapas() {
  local DIA M="$C/semilla/maps"
  if [ ! -s "$M/pmtiles/world.pmtiles" ]; then
    mkdir -p "$M/pmtiles"
    tar -xf "$D/mapas.tar.gz" -C "$M" --strip-components 1
    DIA="$(curl -fsSL https://build-metadata.protomaps.dev/builds.json | grep -oE '[0-9]{8}\.pmtiles' | sort | tail -1)"
    "$O/pmtiles/pmtiles" extract "https://build.protomaps.com/$DIA" "$M/pmtiles/world.pmtiles.parcial" --maxzoom=5
    mv "$M/pmtiles/world.pmtiles.parcial" "$M/pmtiles/world.pmtiles"
  fi
}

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
  # Restos de compilar los módulos nativos: solo sirven los .node, y guardan rutas de este equipo.
  find "$P/node_modules" -path '*/build/*' \( -name '*.d' -o -name '*.o' -o -name '*.mk' -o -name Makefile -o -name config.gypi -o -name '*.obj' -o -name '*.lib' -o -name '*.exp' -o -name '*.pdb' -o -name '*.iobj' -o -name '*.ipdb' -o -name '*.tlog' -o -name '*.recipe' -o -name '*.vcxproj*' -o -name '*.sln' \) -type f -delete
  if grep -rlIF "$HOME" "$P/public" "$P/node_modules"; then echo "Error: quedaron rutas de este equipo" >&2; exit 1; fi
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

# Reúne el texto de cada licencia: licencias RECURSOS LISTA_DE_LICENCIAS PROGRAMA...
licencias() {
  local R="$1" lista="$2" p; shift 2
  mkdir -p "$R/licencias"
  cp "$RAIZ/LICENSE" "$R/licencias/Alforja y Project NOMAD.txt"
  cp "$RAIZ/CAMBIOS.md" "$lista" "$R/licencias/"
  for p in "$@"; do
    cat "$R/componentes/$p"/*LICENSE "$R/componentes/$p"/COPYING* > "$R/licencias/$p.txt" 2>/dev/null || true
    [ -s "$R/licencias/$p.txt" ] || { echo "Error: falta la licencia de $p" >&2; return 1; }
  done
}
