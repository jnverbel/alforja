// Modificado en Alforja respecto a Project NOMAD. Ver CAMBIOS.md.
import type { FullContentItem, FullContentState } from '../../types/full_content.js'
import { DOWNLOAD_FREE_SPACE_HEADROOM_BYTES } from './download_integrity.js'

/**
 * En macOS los discos externos se montan en `/Volumes`. En Windows es externo todo el que no
 * tenga el sistema, que suele ser `C:`.
 */
export function isExternalPath(realPath: string, systemDrive = process.env.SystemDrive): boolean {
  const drive = realPath.match(/^[a-z]:/i)?.[0]
  if (drive) return drive.toUpperCase() !== (systemDrive ?? 'C:').toUpperCase()
  return realPath.startsWith('/Volumes/')
}

/** Estado de un contenido. Una descarga en curso manda sobre lo que ya esté instalado. */
export function contentState(input: {
  installed: boolean
  outdated: boolean
  job: 'none' | 'running' | 'failed'
}): FullContentState {
  if (input.job === 'running') return 'downloading'
  if (input.installed && !input.outdated) return 'installed'
  if (input.job === 'failed') return 'failed'
  return input.installed ? 'update' : 'pending'
}

/** Contenidos que faltan por bajar. */
export function itemsToDownload(items: FullContentItem[]): FullContentItem[] {
  return items.filter((item) => ['pending', 'update', 'failed'].includes(item.state))
}

/**
 * Espacio que hace falta. Una versión nueva cuenta completa, porque la anterior se borra al
 * final. Lo ya bajado de una descarga sin terminar se descuenta, porque se aprovecha.
 */
export function neededBytes(items: FullContentItem[]): number {
  const downloads = items.reduce((total, item) => {
    if (item.state === 'installed') return total
    return total + Math.max(0, item.bytes - item.partialBytes)
  }, 0)
  return downloads > 0 ? downloads + DOWNLOAD_FREE_SPACE_HEADROOM_BYTES : 0
}

/** Fecha de un mapa recortado (`co_20261223_z15.pmtiles`), o null si es otro o tiene menos detalle. */
export function mapVersionFromFilename(
  filename: string,
  resourceId: string,
  maxzoom: number
): string | null {
  const [, id, version, zoom] = filename.match(/^(.+)_(\d{8})_z(\d+)\.pmtiles$/) ?? []
  return id === resourceId && Number(zoom) === maxzoom ? version : null
}

/** `version` es la fecha del mapa, `AAAAMMDD`. */
export function isMapOutdated(version: string, maxAgeDays: number, now = new Date()): boolean {
  const [, year, month, day] = version.match(/^(\d{4})(\d{2})(\d{2})$/) ?? []
  if (!year) return true
  const age = now.getTime() - Date.UTC(Number(year), Number(month) - 1, Number(day))
  return age > maxAgeDays * 86_400_000
}
