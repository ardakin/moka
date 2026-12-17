import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { buildSchema, parseSpec, parseTemplate } from '../scripts/gen-schema.mjs'

const read = rel => readFileSync(new URL(rel, import.meta.url), 'utf8')
const realSpec = () => parseSpec(read('../../packaging/frontier-launcher/bin/launch.ps1'))
const realTemplate = () => parseTemplate(read('../../packaging/frontier-launcher/bin/settings-template.ini'))

test('parses_spec: reflex2 defaults to off and accepts ngx', () => {
  const reflex2 = realSpec().find(e => e.key === 'reflex2')
  assert.equal(reflex2.default, 'off')
  assert.match('ngx', new RegExp(reflex2.pattern))
  assert.equal(reflex2.file, 'options')
})

test('count: at least 150 options entries', () => {
  assert.ok(realSpec().length >= 150, `got ${realSpec().length}`)
})

test('settings_sections: upscaler_mode is in section picture with its values', () => {
  const mode = realTemplate().find(e => e.key === 'upscaler_mode')
  assert.equal(mode.section, 'picture')
  assert.equal(mode.file, 'settings')
  assert.ok(mode.values.includes('quality'))
})

test('live: "Takes effect at once" marks a setting live, "next starts" does not', () => {
  const t = parseTemplate(read('fixtures/template-mini.ini'))
  assert.equal(t.find(e => e.key === 'frame_rate').live, true)
  assert.equal(t.find(e => e.key === 'overlay_style').live, false)
  assert.equal(t.find(e => e.key === 'upscaler_mode').section, 'layer')
  assert.equal(t.find(e => e.key === 'frame_rate').help.en, 'Frame-rate cap. Frames a second the title aims for.')
})

test('overrides_apply: page and TR help from overrides win', () => {
  const schema = buildSchema(parseSpec(read('fixtures/spec-mini.ps1')), parseTemplate(read('fixtures/template-mini.ini')), {
    reflex2: { page: 'graphics', help: { tr: 'Reflex 2 kare kaydırma' } },
  })
  const reflex2 = schema.find(e => e.key === 'reflex2')
  assert.equal(reflex2.page, 'graphics')
  assert.equal(reflex2.help.tr, 'Reflex 2 kare kaydırma')
  assert.equal(reflex2.help.en, 'off, native or ngx')
})

test('new_spec_key_lands_on_advanced', () => {
  const schema = buildSchema(parseSpec(read('fixtures/spec-mini.ps1')), [], {})
  const zz = schema.find(e => e.key === 'zz_test')
  assert.equal(zz.page, 'advanced')
  assert.equal(zz.live, false)
  assert.equal(zz.default, '7')
})

test('decimal_values: lod_scale keeps 1.5 and gamma keeps its 0 to 30 range', () => {
  const t = realTemplate()
  assert.deepEqual(t.find(e => e.key === 'lod_scale').values, ['default', '0.25', '0.5', '0.75', '1', '1.5', '2', '4'])
  const gamma = t.find(e => e.key === 'gamma')
  assert.equal(gamma.values, null)
  assert.deepEqual(gamma.range, [0, 30])
})

test('free_text: pipeline_cache_dir takes any path, so it has no value list', () => {
  assert.equal(realTemplate().find(e => e.key === 'pipeline_cache_dir').values, null)
})
