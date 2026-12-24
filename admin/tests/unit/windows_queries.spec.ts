import * as assert from 'node:assert/strict'
import { chmodSync, mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'

import { prepareQueryIndex } from '../../app/utils/windows_queries.js'

/** Un PowerShell de mentira, para probar lo que pasa en equipos donde falla o está bloqueado. */
function fakeShell(body: string): string {
  const path = join(mkdtempSync(join(tmpdir(), 'alforja-')), 'powershell')
  writeFileSync(path, `#!/bin/sh\n${body}\n`)
  chmodSync(path, 0o755)
  return path
}
const elapsed = async (action: Promise<void>) => {
  const start = Date.now()
  await action
  return Date.now() - start
}

test('continues when PowerShell is missing, blocked or closes by itself', async () => {
  await prepareQueryIndex({ command: '/no/existe/powershell' })
  const blocked = fakeShell('exit 0')
  chmodSync(blocked, 0o644)
  await prepareQueryIndex({ command: blocked })
  await prepareQueryIndex({ command: fakeShell('exit 1') })
})

test('gives up on a shell that never answers', async () => {
  const time = await elapsed(prepareQueryIndex({ command: fakeShell('exec sleep 30'), maxMs: 300 }))
  assert.ok(time < 5_000, `tardó ${time} ms`)
})

test('an index that was already good does not wait for the shell to close', async () => {
  const time = await elapsed(prepareQueryIndex({ command: fakeShell('echo listo; exec sleep 3') }))
  assert.ok(time < 2_500, `tardó ${time} ms`)
})

test('a new index waits until it is saved', async () => {
  const command = fakeShell('sleep 0.3; echo listo; exec sleep 0.5')
  const time = await elapsed(prepareQueryIndex({ command, quickMs: 100 }))
  assert.ok(time >= 750, `tardó ${time} ms`)
})
