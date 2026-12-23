import { useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import {
  IconAlertTriangle,
  IconCircleCheck,
  IconCloudDownload,
  IconLoader2,
  IconRefresh,
} from '@tabler/icons-react'
import type { FullContentItem, FullContentState } from '../../types/full_content'
import api from '~/lib/api'
import { confirmDialog } from '~/lib/confirm_dialog'
import ProgressBar from './ProgressBar'
import StyledButton from './StyledButton'

const STATE_ICONS: Record<FullContentState, React.ReactNode> = {
  installed: <IconCircleCheck className="text-desert-green" />,
  pending: <IconCloudDownload className="text-text-muted" />,
  update: <IconRefresh className="text-desert-orange" />,
  downloading: <IconLoader2 className="text-desert-green motion-safe:animate-spin" />,
  failed: <IconAlertTriangle className="text-desert-red" />,
}

/** Baja de una vez Wikipedia, el modelo de IA y el mapa. Solo aparece en un disco externo. */
export default function FullContentCard() {
  const { t, i18n } = useTranslation()
  const [busy, setBusy] = useState(false)
  const [startFailed, setStartFailed] = useState(false)

  const { data: status, refetch } = useQuery({
    queryKey: ['full-content'],
    queryFn: async () => (await api.getFullContentStatus()) ?? null,
    refetchInterval: (query) =>
      query.state.data?.items.some((item) => item.state === 'downloading') ? 3000 : 30000,
  })
  if (!status) return null

  // En miles, como los muestra el Finder.
  const size = (bytes: number) =>
    new Intl.NumberFormat(i18n.language, {
      style: 'unit',
      unit: 'gigabyte',
      maximumFractionDigits: 1,
    }).format(bytes / 1e9)

  const has = (state: FullContentState) => status.items.some((item) => item.state === state)
  const downloading = has('downloading')
  const missing = has('pending') || has('failed') || has('update')
  const space = { needed: size(status.neededBytes), free: size(status.freeBytes) }

  const run = async (action: () => Promise<unknown>) => {
    setBusy(true)
    setStartFailed(false)
    try {
      await action()
      await refetch()
    } finally {
      setBusy(false)
    }
  }

  const start = () =>
    run(async () => {
      const result = await api.startFullContent()
      // La falta de red o de espacio ya la explica el estado que se vuelve a consultar.
      setStartFailed(!result || (!result.success && !result.reason))
    })

  const cancel = async () => {
    if (!(await confirmDialog(t('home.fullContent.cancelConfirm')))) return
    const jobs = status.items.flatMap((item) => (item.jobId ? [item.jobId] : []))
    await run(() => Promise.all(jobs.map((jobId) => api.cancelDownloadJob(jobId))))
  }

  const message = () => {
    if (downloading) return t('home.fullContent.keepOpen')
    if (startFailed) return t('home.fullContent.error')
    if (!missing) {
      return t(status.online ? 'home.fullContent.upToDate' : 'home.fullContent.offlineReady')
    }
    if (!status.online) return t('home.fullContent.offline')
    return t(status.fits ? 'home.fullContent.space' : 'home.fullContent.noSpace', space)
  }

  const startLabel = () => {
    if (has('failed')) return t('home.fullContent.retry')
    return has('pending') ? t('home.fullContent.download') : t('home.fullContent.update')
  }

  const row = (item: FullContentItem) => (
    <li key={item.id} className="flex items-start gap-3 py-3">
      <span className="mt-0.5 shrink-0" aria-hidden="true">
        {STATE_ICONS[item.state]}
      </span>
      <div className="min-w-0 flex-1">
        <div className="flex flex-wrap justify-between gap-x-4">
          <span className="font-semibold">{t(`home.fullContent.items.${item.id}`)}</span>
          <span className="text-text-secondary">{size(item.bytes)}</span>
        </div>
        <p className="text-text-secondary">
          {t(`home.fullContent.states.${item.state}`, { percent: Math.floor(item.percent) })}
        </p>
        {item.state === 'downloading' && (
          <div className="mt-2">
            <ProgressBar progress={Math.min(item.percent, 99)} />
          </div>
        )}
      </div>
    </li>
  )

  return (
    <section
      aria-labelledby="full-content-title"
      className="mx-4 mt-4 rounded-lg border-2 border-desert-green bg-surface-primary p-5 text-base text-text-primary"
    >
      <h2 id="full-content-title" className="text-2xl font-bold">
        {t('home.fullContent.title')}
      </h2>
      <p>{t('home.fullContent.summary')}</p>
      <ul className="my-3 divide-y divide-border-subtle">{status.items.map(row)}</ul>
      <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <p role="status">{message()}</p>
        <div className="flex shrink-0 flex-wrap gap-3">
          {downloading && (
            <StyledButton variant="outline" icon="IconX" size="lg" loading={busy} onClick={cancel}>
              {t('home.fullContent.cancel')}
            </StyledButton>
          )}
          {missing && (
            <StyledButton
              icon="IconDownload"
              size="lg"
              loading={busy}
              disabled={!status.online || !status.fits}
              onClick={start}
            >
              {startLabel()}
            </StyledButton>
          )}
          {!downloading && !missing && (
            <StyledButton
              variant="outline"
              icon="IconRefresh"
              size="lg"
              loading={busy}
              onClick={() => run(() => api.getFullContentStatus(true))}
            >
              {t('home.fullContent.check')}
            </StyledButton>
          )}
        </div>
      </div>
    </section>
  )
}
