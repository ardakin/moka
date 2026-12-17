import { test } from 'node:test'
import assert from 'node:assert/strict'
import { load } from './moka-module.mjs'

const { estimateFit } = await load('fit')

// Arda's card: RTX 5060 Laptop, nvidia-smi says 8151 MiB.
const values = map => (file, key) => map[`${file}.${key}`] ?? 'default'

test('base_follows_lmbs_console_pick_by_vram', () => {
  const small = estimateFit(values({}), 8151, null)
  assert.equal(small.segments[0].id, 'series-s')
  assert.equal(small.segments[0].gb, 5.4)
  const big = estimateFit(values({}), 12282, null)
  assert.equal(big.segments[0].id, 'series-x')
  assert.equal(big.segments[0].gb, 5.7)
})

test('arda_good_settings_add_up_like_vodka', () => {
  const fit = estimateFit(values({
    'settings.upscaler': 'dlss', 'settings.upscaler_mode': 'quality',
    'settings.frame_generation': '3x', 'options.reflex2': 'ngx',
  }), 8151, null)
  assert.deepEqual(fit.segments.map(s => [s.id, s.gb]),
    [['series-s', 5.4], ['frame_generation', 0.6], ['frame_warp', 0.25], ['upscaler_mode', 0.15]])
  assert.equal(fit.estimated_gb, 6.4)
  // No session yet: 88% of the card, as VODKA does.
  assert.equal(fit.budget_gb, 7)
  assert.equal(fit.verdict, 'fits')
  assert.equal(fit.headroom_gb, 0.6)
})

test('within_055_gb_of_the_budget_is_tight', () => {
  const fit = estimateFit(values({ 'settings.upscaler_mode': 'ultra quality', 'settings.frame_generation': '3x', 'options.reflex2': 'ngx' }), 8151, null)
  assert.equal(fit.estimated_gb, 6.55)
  assert.equal(fit.verdict, 'tight')
})

test('the_last_sessions_real_budget_wins_over_the_guess', () => {
  const fit = estimateFit(values({}), 8151, 7131)
  assert.equal(fit.budget_gb, 6.96)
  assert.equal(fit.verdict, 'fits')
})

test('native_resolution_and_ray_reconstruction_go_over', () => {
  const fit = estimateFit(values({
    'settings.resolution': '2560x1440', 'settings.upscaler': 'dlss-rr', 'settings.upscaler_mode': 'native',
    'settings.frame_generation': '4x',
  }), 8151, 7131)
  assert.deepEqual(fit.segments.map(s => s.id),
    ['series-s', 'resolution', 'ray_reconstruction', 'frame_generation', 'upscaler_mode'])
  assert.equal(fit.verdict, 'over')
})

test('no_dlss_costs_without_an_nvidia_card_or_with_another_upscaler', () => {
  const fsr = estimateFit(values({ 'settings.upscaler': 'fsr', 'settings.upscaler_mode': 'native', 'options.reflex2': 'ngx' }), 8151, null)
  assert.deepEqual(fsr.segments.map(s => s.id), ['series-s'])
})

test('nothing_to_show_without_the_cards_memory', () => {
  assert.equal(estimateFit(values({}), null, null), null)
})
