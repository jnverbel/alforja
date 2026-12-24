import type { ApplicationService } from '@adonisjs/core/types'
import { queriesReady } from '../app/utils/windows_queries.js'

/** En Windows, deja listas las consultas de los datos del equipo. Ver `windows_queries.ts`. */
export default class WindowsQueriesProvider {
  constructor(protected app: ApplicationService) {}

  async ready() {
    // Sin `await`: el panel no debe esperar por esto para abrir.
    if (this.app.getEnvironment() === 'web') void queriesReady()
  }
}
