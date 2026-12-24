import * as assert from 'node:assert/strict'
import { test } from 'node:test'

import {
  DOCKER_SOCKET_PATH,
  IS_NATIVE,
  PMTILES_BINARY,
  STORAGE_ROOT,
  toNativeService,
} from '../../app/utils/native_runtime.js'

test('sin las variables de Alforja.app todo queda como en la imagen de Docker', () => {
  assert.equal(IS_NATIVE, false)
  assert.equal(DOCKER_SOCKET_PATH, '/var/run/docker.sock')
  assert.equal(STORAGE_ROOT, '/app/storage')
  assert.equal(PMTILES_BINARY, '/usr/local/bin/pmtiles')
})

test('toNativeService cambia los puertos publicados y el enlace, no los internos', () => {
  const kiwix = toNativeService({
    service_name: 'nomad_kiwix_server',
    ui_location: '8090',
    container_config: JSON.stringify({
      HostConfig: { PortBindings: { '8080/tcp': [{ HostPort: '8090' }] } },
      ExposedPorts: { '8080/tcp': {} },
    }),
  })
  assert.equal(kiwix.ui_location, '48090')
  assert.deepEqual(JSON.parse(kiwix.container_config), {
    HostConfig: { PortBindings: { '8080/tcp': [{ HostPort: '48090' }] } },
    ExposedPorts: { '8080/tcp': {} },
  })
})

test('toNativeService respeta rutas y valores vacíos', () => {
  const ia = toNativeService({
    ui_location: '/chat',
    container_config: '{"HostPort":"11434"}',
  })
  assert.equal(ia.ui_location, '/chat')
  assert.equal(ia.container_config, '{"HostPort":"48434"}')
  assert.deepEqual(toNativeService({ ui_location: null, container_config: null }), {
    ui_location: null,
    container_config: undefined,
  })
})
