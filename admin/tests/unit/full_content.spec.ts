// Modificado en Alforja respecto a Project NOMAD. Ver CAMBIOS.md.
import * as assert from 'node:assert/strict'
import { test } from 'node:test'

import type { FullContentItem, FullContentState } from '../../types/full_content.js'
import { DOWNLOAD_FREE_SPACE_HEADROOM_BYTES } from '../../app/utils/download_integrity.js'
import {
  contentState,
  isExternalPath,
  isMapOutdated,
  itemsToDownload,
  mapVersionFromFilename,
  neededBytes,
} from '../../app/utils/full_content.js'

const item = (state: FullContentState, bytes = 1000, partialBytes = 0): FullContentItem => ({
  id: 'map',
  state,
  bytes,
  percent: 0,
  partialBytes,
})

test('solo un volumen montado aparte cuenta como disco externo', () => {
  assert.equal(isExternalPath('/Volumes/Disco Ñandú/NOMAD Datos/storage'), true)
  assert.equal(isExternalPath('/Users/ana/NOMAD Datos/storage'), false)
  assert.equal(isExternalPath('/VolumesFalsos/x'), false)
  assert.equal(isExternalPath('E:\\Alforja\\Alforja Datos\\storage', 'C:'), true)
  assert.equal(isExternalPath('c:\\Alforja\\Alforja Datos\\storage', 'C:'), false)
})

test('el estado distingue lo instalado, lo que falta y lo que va en camino', () => {
  const state = (installed: boolean, outdated: boolean, job: 'none' | 'running' | 'failed') =>
    contentState({ installed, outdated, job })
  assert.equal(state(false, false, 'none'), 'pending')
  assert.equal(state(true, false, 'none'), 'installed')
  assert.equal(state(true, true, 'none'), 'update')
  assert.equal(state(true, true, 'running'), 'downloading')
  assert.equal(state(false, false, 'failed'), 'failed')
  // Un fallo viejo no tapa algo que ya está instalado y al día.
  assert.equal(state(true, false, 'failed'), 'installed')
})

test('no se vuelve a bajar lo instalado ni lo que ya va en camino', () => {
  const items = (['installed', 'downloading', 'pending', 'update', 'failed'] as const).map((s) =>
    item(s)
  )
  assert.deepEqual(
    itemsToDownload(items).map((i) => i.state),
    ['pending', 'update', 'failed']
  )
})

test('el espacio cuenta completo lo que falta y solo el resto de lo que va en camino', () => {
  assert.equal(neededBytes([item('installed')]), 0)
  assert.equal(
    neededBytes([item('pending', 1000), item('update', 500), item('downloading', 1000, 750)]),
    1750 + DOWNLOAD_FREE_SPACE_HEADROOM_BYTES
  )
  // Una descarga fallida se retoma: no puede pedir otra vez el espacio que ya ocupa.
  assert.equal(neededBytes([item('failed', 1000, 900)]), 100 + DOWNLOAD_FREE_SPACE_HEADROOM_BYTES)
  assert.equal(neededBytes([item('failed', 1000, 1200)]), 0)
})

test('un mapa envejece después del plazo', () => {
  const now = new Date('2026-12-23T00:00:00Z')
  assert.equal(isMapOutdated('20261201', 180, now), false)
  assert.equal(isMapOutdated('20260101', 180, now), true)
  assert.equal(isMapOutdated('sin fecha', 180, now), true)
})

test('un mapa con menos detalle o de otro país no cuenta como el completo', () => {
  assert.equal(mapVersionFromFilename('co_20261223_z15.pmtiles', 'co', 15), '20261223')
  assert.equal(mapVersionFromFilename('co_20261223_z8.pmtiles', 'co', 15), null)
  assert.equal(mapVersionFromFilename('custom-co_20261223_z15.pmtiles', 'co', 15), null)
  assert.equal(mapVersionFromFilename('world.pmtiles', 'co', 15), null)
})
