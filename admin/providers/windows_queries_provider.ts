import type { ApplicationService } from '@adonisjs/core/types'
import si from 'systeminformation'
import { keepQueryShell } from '../app/utils/windows_queries.js'

/**
 * En Windows, la primera consulta de los datos del equipo puede tardar medio minuto. Se hace una
 * al abrir el panel para que la pantalla del sistema la encuentre lista. En otros sistemas
 * no hace nada.
 */
export default class WindowsQueriesProvider {
  constructor(protected app: ApplicationService) {}

  async ready() {
    if (this.app.getEnvironment() !== 'web' || process.platform !== 'win32') return
    keepQueryShell()
    si.cpu().catch(() => {})
  }
}
