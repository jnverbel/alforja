import i18n from '~/i18n'

/**
 * Pregunta de confirmación con el `<dialog>` del navegador. Reemplaza a `window.confirm`, que
 * dentro de Alforja.app no aparece y siempre responde «Cancelar».
 */
export function confirmDialog(message: string): Promise<boolean> {
  const dialog = document.createElement('dialog')
  dialog.className =
    'm-auto w-[min(92vw,28rem)] rounded-xl border border-desert-tan-lighter bg-surface-primary p-6 text-text-primary shadow-xl backdrop:bg-black/50'
  dialog.setAttribute('aria-describedby', 'confirm-dialog-message')

  const text = document.createElement('p')
  text.id = 'confirm-dialog-message'
  text.className = 'text-lg'
  text.textContent = message

  const form = document.createElement('form')
  form.method = 'dialog'
  form.className = 'mt-6 flex flex-wrap justify-end gap-3'
  const button = (value: string, label: string, colors: string) => {
    const element = document.createElement('button')
    element.value = value
    element.textContent = label
    element.className = `cursor-pointer rounded-md px-5 py-2.5 text-base font-semibold ${colors}`
    return element
  }
  form.append(
    button('no', i18n.t('common.cancel'), 'border border-desert-green text-text-primary'),
    button('yes', i18n.t('common.confirm'), 'bg-desert-green text-white')
  )

  dialog.append(text, form)
  document.body.append(dialog)
  return new Promise((resolve) => {
    // Escape también cierra, con `returnValue` vacío: cuenta como cancelar.
    dialog.addEventListener('close', () => {
      dialog.remove()
      resolve(dialog.returnValue === 'yes')
    })
    dialog.showModal()
  })
}
