#!/bin/bash
# Descarga y prepara los programas que van dentro de Alforja para Windows.
# Uso, desde Git Bash: bash windows/componentes.sh CARPETA_DE_CONSTRUCCION
# Requiere MSYS2 en C:\msys64 (MSYS2 en otra carpeta) y Visual Studio con C++.
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
C="${1:?Falta la carpeta de construcción}"
mkdir -p "$C"; C="$(cd "$C" && pwd)"
source "$RAIZ/app/construir-comun.sh"
# El tar de Git no abre archivos .zip; el de Windows sí.
TAR="$(cygpath "$SYSTEMROOT")/System32/tar.exe"

bajar_lista "$RAIZ/windows/componentes.tsv"

bash "$RAIZ/windows/valkey.sh" "$C" > "$C/valkey.log" 2>&1 & VALKEY=$!

abrir node node.zip --strip-components 1 '*/node.exe' '*/LICENSE'
abrir mysql mysql.zip --strip-components 1 --exclude '*debug*' --exclude '*/lib/*' --exclude '*/sasl2/*' \
  '*/bin/mysqld.exe' '*/bin/mysqladmin.exe' '*/bin/mysqldump.exe' '*/bin/mysql.exe' '*/bin/*.dll' '*/share/*' '*/LICENSE'
abrir kiwix kiwix.zip
abrir qdrant qdrant.zip
abrir ollama ollama.zip
abrir pmtiles pmtiles.zip
for p in kiwix qdrant pmtiles ollama; do cp "$D/licencia-$p.txt" "$O/$p/LICENSE"; done

# Biblioteca de Visual C++: no viene en todos los PC y aquí no se notaría que falta.
VS="$(cygpath "$(cygpath -u 'C:\Program Files (x86)\Microsoft Visual Studio\Installer')/vswhere.exe")"
VS="$(cygpath "$("$VS" -latest -products '*' -property installationPath)")"
CRT="$(ls -d "$VS"/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT | sort -V | tail -1)"
for destino in kiwix qdrant mysql/bin; do
  cp "$CRT"/{vcruntime140,vcruntime140_1,msvcp140}.dll "$O/$destino/"
done
mkdir -p "$C/crt" && cp "$CRT"/{vcruntime140,vcruntime140_1,msvcp140}.dll "$C/crt/"

portada
mapas
wait $VALKEY || { tail -40 "$C/valkey.log" >&2; exit 1; }
echo "Componentes listos en $O"
