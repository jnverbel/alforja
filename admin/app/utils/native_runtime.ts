// Modificado en Alforja respecto a Project NOMAD. Ver CAMBIOS.md.
import { join } from 'node:path'
import { statfs } from 'node:fs/promises'
import { PMTILES_BINARY_PATH } from '../../constants/map_regions.js'

/**
 * Modo nativo (mac/ y windows/): la app Alforja enciende el panel sin contenedores y pasa estas
 * variables. Sin ellas todo queda como en la imagen de Docker.
 *
 *   NOMAD_NATIVE   "1" cuando el panel corre dentro de la app.
 *   DOCKER_SOCKET  Socket del motor propio de la app, que responde como Docker pero
 *                  enciende programas incluidos.
 *   PMTILES_BINARY Ruta del programa de mapas incluido en la app.
 */
export const IS_NATIVE = process.env.NOMAD_NATIVE === '1'

export const DOCKER_SOCKET_PATH = process.env.DOCKER_SOCKET || '/var/run/docker.sock'

/** Programa que recorta mapas. */
export const PMTILES_BINARY = process.env.PMTILES_BINARY || PMTILES_BINARY_PATH

/** Carpeta de datos vista por el panel: `/app/storage` en la imagen de Docker. */
export const STORAGE_ROOT = IS_NATIVE ? join(process.cwd(), 'storage') : '/app/storage'

/** Aplicaciones que la app trae y sabe encender. Las demás solo existen para Docker. */
export const NATIVE_SERVICES = ['nomad_kiwix_server', 'nomad_qdrant', 'nomad_ollama']

/** Puertos propios, para no chocar con otro Ollama u otro servidor abierto en el mismo equipo. */
const NATIVE_PORTS: Record<string, string> = {
  '8090': '48090',
  '6333': '48333',
  '6334': '48334',
  '11434': '48434',
}

/** Deja una entrada del catálogo con los puertos del modo nativo. */
export function toNativeService<
  T extends { container_config?: string | null; ui_location?: string | null },
>(service: T): T {
  const containerConfig = service.container_config?.replace(/"HostPort":"(\d+)"/g, (match, port) =>
    NATIVE_PORTS[port] ? `"HostPort":"${NATIVE_PORTS[port]}"` : match
  )
  const uiLocation =
    service.ui_location && (NATIVE_PORTS[service.ui_location] ?? service.ui_location)
  return { ...service, container_config: containerConfig, ui_location: uiLocation }
}

/**
 * Espacio del disco donde vive el contenido, con la forma de `si.fsSize()`. En el equipo hay
 * varios discos y al usuario le importa el que guarda NOMAD, que suele ser externo.
 */
export async function storageVolume() {
  const { bsize, blocks, bavail } = await statfs(STORAGE_ROOT)
  const size = blocks * bsize
  const available = bavail * bsize
  const used = size - available
  const use = size > 0 ? (used / size) * 100 : 0
  return [{ fs: 'Disco de Alforja', type: process.platform === 'win32' ? 'NTFS' : 'APFS', size, used, available, use, mount: '/', rw: true }]
}
