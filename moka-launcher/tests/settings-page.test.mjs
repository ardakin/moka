import { test } from 'node:test'
import assert from 'node:assert/strict'
import { load, schema } from './moka-module.mjs'

const m = await load('model')
const find = (file, key) => schema.find(e => e.file === file && e.key === key)

test('on_off_settings_become_a_switch', () => {
  assert.deepEqual(m.pickerFor(find('options', 'low_memory')), { kind: 'toggle' })
  assert.deepEqual(m.pickerFor(find('options', 'frame_warp')), { kind: 'toggle' })
})

test('on_off_with_default_keeps_default_as_a_segment', () => {
  const vsync = schema.find(e => e.key === 'vsync' && e.values?.includes('default'))
  assert.deepEqual(m.pickerFor(vsync), { kind: 'segment', options: vsync.values })
})

test('a_value_equal_to_the_default_is_not_a_change', () => {
  const e = find('options', 'reflex2')
  assert.equal(m.isChanged(e, null), false)
  assert.equal(m.isChanged(e, e.default), false)
  assert.equal(m.isChanged(e, 'ngx'), true)
})

test('a_few_short_choices_become_segment_buttons', () => {
  assert.deepEqual(m.pickerFor(find('options', 'reflex2')), { kind: 'segment', options: ['off', 'native', 'ngx', 'on'] })
})

test('long_or_many_choices_stay_a_dropdown', () => {
  assert.equal(m.pickerFor(find('settings', 'frame_generation')), null)
  assert.equal(m.pickerFor(find('settings', 'upscaler_mode')), null)
  assert.equal(m.pickerFor(find('settings', 'texture_detail')), null)
  assert.equal(m.pickerFor(find('settings', 'gamma')), null)
})

test('changed_counts_only_written_values_per_section', () => {
  const written = new Set(['options.reflex2', 'options.low_memory', 'settings.texture_detail'])
  const has = e => written.has(`${e.file}.${e.key}`)
  const counts = Object.fromEntries(m.PAGES.map(p => [p.id, m.changedCount(schema, p.id, has)]))
  const where = key => m.PAGES.find(p => m.rowsFor(schema, p.id).some(g => g.entries.some(e => e.key === key))).id
  const expected = {}
  for (const key of ['reflex2', 'low_memory', 'texture_detail']) expected[where(key)] = (expected[where(key)] ?? 0) + 1
  for (const p of m.PAGES) assert.equal(counts[p.id], expected[p.id] ?? 0, p.id)
})
