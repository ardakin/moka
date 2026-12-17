import { test } from 'node:test'
import assert from 'node:assert/strict'
import { load } from './moka-module.mjs'

const s = await load('system')

test('the_sidebar_badge_counts_failing_checks_and_damaged_runtimes', () => {
  const checks = [{ id: 'gpu', ok: true }, { id: 'hags', ok: false }, { id: 'reflex2', ok: false }]
  const runtimes = [{ id: 'dlss', status: 'verified' }, { id: 'sdl3', status: 'changed' }, { id: 'fsr', status: 'missing' }]
  assert.equal(s.problemCount(checks, runtimes), 4)
  assert.equal(s.problemCount([], []), 0)
})

test('memory_is_shown_in_gb', () => {
  assert.equal(s.gib(8151, 'en'), '8 GB')
  assert.equal(s.gib(31900, 'en'), '31.2 GB')
  assert.equal(s.gib(null, 'en'), '—')
})

test('mods_are_grouped_by_folder_in_order', () => {
  const mods = [
    { name: 'b.asi', folder: 'C:/M/mods', enabled: true },
    { name: 'a.dll', folder: 'C:/L/larp/mods', enabled: false },
    { name: 'c.dll', folder: 'C:/M/mods', enabled: true },
  ]
  const groups = s.modGroups(['C:/M/mods', 'C:/M/bin/mods', 'C:/L/larp/mods'], mods)
  assert.deepEqual(groups.map(g => [g.folder, g.mods.map(m => m.name)]), [
    ['C:/M/mods', ['b.asi', 'c.dll']],
    ['C:/M/bin/mods', []],
    ['C:/L/larp/mods', ['a.dll']],
  ])
})
