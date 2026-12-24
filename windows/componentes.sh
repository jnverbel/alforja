#!/bin/bash
# Descarga y prepara los programas que van dentro de Alforja para Windows.
# Uso, desde Git Bash: bash windows/componentes.sh CARPETA_DE_CONSTRUCCION
# Requiere MSYS2 en C:\msys64 (MSYS2 en otra carpeta) y Visual Studio con C++.
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
C="${1:?Falta la carpeta de construcción}"
mkdir -p "$C"; C="$(cd "$C" && pwd)"
source "$RAIZ/mac/comun.sh"
MSYS2="${MSYS2:-/c/msys64}"
# El tar de Git no abre archivos .zip; el de Windows sí.
TAR="$(cygpath "$SYSTEMROOT")/System32/tar.exe"

bajar_lista "$RAIZ/windows/componentes.tsv"

# Valkey no se publica para Windows. Se compila con MSYS2, que le da lo que espera de Linux.
valkey() {
  local huella; huella="$(huella_de "$D/valkey.tgz")"
  [ "$(cat "$O/valkey/HUELLA" 2>/dev/null)" != "$huella" ] || return 0
  rm -rf "$O/valkey"; mkdir -p "$O/valkey"
  MSYSTEM=MSYS CHERE_INVOKING=1 "$MSYS2/usr/bin/bash" -lc '
    set -euo pipefail
    pacman -S --noconfirm --needed gcc make
    T="$(mktemp -d)"; trap "rm -rf \"$T\"" EXIT
    tar -xf "$(cygpath -u "$1")" -C "$T" --strip-components 1
    make -C "$T/src" -j"$(nproc)" BUILD_TLS=no MALLOC=libc CFLAGS=-D_GNU_SOURCE valkey-server
    S="$(cygpath -u "$2")"
    strip "$T/src/valkey-server.exe"
    cp "$T/src/valkey-server.exe" "$T/COPYING" "$S/"
    ldd "$T/src/valkey-server.exe" | grep -o " /usr/bin/[^ ]*" | sort -u | xargs -I{} cp {} "$S/"
    pacman -Q msys2-runtime gcc-libs > "$S/COPYING-MSYS2"
    cat /usr/share/licenses/msys2-runtime/* /usr/share/licenses/gcc-libs/* >> "$S/COPYING-MSYS2" 2>/dev/null || true
  ' _ "$(cygpath -m "$D/valkey.tgz")" "$(cygpath -m "$O/valkey")"
  echo "$huella" > "$O/valkey/HUELLA"
}

valkey > "$C/valkey.log" 2>&1 & VALKEY=$!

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
