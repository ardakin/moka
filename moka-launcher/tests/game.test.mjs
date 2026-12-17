import { test } from 'node:test'
import assert from 'node:assert/strict'
import { load } from './moka-module.mjs'

const g = await load('game')

test('exit_codes_read_as_windows_shows_them', () => {
  assert.equal(g.hexCode(0xc0000005), '0xC0000005')
  assert.equal(g.hexCode(1), '0x00000001')
})

test('the_report_names_the_code_module_and_last_error', () => {
  const crash = { id: 'frameGen', code: 0xc0000005, module: 'sl.interposer.dll', error: 'ERR x', likely: true, steps: [], run: 9 }
  const text = g.crashReport(crash, 'The crash occurred in frame generation.')
  assert.match(text, /0xC0000005/)
  assert.match(text, /sl\.interposer\.dll/)
  assert.match(text, /ERR x/)
  assert.match(text, /frame generation/)
})

test('a_dismissed_run_stays_dismissed_until_the_next_one', () => {
  const crash = { run: 5 }
  assert.equal(g.showCrash(crash, 5), false)
  assert.equal(g.showCrash(crash, 4), true)
  assert.equal(g.showCrash(null, 0), false)
})
