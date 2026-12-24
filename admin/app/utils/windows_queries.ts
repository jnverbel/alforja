import si from 'systeminformation'
import { IS_NATIVE } from './native_runtime.js'

/** Cuánto sigue abierta la consola después de la última consulta. */
const IDLE_MS = 60_000
let closing: NodeJS.Timeout | undefined

/**
 * En Windows los datos del equipo se leen con PowerShell, y abrir una consola por consulta
 * cuesta segundos cada vez. Esto deja una sola abierta mientras se use. Debe durar más de diez
 * segundos: es lo que tarda PowerShell en guardar el índice que hace rápidas las siguientes.
 */
export function keepQueryShell(): void {
  if (!IS_NATIVE || process.platform !== 'win32') return
  si.powerShellStart()
  clearTimeout(closing)
  closing = setTimeout(() => si.powerShellRelease(), IDLE_MS)
  closing.unref()
}
