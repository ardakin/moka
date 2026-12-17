import { test } from 'node:test'
import assert from 'node:assert/strict'
import { load } from './moka-module.mjs'

const s = await load('saveimport')

test('save_times_read_in_the_launcher_language', () => {
  const at = Date.UTC(2026, 11, 16, 20, 5) / 1000
  assert.match(s.savedAt(at, 'en'), /2026/)
  assert.equal(s.savedAt(0, 'en'), '—')
})

test('the_import_summary_counts_what_changes', () => {
  const p = { source: 'X', slots: 3, newest: 10, current_slots: 2, current_newest: 20, older: true, replaced: ['a/b/SARC0000'], kept: 1 }
  assert.deepEqual(s.importCounts(p), { incoming: 3, replaced: 1, added: 2, kept: 1 })
})
