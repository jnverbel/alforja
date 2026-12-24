/**
 * Usa Alforja en Windows de principio a fin: node windows/probar.mjs ALFORJA CAPTURAS ETAPA
 *   primera  enciende con datos vacíos, usa cada aplicación y cierra.
 *   usuario  lo básico, desde una cuenta sin permisos de administrador.
 *   segunda  después de cambiar la letra del disco: conserva los datos, cierre forzado y ventana.
 * Necesita internet (un mapa y dos modelos de IA) y Playwright con su Chromium.
 */
import assert from 'node:assert/strict'
import { execFileSync, spawn } from 'node:child_process'
import { createRequire } from 'node:module'
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { basename, join } from 'node:path'
import { setTimeout as dormir } from 'node:timers/promises'

const [carpeta, capturas, etapa] = process.argv.slice(2)
const EXE = join(carpeta, 'Alforja.exe')
const DATOS = join(carpeta, 'Alforja Datos')
const PANEL = 'http://127.0.0.1:48080'
const MODELO = 'qwen3:0.6b'
mkdirSync(capturas, { recursive: true })

async function pedir(ruta, opciones = {}) {
  const { json, ...resto } = opciones
  const r = await fetch(new URL(ruta, PANEL), {
    ...(json && { method: 'POST', body: JSON.stringify(json), headers: { 'content-type': 'application/json' } }),
    ...resto,
    signal: AbortSignal.timeout(240_000),
  })
  const texto = await r.text()
  assert.ok(r.ok, `${ruta}: ${r.status} ${texto.slice(0, 400)}`)
  return texto.startsWith('{') || texto.startsWith('[') ? JSON.parse(texto) : texto
}

async function esperar(que, condicion, segundos) {
  const limite = Date.now() + segundos * 1000
  let ultimo
  while (Date.now() < limite) {
    try {
      const v = await condicion()
      if (v) return v
    } catch (e) {
      ultimo = e
    }
    await dormir(500)
  }
  throw new Error(`Se agotó el tiempo: ${que}. ${ultimo?.message ?? ''}`)
}

const poder = (orden) =>
  execFileSync('powershell', ['-NoProfile', '-Command', orden], { encoding: 'utf8' }).trim()
/** Programas de Alforja abiertos: los propios se ven por su carpeta, real o de trabajo. */
const abiertos = () =>
  poder(
    `Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -match '\\\\Alforja\\\\' } | ForEach-Object { "$($_.ProcessId) $($_.Name)" }`
  )
    .split(/\r?\n/)
    .filter(Boolean)
const registro = (nombre) => readFileSync(join(DATOS, 'registros', nombre), 'utf8')
const lista = () => esperar('encendido', async () => (await fetch(`${PANEL}/api/health`)).ok && (await fetch(`${PANEL}/home`)).ok, 240)

/** Sin ventana y con consola oculta, para poder mandarle Control+C como haría una persona. */
async function encender() {
  const inicio = Date.now()
  const mensajes = join(capturas, `${etapa}-mensajes.txt`)
  // Desde un .cmd, la consola espera a la app y le pasa a dónde escribir.
  const orden = join(capturas, 'encender.cmd')
  writeFileSync(orden, '@"%ALFORJA%" --sin-ventana > "%MENSAJES%" 2>&1\r\n')
  const consola = spawn('cmd.exe', ['/d', '/c', orden.replaceAll('/', '\\')], {
    windowsHide: true,
    stdio: 'ignore',
    env: { ...process.env, ALFORJA: EXE, MENSAJES: mensajes },
  })
  const cerro = new Promise((_, fallar) => consola.once('exit', (c) => fallar(new Error(`la app se cerró (${c})`))))
  await Promise.race([lista(), cerro]).catch((e) => {
    throw new Error(`${e.message}\n${readFileSync(mensajes, 'utf8')}\nAbiertos: ${abiertos().join(', ')}`)
  })
  cerro.catch(() => {})
  console.log(`  encendió en ${Math.round((Date.now() - inicio) / 1000)} s`)
  return consola
}

async function apagar(consola) {
  const inicio = Date.now()
  spawn(EXE, ['--cerrar', String(consola.pid)], { stdio: 'ignore' })
  await cerrado()
  console.log(`  cerró en ${Math.round((Date.now() - inicio) / 1000)} s`)
}

async function cerrado() {
  await esperar('que se cierren todos los programas', () => abiertos().length === 0, 90).catch((e) => {
    throw new Error(`${e.message} Siguen: ${abiertos().join(', ')}`)
  })
  assert.match(registro('base.log').split('\n').slice(-4).join('\n'), /Shutdown complete/, 'MySQL no cerró en orden')
  assert.match(registro('colas.log').split('\n').slice(-6).join('\n'), /bye bye/, 'Valkey no cerró en orden')
}

const servicios = async () => new Map((await pedir('/api/system/services')).map((s) => [s.service_name, s]))
const accion = (service_name, action) => pedir('/api/system/services/affect', { json: { service_name, action } })

async function datosDelEquipo(cual, tope) {
  const inicio = Date.now()
  const datos = await pedir('/api/system/info')
  const segundos = (Date.now() - inicio) / 1000
  console.log(`  datos del equipo, ${cual}: ${segundos} s`)
  assert.ok(segundos < tope, `los datos del equipo tardaron ${segundos} s ${cual}`)
  return datos
}

async function preguntarAlModelo() {
  const r = await pedir('/api/ollama/chat', {
    json: { model: MODELO, stream: false, think: false, messages: [{ role: 'user', content: 'Responde solo con la palabra: hola' }] },
  })
  const texto = r.message?.content ?? ''
  assert.ok(texto.length > 0, `el modelo no respondió: ${JSON.stringify(r).slice(0, 300)}`)
  console.log(`  el modelo dijo: ${texto.slice(0, 80)}`)
}

const libros = async () => ((await pedir('/api/zim/list')).files ?? []).map((f) => f.name)

/** Los libros que de verdad muestra la biblioteca, no los que hay en el disco. */
const enBiblioteca = (titulo) => esperar(`${titulo} en la biblioteca`, async () => {
  const t = await (await fetch('http://127.0.0.1:48090/catalog/v2/entries')).text()
  const libro = t.match(/href="\/content\/([^"]+)"/)?.[1]
  return libro && (await fetch(`http://127.0.0.1:48090/content/${libro}`)).ok && libro
}, 60)

async function capturar(paginas) {
  const { chromium } = createRequire(join(process.cwd(), 'x.js'))('playwright')
  const navegador = await chromium.launch()
  try {
    for (const [nombre, ruta, ancho] of paginas) {
      const p = await navegador.newPage({ viewport: { width: ancho ?? 1280, height: 860 } })
      await p.goto(new URL(ruta, PANEL).href, { waitUntil: 'load' })
      await p.waitForTimeout(4000)
      await p.screenshot({ path: join(capturas, `${nombre}.png`) })
      await p.close()
    }
  } finally {
    await navegador.close()
  }
}

function capturarPantalla(nombre) {
  const destino = join(capturas, `${nombre}.png`).replaceAll("'", "''")
  poder(
    `Add-Type -AssemblyName System.Windows.Forms,System.Drawing; $s=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds; $b=New-Object System.Drawing.Bitmap $s.Width,$s.Height; [System.Drawing.Graphics]::FromImage($b).CopyFromScreen(0,0,0,0,$b.Size); $b.Save('${destino}')`
  )
}

const pasos = { primera: [], segunda: [], usuario: [] }
let consola
let ventana

pasos.primera = [
  ['enciende con datos vacíos', async () => {
    consola = await encender()
    assert.ok(existsSync(join(DATOS, 'claves.json')))
  }],
  ['la biblioteca abre y busca', async () => {
    const inicio = await (await fetch('http://127.0.0.1:48090/')).text()
    assert.match(inicio, /class="cabecera"/)
    const libro = await enBiblioteca('el libro de muestra')
    const r = await fetch(`http://127.0.0.1:48090/search?books.name=${encodeURIComponent(libro)}&pattern=world`)
    assert.equal(r.status, 200, 'la búsqueda falló')
    assert.match(await r.text(), /href="\/content\//, 'la búsqueda no encontró nada')
  }],
  ['el lector del panel lee los datos del libro', async () => {
    await pedir('/api/zim/rescan-library', { json: {} })
    const xml = readFileSync(join(DATOS, 'storage', 'zim', 'kiwix-library.xml'), 'utf8')
    assert.match(xml, /articleCount="\d+"/)
    // La biblioteca relee la lista sola, un momento después.
    await dormir(5000)
    await enBiblioteca('el libro de muestra, después de actualizar la lista,')
  }],
  ['muestra los datos del equipo', async () => {
    // La primera vez Windows arma un índice y depende del equipo; lo que no puede pasar es que
    // lo arme de nuevo en cada consulta.
    const i = await datosDelEquipo('la primera vez', 60)
    await datosDelEquipo('la segunda', 5)
    console.log(`  ${i.os?.distro} · ${i.cpu?.brand} · ${i.fsSize?.[0]?.type} · ${i.gpuHealth?.status}`)
    assert.equal(i.fsSize[0].type, 'NTFS')
    assert.ok(i.fsSize[0].size > 1e9)
  }],
  ['descarga un mapa', async () => {
    await pedir('/api/maps/extract', { json: { countries: ['MC'], maxzoom: 10 } })
    await esperar('el mapa de Mónaco', async () => (await pedir('/api/maps/regions')).files.some((f) => /mc/i.test(f.name)), 180)
  }],
  ['enciende la base de conocimiento y la IA', async () => {
    // Las aplicaciones que no vienen encendidas se piden igual que en la pantalla.
    for (const [nombre, s] of await servicios()) {
      if (!['nomad_qdrant', 'nomad_ollama'].includes(nombre) || s.status === 'running') continue
      await (s.installed ? accion(nombre, 'start') : pedir('/api/system/services/install', { json: { service_name: nombre } }))
    }
    await esperar('Ollama', async () => (await fetch('http://127.0.0.1:48434/api/version')).ok, 90)
    await esperar('Qdrant', async () => (await fetch('http://127.0.0.1:48333/healthz')).ok, 90)
  }],
  ['baja un modelo y responde', async () => {
    await pedir('/api/ollama/models', { json: { model: MODELO } })
    await esperar('el modelo', async () => JSON.stringify(await pedir('/api/ollama/installed-models')).includes(MODELO), 300)
    await preguntarAlModelo()
    console.log(`  ${registro('nomad_ollama.log').match(/.*inference compute.*/)?.[0]?.slice(0, 200)}`)
  }],
  ['aprende un documento', async () => {
    const f = new FormData()
    f.append('file', new Blob(['El faro de Alforja se encendió el 7 de marzo de 1931 en Puerto Ñandú.']), 'faro ñandú.txt')
    const { fileName } = await pedir('/api/rag/upload', { method: 'POST', body: f })
    await esperar('el documento', async () => {
      const r = await fetch('http://127.0.0.1:48333/collections')
      const { result } = await r.json()
      for (const c of result.collections) {
        const n = await fetch(`http://127.0.0.1:48333/collections/${c.name}/points/count`, { method: 'POST', body: '{}', headers: { 'content-type': 'application/json' } })
        if ((await n.json()).result.count > 0) return true
      }
    }, 300)
    const archivos = JSON.stringify(await pedir('/api/rag/files'))
    assert.ok(archivos.includes(fileName), archivos.slice(0, 300))
  }],
  ['borra un libro que está abierto', async () => {
    const zim = join(DATOS, 'storage', 'zim')
    const [muestra] = await libros()
    const f = new FormData()
    f.append('file', new Blob([readFileSync(join(zim, muestra))]), 'repetido.zim')
    await pedir('/api/zim/upload', { method: 'POST', body: f })
    await esperar('el libro subido', async () => (await libros()).includes('repetido.zim'), 30)
    await fetch('http://127.0.0.1:48090/catalog/v2/entries')
    await pedir('/api/zim/repetido.zim', { method: 'DELETE' })
    assert.ok(!readdirSync(zim).includes('repetido.zim'))
    await dormir(5000)
    await enBiblioteca('el libro de muestra, después de borrar otro,')
  }],
  ['las pantallas se ven', () => capturar([
    ['inicio', '/home'], ['inicio-celular', '/home', 390], ['mapas', '/maps'], ['chat', '/chat'],
    ['sistema', '/settings/system'], ['biblioteca', 'http://127.0.0.1:48090/'],
  ])],
  ['cierra en orden', () => apagar(consola)],
]

pasos.segunda = [
  ['conserva los datos con otra letra de disco', async () => {
    consola = await encender()
    await datosDelEquipo('al reabrir', 15)
    await datosDelEquipo('la segunda', 5)
    await enBiblioteca('el libro de muestra')
    assert.ok((await pedir('/api/maps/regions')).files.some((f) => /mc/i.test(f.name)))
    await esperar('la IA', async () => (await fetch('http://127.0.0.1:48434/api/version')).ok, 90)
    await preguntarAlModelo()
    assert.match(JSON.stringify(await pedir('/api/rag/files')), /faro/)
  }],
  ['ofrece descargar todo, por ser disco externo', async () => {
    const s = await pedir('/api/full-content')
    assert.ok(s && typeof s === 'object')
  }],
  ['no se abre dos veces', async () => {
    const otra = spawn(EXE, ['--sin-ventana'], { stdio: 'ignore' })
    const codigo = await new Promise((r) => otra.on('exit', r))
    assert.equal(codigo, 1)
    assert.ok((await fetch(`${PANEL}/home`)).ok, 'el segundo intento dañó al primero')
  }],
  ['un cierre forzado no deja nada abierto', async () => {
    const antes = abiertos()
    const app = antes.find((p) => /alforja\.exe/i.test(p))
    console.log(`  ${antes.join(', ')}`)
    execFileSync('taskkill', ['/F', '/PID', app.split(' ')[0]])
    await esperar('que se cierre todo', () => abiertos().length === 0, 20)
  }],
  ['la ventana abre después de un cierre forzado', async () => {
    ventana = spawn(EXE, [], { stdio: 'ignore' })
    await dormir(2500)
    capturarPantalla('ventana-abriendo')
    await lista()
    await dormir(8000)
    capturarPantalla('ventana')
    assert.ok((await libros()).length > 0)
  }],
  ['cerrar la ventana apaga todo', async () => {
    const fin = new Promise((r) => ventana.on('exit', r))
    execFileSync('taskkill', ['/PID', String(ventana.pid)])
    assert.equal(await fin, 0)
    await cerrado()
    assert.ok(!existsSync('C:\\ProgramData\\Alforja'), 'quedó la carpeta de trabajo')
  }],
]

/** Se corre desde una cuenta sin permisos de administrador. */
pasos.usuario = [
  ['enciende sin permisos de administrador', async () => {
    const grupos = execFileSync('whoami', ['/groups'], { encoding: 'utf8' })
    assert.ok(!grupos.includes('S-1-5-32-544'), 'esta cuenta es de administrador')
    consola = await encender()
    assert.ok((await libros()).length > 0)
    await preguntarAlModelo()
  }],
  ['cierra en orden', () => apagar(consola)],
]

let fallas = 0
for (const [nombre, paso] of pasos[etapa]) {
  const inicio = Date.now()
  try {
    await paso()
    console.log(`BIEN   ${nombre} (${Math.round((Date.now() - inicio) / 1000)} s)`)
  } catch (e) {
    fallas++
    console.log(`FALLA  ${nombre}: ${e.message}`)
    // Sin encender no hay nada más que probar.
    if (paso === pasos[etapa][0][1]) break
  }
}
console.log(fallas ? `${fallas} con falla en ${basename(carpeta)}` : 'Todo bien')
process.exit(fallas ? 1 : 0)
