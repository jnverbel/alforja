#!/bin/bash
# Descarga y prepara los programas que van dentro de Alforja.app (Mac con chip Apple).
# Uso: bash mac/componentes.sh CARPETA_DE_CONSTRUCCION
# Cada archivo se compara con la huella de componentes.tsv antes de abrirlo.
set -euo pipefail
AQUI="$(cd "$(dirname "$0")" && pwd)"
C="${1:?Falta la carpeta de construcción}"
D="$C/descargas"; O="$C/componentes"
mkdir -p "$D" "$O"

bajar() {
  local archivo="$1" huella="$2" url="$3"
  # Una descarga de otra versión se descarta.
  if [ -f "$D/$archivo" ] && [ "$(shasum -a 256 "$D/$archivo" | cut -d' ' -f1)" != "$huella" ]; then
    rm "$D/$archivo"
  fi
  if [ ! -f "$D/$archivo" ]; then
    curl -fsSL -C - --retry 5 --retry-all-errors --connect-timeout 20 --speed-limit 1000 --speed-time 30 -o "$D/$archivo.parcial" "$url"
    mv "$D/$archivo.parcial" "$D/$archivo"
  fi
  [ "$(shasum -a 256 "$D/$archivo" | cut -d' ' -f1)" = "$huella" ] || {
    echo "Error: $archivo no coincide con su huella" >&2; return 1; }
}

pids=()
while IFS=$'\t' read -r _ archivo huella url; do
  bajar "$archivo" "$huella" "$url" & pids+=($!)
done < <(grep -v '^#' "$AQUI/componentes.tsv")
for p in "${pids[@]}"; do wait "$p"; done

abrir() { # nombre archivo argumentos-de-tar...
  local destino="$O/$1" archivo="$D/$2"; shift 2
  rm -rf "$destino"; mkdir -p "$destino"
  tar -xf "$archivo" -C "$destino" "$@"
}

abrir node node.tgz --strip-components 2 '*/bin/node'
tar -xf "$D/node.tgz" -C "$O/node" --strip-components 1 '*/LICENSE'
abrir mysql mysql.tgz --strip-components 1 --exclude '*/lib/plugin/*' --exclude '*debug*' \
  '*/bin/mysqld' '*/bin/mysqladmin' '*/bin/mysqldump' '*/bin/mysql' '*/bin/*.dylib' '*/lib/*.dylib' '*/share/*' '*/LICENSE'
rm -f "$O"/mysql/lib/libmysqlclient*
abrir kiwix kiwix.tgz --strip-components 1
abrir qdrant qdrant.tgz
abrir ollama ollama.tgz
abrir pmtiles pmtiles.zip
# Las descargas de estos cuatro no traen su licencia, y hay que entregarla con la app.
for p in kiwix qdrant pmtiles ollama; do cp "$D/licencia-$p.txt" "$O/$p/LICENSE"; done

HUELLA_VALKEY="$(shasum -a 256 "$D/valkey.tgz" | cut -d' ' -f1)"
if [ "$(cat "$O/valkey/HUELLA" 2>/dev/null)" != "$HUELLA_VALKEY" ]; then
  # Su Makefile no admite rutas con espacios, así que se compila en una carpeta temporal.
  T="$(mktemp -d /tmp/nomad-valkey.XXXXXX)"
  trap 'rm -rf "$T"' EXIT
  tar -xf "$D/valkey.tgz" -C "$T" --strip-components 1
  make -C "$T/src" -j"$(sysctl -n hw.ncpu)" BUILD_TLS=no MALLOC=libc valkey-server > "$C/valkey.log" 2>&1 || {
    tail -20 "$C/valkey.log" >&2; exit 1; }
  mkdir -p "$O/valkey"
  cp "$T/src/valkey-server" "$T/COPYING" "$O/valkey/"
  echo "$HUELLA_VALKEY" > "$O/valkey/HUELLA"
fi

# Portada de la biblioteca: la de Kiwix más el encabezado y el estilo de biblioteca.html.
PUERTO=48999
echo '<library version="20110515"/>' > "$C/vacia.xml"
"$O/kiwix/kiwix-serve" --library "$C/vacia.xml" --address=127.0.0.1 --port=$PUERTO > /dev/null 2>&1 & KIWIX=$!
curl -fsS --retry 20 --retry-delay 1 --retry-connrefused "http://127.0.0.1:$PUERTO/" \
  | awk -v pieza="$AQUI/biblioteca.html" '/<\/head>/ { while ((getline l < pieza) > 0) print l } { print }' \
  > "$O/kiwix/portada.html" || true
kill $KIWIX; rm "$C/vacia.xml"
grep -q 'class="cabecera"' "$O/kiwix/portada.html" || { echo "Error: no se generó la portada de la biblioteca" >&2; exit 1; }

# Mapa del mundo de baja resolución, el mismo que descarga el panel.
M="$C/semilla/maps"
if [ ! -s "$M/pmtiles/world.pmtiles" ]; then
  mkdir -p "$M/pmtiles"
  tar -xf "$D/mapas.tar.gz" -C "$M" --strip-components 1
  DIA="$(curl -fsSL https://build-metadata.protomaps.dev/builds.json | grep -oE '[0-9]{8}\.pmtiles' | sort | tail -1)"
  "$O/pmtiles/pmtiles" extract "https://build.protomaps.com/$DIA" "$M/pmtiles/world.pmtiles.parcial" --maxzoom=5
  mv "$M/pmtiles/world.pmtiles.parcial" "$M/pmtiles/world.pmtiles"
fi

echo "Componentes listos en $O"
