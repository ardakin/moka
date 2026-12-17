import { test } from 'node:test'
import assert from 'node:assert/strict'
import { load } from './moka-module.mjs'

const { icons, NAV_ICONS } = await load('icons')
const { PAGES } = await load('model')

test('every_sidebar_page_has_an_icon', () => {
  for (const id of ['play', 'settings', ...PAGES.map(p => p.id), 'keys', 'pc', 'mods', 'saves', 'log', 'look']) {
    assert.ok(NAV_ICONS[id], `no icon for ${id}`)
    assert.ok(icons[NAV_ICONS[id]], `icon ${NAV_ICONS[id]} missing`)
  }
})

test('icons_are_inline_svgs_that_follow_the_text_colour', () => {
  for (const [name, svg] of Object.entries(icons)) {
    assert.match(svg, /^<svg class="moka-icon" viewBox="0 0 16 16"/, name)
    assert.match(svg, /currentColor/, name)
    assert.match(svg, /aria-hidden="true"/, name)
    assert.doesNotMatch(svg, /#[0-9a-f]{3,6}\b/i, `${name} has a fixed colour`)
  }
})
