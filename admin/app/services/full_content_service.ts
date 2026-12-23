import { readdir, realpath, rm, stat } from 'node:fs/promises'
import { basename, dirname, join } from 'node:path'
import logger from '@adonisjs/core/services/logger'
import InstalledResource from '#models/installed_resource'
import Service from '#models/service'
import { DockerService } from '#services/docker_service'
import { DownloadService } from '#services/download_service'
import { KiwixCatalogService, type CatalogResult } from '#services/kiwix_catalog_service'
import { MapService } from '#services/map_service'
import { OllamaService } from '#services/ollama_service'
import { QueueService } from '#services/queue_service'
import { DownloadModelJob } from '#jobs/download_model_job'
import { RunDownloadJob } from '#jobs/run_download_job'
import { FULL_CONTENT, MAP_UPDATE_AFTER_DAYS } from '../../constants/full_content.js'
import { SERVICE_NAMES } from '../../constants/service_names.js'
import type { FullContentItem, FullContentStatus } from '../../types/full_content.js'
import { ZIM_STORAGE_PATH } from '../utils/fs.js'
import {
  contentState,
  isExternalPath,
  isMapOutdated,
  itemsToDownload,
  mapVersionFromFilename,
  neededBytes,
} from '../utils/full_content.js'
import { IS_NATIVE, STORAGE_ROOT, storageVolume } from '../utils/native_runtime.js'

const ZIM_MIME_TYPES = ['application/x-zim', 'application/x-openzim', 'application/octet-stream']
const CATALOG_TTL_MS = 60 * 60 * 1000
const OFFLINE_TTL_MS = 30 * 1000

type JobInfo = { state: 'none' | 'running' | 'failed'; percent: number; jobId?: string }
const NO_JOB: JobInfo = { state: 'none', percent: 0 }

/** «Descargar todo»: Wikipedia en español, un modelo de IA mejor y el mapa de Colombia. */
export class FullContentService {
  /** La pantalla consulta el estado cada pocos segundos; el catálogo, no más de una vez por hora. */
  private static catalog: { latest: CatalogResult | null; expiresAt: number } | null = null

  constructor(private dockerService: DockerService) {}

  /** El botón solo se ofrece cuando los datos de NOMAD están en un disco externo. */
  static async isAvailable(): Promise<boolean> {
    if (!IS_NATIVE) return false
    try {
      return isExternalPath(await realpath(STORAGE_ROOT))
    } catch {
      return false
    }
  }

  async getStatus(refresh = false): Promise<FullContentStatus> {
    const [latest, jobs, volumes] = await Promise.all([
      this.latestWikipedia(refresh),
      new DownloadService(QueueService.getInstance()).listDownloadJobs(),
      storageVolume(),
    ])
    const fileJob = (filetype: string, matches: (filename: string) => boolean): JobInfo => {
      const job = jobs.find((j) => j.filetype === filetype && matches(basename(j.filepath)))
      if (!job) return NO_JOB
      return {
        state: job.status === 'failed' ? 'failed' : 'running',
        percent: job.progress,
        jobId: job.jobId,
      }
    }

    const { wikipedia, map, model } = FULL_CONTENT
    const [wikipediaRow, mapVersion, modelInstalled, modelJob, partials] = await Promise.all([
      InstalledResource.query()
        .where('resource_type', 'zim')
        .where('resource_id', wikipedia.resourceId)
        .first(),
      this.installedMapVersion(),
      this.isModelInstalled(),
      this.modelJob(),
      this.partialBytes(latest),
    ])
    const wikipediaJob = fileJob('zim', (name) => name.startsWith(`${wikipedia.resourceId}_`))
    const mapJob = fileJob(
      'map',
      (name) => mapVersionFromFilename(name, map.resourceId, map.maxzoom) !== null
    )

    const items: FullContentItem[] = [
      {
        id: 'wikipedia',
        state: contentState({
          installed: !!wikipediaRow,
          outdated: !!wikipediaRow && !!latest && latest.version > wikipediaRow.version,
          job: wikipediaJob.state,
        }),
        bytes: latest?.size_bytes || wikipedia.bytes,
        percent: wikipediaJob.percent,
        partialBytes: partials.wikipedia,
        jobId: wikipediaJob.jobId,
      },
      {
        id: 'model',
        state: contentState({ installed: modelInstalled, outdated: false, job: modelJob.state }),
        bytes: model.bytes,
        percent: modelJob.percent,
        partialBytes: partials.model,
        jobId: modelJob.jobId,
      },
      {
        id: 'map',
        state: contentState({
          installed: mapVersion !== null,
          outdated: mapVersion !== null && isMapOutdated(mapVersion, MAP_UPDATE_AFTER_DAYS),
          job: mapJob.state,
        }),
        bytes: map.bytes,
        percent: mapJob.percent,
        // Un mapa a medias no se puede retomar: empieza de nuevo.
        partialBytes: 0,
        jobId: mapJob.jobId,
      },
    ]

    const freeBytes = volumes[0].available
    const needed = neededBytes(items)
    return { items, online: !!latest, freeBytes, neededBytes: needed, fits: needed <= freeBytes }
  }

  /** Pone en cola lo que falte. Lo instalado y lo que ya se está bajando queda igual. */
  async start(): Promise<{ success: boolean; reason?: 'offline' | 'space' }> {
    const status = await this.getStatus(true)
    if (!status.online) return { success: false, reason: 'offline' }
    if (!status.fits) return { success: false, reason: 'space' }

    await this.ensureServices()
    const downloads = itemsToDownload(status.items).map((item) => {
      if (item.id === 'wikipedia') return this.downloadWikipedia()
      if (item.id === 'model') return this.downloadModel()
      return this.downloadMap()
    })
    const results = await Promise.allSettled(downloads)
    for (const result of results) {
      if (result.status === 'rejected') {
        logger.error(`[FullContentService] Could not queue a download: ${result.reason}`)
      }
    }
    return { success: results.every((result) => result.status === 'fulfilled') }
  }

  private async latestWikipedia(refresh: boolean): Promise<CatalogResult | null> {
    const cached = FullContentService.catalog
    if (!refresh && cached && cached.expiresAt > Date.now()) return cached.latest
    const latest = await new KiwixCatalogService()
      .getLatestZim(FULL_CONTENT.wikipedia.resourceId)
      .catch(() => null)
    FullContentService.catalog = {
      latest,
      expiresAt: Date.now() + (latest ? CATALOG_TTL_MS : OFFLINE_TTL_MS),
    }
    return latest
  }

  /** Se mira el archivo: al encender, el panel borra de su registro los mapas recortados. */
  private async installedMapVersion(): Promise<string | null> {
    const { resourceId, maxzoom } = FULL_CONTENT.map
    const { files } = await new MapService().listRegions().catch(() => ({ files: [] }))
    const versions = files.flatMap(
      (file) => mapVersionFromFilename(file.name, resourceId, maxzoom) ?? []
    )
    return versions.sort().at(-1) ?? null
  }

  private wikipediaPath(version: string): string {
    const filename = `${FULL_CONTENT.wikipedia.resourceId}_${version}.zim`
    return join(process.cwd(), ZIM_STORAGE_PATH, filename)
  }

  private async partialBytes(latest: CatalogResult | null) {
    // Los bloques ocupados y no el tamaño: Ollama reserva el archivo completo desde el comienzo.
    const onDisk = (path: string) =>
      stat(path).then(
        (stats) => stats.blocks * 512,
        () => 0
      )
    const blobs = join(STORAGE_ROOT, 'ollama', 'models', 'blobs')
    const names = await readdir(blobs).catch(() => [])
    const models = await Promise.all(
      names.filter((name) => name.endsWith('-partial')).map((name) => onDisk(join(blobs, name)))
    )
    return {
      wikipedia: latest ? await onDisk(`${this.wikipediaPath(latest.version)}.tmp`) : 0,
      model: models.reduce((total, bytes) => total + bytes, 0),
    }
  }

  /** Lo que quedó a medias de una versión que ya no se ofrece ocuparía el disco para siempre. */
  private async removeOldPartials(currentPath: string): Promise<void> {
    const folder = dirname(currentPath)
    const prefix = `${FULL_CONTENT.wikipedia.resourceId}_`
    for (const name of await readdir(folder).catch(() => [])) {
      if (!name.startsWith(prefix) || !name.endsWith('.zim.tmp')) continue
      if (name !== `${basename(currentPath)}.tmp`) await rm(join(folder, name), { force: true })
    }
  }

  private async isModelInstalled(): Promise<boolean> {
    if (!(await this.dockerService.getServiceURL(SERVICE_NAMES.OLLAMA))) return false
    const models = await new OllamaService().getModels().catch(() => null)
    return !!models?.some((model) => model.name === FULL_CONTENT.model.name)
  }

  private async modelJob(): Promise<JobInfo> {
    const job = await DownloadModelJob.getByModelName(FULL_CONTENT.model.name)
    if (!job) return NO_JOB
    const state = await job.getState()
    if (state === 'completed' || state === 'unknown') return NO_JOB
    return {
      state: state === 'failed' ? 'failed' : 'running',
      percent: Number(job.progress) || 0,
      jobId: job.id,
    }
  }

  /** En un disco nuevo la biblioteca y la IA pueden no estar encendidas todavía. */
  private async ensureServices(): Promise<void> {
    for (const name of [SERVICE_NAMES.KIWIX, SERVICE_NAMES.OLLAMA]) {
      const service = await Service.findBy('service_name', name)
      if (service && !service.installed) await this.dockerService.createContainerPreflight(name)
    }
  }

  private async downloadWikipedia(): Promise<void> {
    const latest = await this.latestWikipedia(false)
    if (!latest) throw new Error('Wikipedia is not available in the catalog')
    const { resourceId } = FULL_CONTENT.wikipedia
    // Quita el registro de un intento fallido, que impediría volver a empezar.
    if (await RunDownloadJob.getActiveByUrl(latest.download_url)) return
    const filepath = this.wikipediaPath(latest.version)
    await this.removeOldPartials(filepath)
    await RunDownloadJob.dispatch({
      url: latest.download_url,
      filepath,
      timeout: 30000,
      allowedMimeTypes: ZIM_MIME_TYPES,
      filetype: 'zim',
      title: 'Wikipedia en español',
      totalBytes: latest.size_bytes,
      resourceMetadata: {
        resource_id: resourceId,
        version: latest.version,
        collection_ref: null,
        browse_only: true,
      },
    })
  }

  private async downloadModel(): Promise<void> {
    await DownloadModelJob.dispatch({ modelName: FULL_CONTENT.model.name, makeDefault: true })
  }

  private async downloadMap(): Promise<void> {
    const { country, maxzoom, bytes } = FULL_CONTENT.map
    await new MapService().extractRegion({
      countries: [country],
      maxzoom,
      label: 'Colombia',
      estimatedBytes: bytes,
    })
  }
}
