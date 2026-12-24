import type { Queue } from 'bullmq'

/**
 * Devuelve a la fila las descargas que quedaron a medias al cerrar Alforja.app. Sin esto siguen
 * «tomadas» por el proceso que ya no existe hasta que vence su bloqueo (30 minutos), y varios
 * cierres seguidos las dan por fallidas. También las que esperaban para reintentar: el cierre les
 * gastó un intento que no fue culpa de la descarga.
 *
 * Solo sirve antes de encender los trabajadores y cuando hay uno solo, como en Alforja.app: así
 * ninguna tarea activa puede ser legítima. Volver a crear la tarea reinicia sus intentos; lo ya
 * bajado sigue en el disco y se aprovecha.
 */
export async function resumeInterruptedDownloads(queue: Queue): Promise<number> {
  const jobs = await queue.getJobs(['active', 'delayed'])
  const interrupted = jobs.filter((job) => job?.id && job.data)
  const client = await queue.client
  for (const job of interrupted) {
    await client.del(`${queue.toKey(job.id!)}:lock`)
    await job.remove()
    await queue.add(job.name, job.data, { ...job.opts, jobId: job.id })
  }
  return interrupted.length
}
