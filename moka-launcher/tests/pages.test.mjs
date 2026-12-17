import assert from 'node:assert/strict'
import test from 'node:test'
import { load, schema } from './moka-module.mjs'

const m = await load('model')
const id = e => `${e.file}:${e.key}`
const find = (file, key) => schema.find(e => e.file === file && e.key === key)

test('every_schema_key_on_one_page', () => {
  const seen = new Map()
  for (const page of m.PAGES) {
    for (const group of m.rowsFor(schema, page.id)) {
      for (const e of group.entries) seen.set(id(e), (seen.get(id(e)) ?? 0) + 1)
    }
  }
  for (const e of schema) assert.equal(seen.get(id(e)), 1, id(e))
  assert.equal(seen.size, schema.length)
})

test('live_badge_for_live_keys', () => {
  assert.deepEqual(m.badges(find('settings', 'frame_rate')), ['live'])
  assert.deepEqual(m.badges(find('options', 'aniso_16')), [])
  for (const e of schema) assert.equal(m.badges(e).includes('live'), e.live, id(e))
})

test('search_finds_reflex2', () => {
  const ids = q => m.search(schema, q, 'tr').map(id)
  assert.ok(ids('reflex2').includes('options:reflex2'))
  assert.ok(ids('kare kaydırma').includes('options:reflex2'))
  assert.ok(ids('FRAME WARP').includes('options:reflex2'))
  assert.deepEqual(m.search(schema, '   ', 'tr'), [])
})

test('help_uses_tr_when_locale_tr', () => {
  const reflex2 = find('options', 'reflex2')
  assert.equal(m.helpFor(reflex2, 'tr'), reflex2.help.tr)
  assert.equal(m.helpFor(reflex2, 'en'), 'off, native or ngx')
  const frame = find('settings', 'frame_rate')
  assert.equal(m.labelFor(frame, 'en'), 'Frame-rate cap')
  assert.equal(m.helpFor(frame, 'en'), 'Frames a second the title aims for: the frame interval it asks for and the least step of its game clock.')
})

test('nvidia_group_and_memory_mode_on_vram', () => {
  const nvidia = m.rowsFor(schema, 'graphics').find(g => g.id === 'nvidia')
  for (const key of ['reflex2', 'nv_smooth_motion', 'mfg_unlocker']) {
    assert.ok(nvidia.entries.some(e => e.key === key), key)
  }
  assert.ok(m.rowsFor(schema, 'vram').flatMap(g => g.entries).some(e => e.key === 'low_memory'))
})

test('controls_follow_values_range_and_pattern', () => {
  assert.deepEqual(m.controlFor(find('options', 'reflex2')), { kind: 'select', options: ['off', 'native', 'ngx', 'on'] })
  assert.deepEqual(m.controlFor(find('settings', 'gamma')), { kind: 'number', min: 0, max: 30 })
  assert.equal(m.controlFor(find('options', 'card_budget')).kind, 'text')
  assert.equal(m.valid(find('options', 'card_budget'), '7000'), true)
  assert.equal(m.valid(find('options', 'card_budget'), 'lots'), false)
  assert.equal(m.valid(find('settings', 'gamma'), '31'), false)
  assert.equal(m.valid(find('settings', 'gamma'), 'default'), true)
})
