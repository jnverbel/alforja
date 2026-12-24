import Docker from 'dockerode'
import { rename, unlink } from 'node:fs/promises'
import { setTimeout as sleep } from 'node:timers/promises'
import { SERVICE_NAMES } from '../../constants/service_names.js'
import { DOCKER_SOCKET_PATH } from './native_runtime.js'

/**
 * Windows no deja borrar ni reemplazar un archivo que otro programa tenga abierto; macOS y Linux
 * sí. Casi siempre es cosa de un momento (el antivirus, la biblioteca releyendo su catálogo),
 * así que se insiste unos segundos. En los otros sistemas el primer intento es el único.
 */
export function isBusyError(error: unknown, platform = process.platform): boolean {
  const code = (error as NodeJS.ErrnoException)?.code ?? ''
  return platform === 'win32' && ['EBUSY', 'EPERM', 'EACCES'].includes(code)
}

export async function retryWhileBusy<T>(
  action: () => Promise<T>,
  { attempts = 20, waitMs = 250, platform = process.platform } = {}
): Promise<T> {
  for (let attempt = 1; ; attempt++) {
    try {
      return await action()
    } catch (error) {
      if (!isBusyError(error, platform) || attempt >= attempts) throw error
      // El lector de libros suelta el archivo cuando se recoge la memoria (`--expose-gc`).
      ;(globalThis as { gc?: () => void }).gc?.()
      await sleep(waitMs)
    }
  }
}

/** `rename` que reemplaza el destino aunque alguien lo esté leyendo en ese instante. */
export function replaceFile(from: string, to: string): Promise<void> {
  return retryWhileBusy(() => rename(from, to))
}

let previous: Promise<unknown> = Promise.resolve()

/**
 * Borra un libro. En Windows, si la biblioteca lo tiene abierto, la apaga un momento. Van de a
 * uno: si no, quien termina primero vuelve a encenderla mientras el otro sigue borrando.
 */
export function deleteZimFile(path: string): Promise<void> {
  const turn = previous.then(() => removeZimFile(path))
  previous = turn.catch(() => {})
  return turn
}

async function removeZimFile(path: string): Promise<void> {
  const remove = () =>
    unlink(path).catch((error) => {
      if (error.code !== 'ENOENT') throw error
    })
  try {
    await remove()
  } catch (error) {
    if (!isBusyError(error)) throw error
    const library = new Docker({ socketPath: DOCKER_SOCKET_PATH }).getContainer(SERVICE_NAMES.KIWIX)
    const wasRunning = await library.stop().then(
      () => true,
      () => false
    )
    try {
      await retryWhileBusy(remove)
    } finally {
      // El libro ya se borró: que la biblioteca no encienda no es un fallo del borrado.
      if (wasRunning) {
        await library
          .start()
          .catch((err) => console.error('[deleteZimFile] La biblioteca no volvió a encender:', err))
      }
    }
  }
}
