import assert from 'node:assert/strict'
import test from 'node:test'
import { load } from './moka-module.mjs'

const m = await load('model')
const presets = [{ id: 'series-s', title: 'Series S', note: '8-12 GB GPUs', values: { options: {}, settings: {} } }]
const store = active => ({ custom: { options: {}, settings: {} }, saved: { Benim: { options: {}, settings: {} } }, active })

test('custom_has_no_banner', () => {
  assert.equal(m.banner(store({ kind: 'custom' }), presets, 'tr'), null)
})

test('preset_banner_offers_back_copy_and_save_as', () => {
  const b = m.banner(store({ kind: 'preset', name: 'series-s' }), presets, 'tr')
  assert.match(b.text, /Series S/)
  assert.match(b.text, /Custom/)
  assert.deepEqual(b.actions, ['back', 'copy', 'saveAs'])
})

test('profile_list_puts_custom_first', () => {
  const list = m.profileChoices(store({ kind: 'custom' }), presets, 'tr')
  assert.deepEqual(list.map(c => c.value), ['custom', 'saved:Benim', 'preset:series-s'])
  assert.equal(list[0].selected, true)
})

test('needs_choice_outcome_asks', () => {
  assert.equal(m.mustChoose({ outcome: 'needsChoice' }), true)
  assert.equal(m.mustChoose({ outcome: 'applied' }), false)
  assert.equal(m.mustChoose({ outcome: null }), false)
})
