#!/bin/bash
# Compila Valkey, que no se publica para Windows, con MSYS2, que le da lo que espera de Linux.
# Uso, desde Git Bash: bash windows/valkey.sh CARPETA_DE_CONSTRUCCION
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
C="${1:?Falta la carpeta de construcción}"
mkdir -p "$C"; C="$(cd "$C" && pwd)"
source "$RAIZ/app/construir-comun.sh"
MSYS2="${MSYS2:-/c/msys64}"
grep '^valkey' "$RAIZ/windows/componentes.tsv" > "$C/valkey.tsv"
bajar_lista "$C/valkey.tsv"

# FD_SETSIZE: el valor de MSYS2 no alcanza para las conexiones que Valkey reserva al abrir.
huella="$(huella_de "$D/valkey.tgz")"
[ "$(cat "$O/valkey/HUELLA" 2>/dev/null)" != "$huella" ] || exit 0
rm -rf "$O/valkey"; mkdir -p "$O/valkey"
MSYSTEM=MSYS CHERE_INVOKING=1 "$MSYS2/usr/bin/bash" -lc '
  set -euo pipefail
  pacman -S --noconfirm --needed gcc make
  T="$(mktemp -d)"; trap "rm -rf \"$T\"" EXIT
  tar -xf "$(cygpath -u "$1")" -C "$T" --strip-components 1
  make -C "$T/src" -j"$(nproc)" BUILD_TLS=no MALLOC=libc CFLAGS="-D_GNU_SOURCE -DFD_SETSIZE=4096" valkey-server
  S="$(cygpath -u "$2")"
  strip "$T/src/valkey-server.exe"
  cp "$T/src/valkey-server.exe" "$T/COPYING" "$S/"
  ldd "$T/src/valkey-server.exe" | grep -o " /usr/bin/[^ ]*" | sort -u | xargs -I{} cp {} "$S/"
  pacman -Q msys2-runtime gcc-libs > "$S/COPYING-MSYS2"
  cat /usr/share/licenses/msys2-runtime/* /usr/share/licenses/gcc-libs/* >> "$S/COPYING-MSYS2" 2>/dev/null || true
' _ "$(cygpath -m "$D/valkey.tgz")" "$(cygpath -m "$O/valkey")"
echo "$huella" > "$O/valkey/HUELLA"
