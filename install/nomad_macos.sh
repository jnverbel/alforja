#!/bin/bash
# Instala y maneja Project NOMAD en macOS. Guía: install/macos.md
# Compatible con el bash 3.2 que trae macOS.
set -euo pipefail

INSTALL_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(dirname "$INSTALL_DIR")"
NOMAD_HOME="${NOMAD_HOME:-$HOME/ProjectNOMAD}"
ENV_FILE="$NOMAD_HOME/nomad.env"

fail() { echo "Error: $*" >&2; exit 1; }

compose() {
  docker compose --env-file "$ENV_FILE" -f "$INSTALL_DIR/compose.macos.yaml" "$@"
}

require_docker() {
  command -v docker >/dev/null 2>&1 || fail "falta Docker. Los pasos están en install/macos.md."
  docker info >/dev/null 2>&1 || fail "Docker está instalado pero no está corriendo. Ábrelo y vuelve a intentarlo."
  docker compose version >/dev/null 2>&1 || fail "falta el complemento «docker compose». Los pasos están en install/macos.md."
}

require_installed() {
  [ -f "$ENV_FILE" ] || fail "NOMAD no está instalado en $NOMAD_HOME. Corre primero: bash install/nomad_macos.sh instalar"
}

random_hex() { openssl rand -hex "$1"; }

# Las claves se crean una sola vez: con otras, la base de datos existente no abriría.
create_env() {
  [ -f "$ENV_FILE" ] && return 0
  if docker volume inspect project-nomad_mysql-data >/dev/null 2>&1; then
    fail "ya hay una base de datos de NOMAD, pero falta $ENV_FILE con sus claves. Recupéralo de un respaldo."
  fi
  (
    umask 077
    {
      echo "NOMAD_HOME=$NOMAD_HOME"
      echo "NOMAD_PORT=${NOMAD_PORT:-8080}"
      echo "APP_KEY=$(random_hex 32)"
      echo "DB_PASSWORD=$(random_hex 24)"
      echo "MYSQL_ROOT_PASSWORD=$(random_hex 24)"
    } > "$ENV_FILE.tmp"
    mv "$ENV_FILE.tmp" "$ENV_FILE"
  )
}

app_version() {
  sed -n 's/^ *"version": *"\([^"]*\)".*/\1/p' "$REPO_DIR/package.json" | head -1
}

panel_url() {
  echo "http://localhost:$(sed -n 's/^NOMAD_PORT=//p' "$ENV_FILE")"
}

cmd_instalar() {
  [ "$(uname -s)" = "Darwin" ] || fail "este script es solo para macOS. En Linux usa install/install_nomad.sh."
  require_docker
  mkdir -p "$NOMAD_HOME/storage"
  create_env
  export NOMAD_VERSION
  NOMAD_VERSION="$(app_version)"
  echo "Construyendo NOMAD $NOMAD_VERSION para este Mac. La primera vez tarda varios minutos."
  compose build admin
  compose up -d --wait --wait-timeout 300 || {
    compose logs --tail 40 admin
    fail "NOMAD no arrancó. Arriba está el registro del panel."
  }
  echo "Listo. Abre $(panel_url)"
}

# Contenedores de las aplicaciones que instala el panel; no son parte de compose.
app_containers() {
  docker ps "$@" --filter 'name=^nomad_' --format '{{.Names}}' \
    | grep -vxE 'nomad_(admin|dozzle|mysql|redis)' || true
}

cmd_iniciar() {
  require_docker; require_installed
  compose up -d --no-build --wait --wait-timeout 300
  if [ -f "$NOMAD_HOME/.apps-detenidas" ]; then
    while IFS= read -r name; do
      [ -n "$name" ] && { docker start "$name" >/dev/null || echo "No se pudo iniciar $name" >&2; }
    done < "$NOMAD_HOME/.apps-detenidas"
    rm "$NOMAD_HOME/.apps-detenidas"
  fi
  echo "NOMAD está en $(panel_url)"
}

cmd_detener() {
  require_docker; require_installed
  local apps
  apps="$(app_containers)"
  if [ -n "$apps" ]; then
    # Se recuerda cuáles estaban activas para no encender después las que ya estaban apagadas.
    echo "$apps" > "$NOMAD_HOME/.apps-detenidas"
    echo "$apps" | xargs docker stop >/dev/null
  fi
  compose stop
  echo "NOMAD quedó detenido. El contenido sigue en $NOMAD_HOME"
}

cmd_estado() {
  require_docker; require_installed
  docker ps -a --filter 'name=^nomad_' --format 'table {{.Names}}\t{{.Status}}\t{{.Ports}}'
}

cmd_registros() {
  require_docker; require_installed
  compose logs --tail 100 -f admin
}

case "${1:-}" in
  instalar|actualizar) cmd_instalar ;;
  iniciar) cmd_iniciar ;;
  detener) cmd_detener ;;
  estado) cmd_estado ;;
  registros) cmd_registros ;;
  *) echo "Uso: bash install/nomad_macos.sh instalar | actualizar | iniciar | detener | estado | registros" >&2; exit 2 ;;
esac
