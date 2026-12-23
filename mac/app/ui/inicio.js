const pieza = (id) => document.getElementById(id)

window.avisar = (paso) => {
  pieza('paso').textContent = paso
  if (paso.startsWith('Creando')) pieza('nota').hidden = false
  if (paso.startsWith('Guardando')) pieza('nota').hidden = true
}

// La primera línea explica el problema; el resto es el detalle técnico.
window.fallar = (mensaje) => {
  const [motivo, ...detalle] = mensaje.split('\n')
  pieza('motivo').textContent = motivo
  pieza('detalle').textContent = detalle.join('\n')
  pieza('detalle').hidden = detalle.length === 0
  pieza('abriendo').hidden = true
  pieza('falla').hidden = false
}
