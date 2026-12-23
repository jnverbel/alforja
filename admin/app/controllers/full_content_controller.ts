import { DockerService } from '#services/docker_service'
import { FullContentService } from '#services/full_content_service'
import { inject } from '@adonisjs/core'
import type { HttpContext } from '@adonisjs/core/http'

@inject()
export default class FullContentController {
  constructor(private dockerService: DockerService) {}

  async status({ request, response }: HttpContext) {
    if (!(await FullContentService.isAvailable())) return response.notFound()
    return new FullContentService(this.dockerService).getStatus(request.input('refresh') === '1')
  }

  async start({ response }: HttpContext) {
    if (!(await FullContentService.isAvailable())) return response.notFound()
    return new FullContentService(this.dockerService).start()
  }
}
