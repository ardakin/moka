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

test('vram_summary_says_if_it_fits', () => {
  const fits = m.vramSummary({ vram_max_mb: 6348, budget_mb: 6939, fits: true, fps_avg: 30.49, fps_low: 28.7, last_error: null }, 'tr')
  assert.equal(fits.tone, 'ok')
  assert.match(fits.text, /6348 MB/)
  assert.match(fits.text, /6939 MB/)
  assert.match(fits.text, /%91/)
  assert.match(fits.detail, /30\.5 FPS/)
  const over = m.vramSummary({ vram_max_mb: 7200, budget_mb: 6939, fits: false, fps_avg: null, fps_low: null, last_error: null }, 'en')
  assert.equal(over.tone, 'warn')
  assert.match(over.text, /over/)
  assert.equal(m.vramSummary(null, 'tr').tone, 'none')
})

test('long_number_lists_become_number_inputs', () => {
  const contrast = find('settings', 'hdr_contrast')
  assert.deepEqual(m.controlFor(contrast), { kind: 'number', min: 0, max: 4, step: 0.01, decimals: 2 })
  assert.equal(m.normalize(contrast, '1.5'), '1.50')
  assert.equal(m.normalize(contrast, ' 2 '), '2.00')
  assert.equal(m.normalize(contrast, 'default'), 'default')
  assert.equal(m.valid(contrast, '1.50'), true)
  assert.equal(m.valid(contrast, '4.50'), false)
  assert.equal(m.valid(contrast, 'default'), true)
  // short lists stay a select, plain ranges keep their shape
  assert.equal(m.controlFor(find('options', 'reflex2')).kind, 'select')
  assert.deepEqual(m.controlFor(find('settings', 'gamma')), { kind: 'number', min: 0, max: 30 })
  assert.equal(m.normalize(find('settings', 'gamma'), '1.5'), '1.5')
  // no select in the whole schema is longer than 40 entries
  const longest = Math.max(...schema.map(e => { const c = m.controlFor(e); return c.kind === 'select' ? c.options.length : 0 }))
  assert.ok(longest <= 40, `longest select has ${longest} options`)
})

test('number_lists_with_a_word_or_uneven_steps', () => {
  const peak = find('settings', 'hdr_peak_nits')
  const c = m.controlFor(peak)
  assert.equal(c.kind, 'number')
  assert.deepEqual(c.words, ['display'])
  assert.equal(m.valid(peak, 'display'), true)
  assert.equal(m.normalize(peak, 'display'), 'display')
  assert.equal(m.valid(peak, '1000'), true)
  assert.equal(m.valid(peak, '1001'), false)
  const clip = m.controlFor(find('settings', 'hdr_white_clip'))
  assert.equal(clip.kind, 'number')
  assert.equal(clip.step, undefined)
})
