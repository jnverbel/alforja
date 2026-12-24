// Modificado en Alforja respecto a Project NOMAD. Ver CAMBIOS.md.
import { useTranslation } from 'react-i18next'
export default function ServerError(props: { error: any }) {
  const { t } = useTranslation()
  return (
    <>
      <div className="container">
        <div className="title">{t('pages.errors.serverError')}</div>

        <span>{props.error.message}</span>
      </div>
    </>
  )
}