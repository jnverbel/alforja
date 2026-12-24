#!/usr/bin/env bash
# Firma Alforja.app. Uso: bash mac/firmar.sh <Alforja.app> [identidad]
# Sin identidad usa la firma local, que solo sirve en este Mac. Con un «Developer ID
# Application» firma también cada programa incluido, como pide la revisión de Apple.
set -euo pipefail
APP="$1"; FIRMA="${2:--}"

if [ "$FIRMA" != - ]; then
  OPCIONES=(--force --timestamp --options runtime --sign "$FIRMA")
  while IFS= read -r -d '' f; do
    file -b "$f" | grep -q Mach-O || continue
    # Lo que ya viene firmado por su fabricante se deja igual: conserva sus permisos.
    datos="$(codesign -dvv "$f" 2>&1 || true)"
    if grep -q "^Authority=Developer ID Application" <<< "$datos" &&
      grep -q "^Timestamp=" <<< "$datos" && grep -q "(runtime)" <<< "$datos"; then continue; fi
    codesign "${OPCIONES[@]}" "$f"
  done < <(find "$APP/Contents/Resources" -type f \( -perm +111 -o -name '*.node' -o -name '*.dylib' -o -name '*.so' \) -print0)
  codesign "${OPCIONES[@]}" "$APP"
else
  codesign --force --sign - "$APP"
fi
codesign --verify --strict --deep "$APP"
