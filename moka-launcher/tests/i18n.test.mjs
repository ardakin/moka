import assert from 'node:assert/strict'
import test from 'node:test'
import { load, schema } from './moka-module.mjs'

const i = await load('i18n')
const m = await load('model')
const en = (await load('locales/en')).default

const VODKA_LANGS = ['en', 'ar', 'zh-CN', 'zh-TW', 'es', 'pt-BR', 'fr', 'de', 'ru', 'it', 'pl', 'tr', 'ja', 'ko']

test('every_vodka_language_is_offered', () => {
  assert.deepEqual(i.LANGS.map(l => l.id).sort(), [...VODKA_LANGS].sort())
  for (const l of i.LANGS) assert.ok(l.name.length > 1, l.id)
})

test('every_catalog_has_every_key_and_keeps_placeholders', () => {
  const keys = Object.keys(en).sort()
  for (const lang of VODKA_LANGS) {
    const cat = i.catalog(lang)
    assert.deepEqual(Object.keys(cat).sort(), keys, lang)
    for (const key of keys) {
      assert.ok(cat[key].trim(), `${lang} ${key} empty`)
      const marks = s => (s.match(/\{\d\}/g) ?? []).sort()
      assert.deepEqual(marks(cat[key]), marks(en[key]), `${lang} ${key} placeholders`)
    }
  }
})

test('non_english_catalogs_are_translated', () => {
  // Some words are the same everywhere (VRAM, NVIDIA, HDR...), but most lines must differ.
  for (const lang of VODKA_LANGS.filter(l => l !== 'en')) {
    const cat = i.catalog(lang)
    const same = Object.keys(en).filter(k => cat[k] === en[k]).length
    assert.ok(same < Object.keys(en).length * 0.35, `${lang}: ${same} lines identical to English`)
  }
})

test('t_fills_placeholders', () => {
  assert.equal(i.t('en', 'presetTrying', 'Ultra'), 'You are trying the "Ultra" preset. Your Custom settings are unchanged.')
  assert.equal(i.t('tr', 'sessionFit', '6000 MB / 6800 MB', 88), 'Son oturum sığdı: en çok 6000 MB / 6800 MB (%88).')
})

test('system_language_maps_like_vodka', () => {
  assert.equal(i.systemLang(['tr-TR']), 'tr')
  assert.equal(i.systemLang(['de-AT']), 'de')
  assert.equal(i.systemLang(['pt-PT']), 'pt-BR')
  assert.equal(i.systemLang(['zh-HK']), 'zh-TW')
  assert.equal(i.systemLang(['zh-SG']), 'zh-CN')
  assert.equal(i.systemLang(['xx', 'ja-JP']), 'ja')
  assert.equal(i.systemLang(['sv-SE']), 'en')
})

test('pick_lang_uses_stored_choice_or_system', () => {
  assert.equal(i.pickLang('ko', ['tr-TR']), 'ko')
  assert.equal(i.pickLang('auto', ['fr-FR']), 'fr')
  assert.equal(i.pickLang(null, ['ru-RU']), 'ru')
  assert.equal(i.pickLang('nope', ['it-IT']), 'it')
})

test('arabic_is_right_to_left', () => {
  assert.equal(i.dirOf('ar'), 'rtl')
  assert.equal(i.dirOf('de'), 'ltr')
})

test('value_lists_read_in_every_language', () => {
  const e = schema.find(x => x.file === 'options' && x.key === 'rt_experimental')
  assert.equal(e.help.en, 'off, on or default')
  assert.equal(m.helpFor(e, 'en'), 'off, on or default')
  assert.equal(m.helpFor(e, 'de'), 'off, on oder default')
  assert.equal(m.helpFor(e, 'fr'), 'off, on ou default')
  // A sentence, not a plain list, stays as written.
  const s = schema.find(x => x.file === 'options' && x.key === 'stream_budget')
  assert.equal(m.helpFor(s, 'de'), s.help.en)
})

test('labels_pages_and_groups_follow_the_language', () => {
  const fr = schema.find(x => x.file === 'options' && x.key === 'frame_rate')
  assert.equal(m.labelFor(fr, 'tr'), 'FPS sınırı')
  assert.equal(m.labelFor(fr, 'en'), 'Frame-rate cap')
  assert.notEqual(m.labelFor(fr, 'ja'), 'Frame-rate cap')
  assert.equal(m.pageName('graphics', 'de'), i.t('de', 'page.graphics'))
  const groups = m.rowsFor(schema, 'graphics', 'es')
  assert.equal(groups[0].title, i.t('es', `group.${groups[0].id}`))
})

test('search_finds_a_setting_by_its_label_in_the_current_language', () => {
  const label = i.t('de', 'label.texture_detail')
  const found = m.search(schema, label, 'de')
  assert.ok(found.some(e => e.key === 'texture_detail'), label)
})
