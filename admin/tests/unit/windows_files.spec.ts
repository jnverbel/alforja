import * as assert from 'node:assert/strict'
import { test } from 'node:test'

import { isBusyError, retryWhileBusy } from '../../app/utils/windows_files.js'

const busy = () => Object.assign(new Error('en uso'), { code: 'EBUSY' })

test('only Windows treats a file in use as temporary', () => {
  assert.equal(isBusyError(busy(), 'win32'), true)
  assert.equal(isBusyError(busy(), 'darwin'), false)
  assert.equal(isBusyError(Object.assign(new Error(), { code: 'ENOENT' }), 'win32'), false)
})

test('retries until the file is released, then gives up with the original error', async () => {
  const options = { attempts: 3, waitMs: 1, platform: 'win32' as const }
  let calls = 0
  const result = await retryWhileBusy(async () => {
    if (++calls < 3) throw busy()
    return 'listo'
  }, options)
  assert.deepEqual([result, calls], ['listo', 3])

  calls = 0
  await assert.rejects(
    retryWhileBusy(async () => {
      calls++
      throw busy()
    }, options),
    { code: 'EBUSY' }
  )
  assert.equal(calls, 3)
})

test('does not retry elsewhere', async () => {
  let calls = 0
  await assert.rejects(
    retryWhileBusy(
      async () => {
        calls++
        throw busy()
      },
      { platform: 'linux' }
    )
  )
  assert.equal(calls, 1)
})
