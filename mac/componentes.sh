#!/bin/bash
# Descarga y prepara los programas que van dentro de Alforja.app (Mac con chip Apple).
# Uso: bash mac/componentes.sh CARPETA_DE_CONSTRUCCION
# Cada archivo se compara con la huella de componentes.tsv antes de abrirlo.
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
C="${1:?Falta la carpeta de construcción}"
mkdir -p "$C"; C="$(cd "$C" && pwd)"
source "$RAIZ/app/construir-comun.sh"

bajar_lista "$RAIZ/mac/componentes.tsv"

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

HUELLA_VALKEY="$(huella_de "$D/valkey.tgz")"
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

portada
mapas

echo "Componentes listos en $O"
