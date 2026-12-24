// Modificado en Alforja respecto a Project NOMAD. Ver CAMBIOS.md.
import { useTranslation } from 'react-i18next'
import AppLayout from '~/layouts/AppLayout'

export default function About() {
  const { t } = useTranslation()
  return (
    <AppLayout>
      <div className="p-2">{t('pages.about.hello')}</div>
    </AppLayout>
  )
}
