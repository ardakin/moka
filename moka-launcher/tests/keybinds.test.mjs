import { test } from 'node:test'
import assert from 'node:assert/strict'
import { load } from './moka-module.mjs'

const k = await load('keybinds')
const row = key => k.ROWS.find(r => r.key === key)

test('a_value_shows_its_keys_without_none_or_its_context', () => {
  assert.deepEqual(k.plainKeys('none, W'), ['W'])
  assert.deepEqual(k.plainKeys('WheelDown @ INPUT_JUMP'), ['WheelDown'])
  assert.deepEqual(k.plainKeys('Space, Enter'), ['Space', 'Enter'])
  assert.deepEqual(k.plainKeys(undefined), [])
})

test('rows_read_their_first_line', () => {
  const values = { rt: 'Mouse1', 'input_veh_accelerate': 'none, W', 'axis input_veh_fly_pitch_ud': 'Num5, Num8' }
  assert.deepEqual(k.rowKeys(values, row('RT')), ['Mouse1'])
  assert.deepEqual(k.rowKeys(values, row('INPUT_VEH_ACCELERATE')), ['W'])
  assert.deepEqual(k.rowKeys(values, row('Axis INPUT_VEH_FLY_PITCH_UD')), ['Num5', 'Num8'])
})

test('action_rows_write_every_line_as_lmb_does', () => {
  assert.deepEqual(k.rowLines(row('RT'), ['Mouse1', 'F']), [['RT', 'Mouse1, F']])
  assert.deepEqual(k.rowLines(row('INPUT_SELECT_NEXT_WEAPON'), ['WheelDown']), [
    ['INPUT_SELECT_NEXT_WEAPON', 'WheelDown @ INPUT_JUMP'],
    ['INPUT_HUD_QUICK_SELECT_NEXT_ITEM', 'WheelDown'],
  ])
  assert.deepEqual(k.rowLines(row('INPUT_VEH_BRAKE'), ['S'])[0], ['INPUT_VEH_BRAKE', 'none, S'])
  assert.deepEqual(k.rowLines(row('Axis INPUT_VEH_FLY_ROLL_LR'), ['Num6', 'Num4'])[3], ['Axis INPUT_VEH_PLANE_ROLL_LR', 'Num6, Num4'])
  assert.deepEqual(k.rowLines(row('INPUT_DIVE'), []), [['INPUT_DIVE', '']])
})

test('keys_and_buttons_are_named_as_the_engine_reads_them', () => {
  assert.equal(k.keyToken({ code: 'KeyQ', keyCode: 81 }), 'Q')
  assert.equal(k.keyToken({ code: 'Digit4', keyCode: 52 }), '4')
  assert.equal(k.keyToken({ code: 'Numpad8', keyCode: 104 }), 'Num8')
  assert.equal(k.keyToken({ code: 'ShiftLeft', keyCode: 16 }), 'Shift')
  assert.equal(k.keyToken({ code: 'ArrowUp', keyCode: 38 }), 'Up')
  assert.equal(k.keyToken({ code: 'F5', keyCode: 116 }), 'F5')
  assert.equal(k.keyToken({ code: 'Comma', keyCode: 188 }), '0xBC')
  assert.equal(k.mouseToken(0), 'Mouse1')
  assert.equal(k.mouseToken(1), 'Mouse3')
  assert.equal(k.mouseToken(4), 'Mouse5')
})

test('a_key_on_two_controller_buttons_is_a_conflict', () => {
  const values = { a: 'Space', b: 'Ctrl', x: 'Space', 'input_reload': 'Space' }
  assert.deepEqual([...k.conflicts(values)].sort(), ['A', 'X'])
})

test('every_row_has_a_group', () => {
  for (const r of k.ROWS) assert.ok(k.GROUPS.includes(r.group), r.key)
})
