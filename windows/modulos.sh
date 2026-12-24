#!/bin/bash
# Instala los paquetes del panel en Windows y compila el lector de libros, que no se publica
# para este sistema. Reemplaza a `npm ci`.
# Uso, desde Git Bash: bash windows/modulos.sh CARPETA_DE_CONSTRUCCION
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
C="${1:?Falta la carpeta de construcción}"
mkdir -p "$C"; C="$(cd "$C" && pwd)"
source "$RAIZ/app/construir-comun.sh"
grep '^libzim' "$RAIZ/windows/componentes.tsv" > "$C/libzim.tsv"
bajar_lista "$C/libzim.tsv"

cd "$RAIZ/admin"
npm ci --ignore-scripts --no-audit --no-fund
npm rebuild better-sqlite3 --foreground-scripts

cd node_modules/@openzim/libzim
rm -rf download && mkdir download
"$(cygpath "$SYSTEMROOT")/System32/tar.exe" -xf "$D/libzim.zip" -C download
cp "$RAIZ/windows/libzim.gyp" binding.gyp
"$RAIZ/admin/node_modules/.bin/node-gyp" rebuild
cp download/bin/*.dll build/Release/
mkdir -p dist && cp src/index.js src/index.d.ts dist/
rm -rf download
cd "$RAIZ/admin"
node -e "
import('@openzim/libzim').then(({ Archive }) => {
  const libro = new Archive('../install/wikipedia_en_100_mini_2026-01.zim')
  if (!(libro.articleCount > 0)) throw new Error('el lector no encontró artículos')
  console.log('Lector de libros listo:', libro.articleCount, 'artículos')
})"
