import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { load } from './moka-module.mjs'

const t = await load('theme')
const css = readFileSync(new URL('../src/theme.css', import.meta.url), 'utf8')

// The colours a theme block in theme.css sets, keyed by token name.
function block(id) {
  const match = css.match(new RegExp(`\\[data-theme="${id}"\\][^{]*\\{([^}]*)\\}`))
  if (!match) return null
  return Object.fromEntries([...match[1].matchAll(/--([\w-]+):\s*([^;]+);/g)].map(m => [m[1], m[2].trim()]))
}

const TOKENS = ['bg', 'bg-elevated', 'surface', 'surface-hover', 'border', 'border-strong', 'fg', 'fg-muted', 'fg-subtle', 'accent', 'accent-fg', 'ok', 'warn', 'danger']

test('every_theme_has_a_full_css_block', () => {
  assert.ok(t.THEMES.length >= 6)
  for (const theme of t.THEMES) {
    const colours = block(theme.id)
    assert.ok(colours, theme.id)
    for (const token of TOKENS) assert.match(colours[token] ?? '', /^#[0-9a-f]{6}$/, `${theme.id} --${token}`)
  }
})

test('theme_swatches_match_the_css', () => {
  for (const theme of t.THEMES) {
    const colours = block(theme.id)
    assert.deepEqual(theme.swatch, [colours.bg, colours.surface, colours.accent], theme.id)
  }
})

test('theme_names_in_both_languages', () => {
  const ids = new Set()
  for (const theme of t.THEMES) {
    assert.ok(theme.tr && theme.en, theme.id)
    assert.ok(!ids.has(theme.id), theme.id)
    ids.add(theme.id)
  }
})

test('default_theme_is_moka', () => {
  assert.equal(t.DEFAULT_THEME, 'moka')
  assert.ok(t.THEMES.some(x => x.id === 'moka'))
})

test('pick_theme_falls_back_to_default', () => {
  assert.equal(t.pickTheme('latte'), 'latte')
  assert.equal(t.pickTheme(null), 'moka')
  assert.equal(t.pickTheme('nope'), 'moka')
})

test('pick_scale_only_takes_known_steps', () => {
  assert.deepEqual(t.SCALES, [0.9, 1, 1.15, 1.3])
  assert.equal(t.pickScale('1.15'), 1.15)
  assert.equal(t.pickScale(null), 1)
  assert.equal(t.pickScale('2'), 1)
  assert.equal(t.pickScale('abc'), 1)
})

test('light_themes_say_so', () => {
  for (const theme of t.THEMES) {
    const scheme = css.match(new RegExp(`\\[data-theme="${theme.id}"\\][^{]*\\{[^}]*color-scheme:\\s*(\\w+)`))?.[1]
    assert.equal(theme.scheme, scheme, theme.id)
  }
})

test('overlay_theme_names_the_theme_and_its_colours_for_the_game', () => {
  const { overlayTheme } = t
  const css = { '--bg': ' #0F0E13', '--accent': '#ff5fa2 ', '--fg-muted': 'rgb(1, 2, 3)', '--accent-fg': '#1a0610' }
  assert.equal(overlayTheme('moka', name => css[name] ?? ''), 'moka;bg=#0f0e13;accent=#ff5fa2;accent_fg=#1a0610')
})
