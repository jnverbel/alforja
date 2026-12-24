import { spawn } from 'node:child_process'
import { join } from 'node:path'

const POWERSHELL = join(
  process.env.SystemRoot ?? 'C:\\Windows',
  'System32\\WindowsPowerShell\\v1.0\\powershell.exe'
)

/**
 * En Windows los datos del equipo se leen con PowerShell. En un equipo nuevo, cada consulta
 * revisa todos sus módulos, y eso toma decenas de segundos. PowerShell guarda un índice para no
 * repetirlo, pero solo si sigue abierto unos diez segundos, y las consultas duran menos.
 *
 * Esto abre una consola que busca un comando inexistente, lo que obliga a revisar todo, y espera
 * a que el índice se guarde. La promesa se cumple cuando ya conviene consultar: enseguida si el
 * índice servía. Nunca falla: sin PowerShell, las consultas salen vacías y el panel sigue.
 */
export function prepareQueryIndex({
  command = POWERSHELL,
  quickMs = 5_000,
  maxMs = 120_000,
} = {}): Promise<void> {
  return new Promise((resolve) => {
    const script =
      "Get-Command Alforja-Indice -ErrorAction SilentlyContinue; 'listo'; Start-Sleep 15"
    const started = Date.now()
    try {
      const shell = spawn(command, ['-NoProfile', '-NonInteractive', '-Command', script], {
        stdio: ['ignore', 'pipe', 'ignore'],
        windowsHide: true,
      })
      setTimeout(() => shell.kill(), maxMs).unref()
      shell.on('error', () => resolve())
      shell.on('close', () => resolve())
      shell.stdout.on('data', () => {
        if (Date.now() - started < quickMs) resolve()
      })
    } catch {
      resolve()
    }
  })
}

let ready: Promise<void> | undefined

/** Se llama antes de consultar los datos del equipo. Fuera de Windows no hace nada. */
export async function queriesReady(): Promise<void> {
  if (process.platform !== 'win32') return
  ready ??= prepareQueryIndex()
  await ready
}
