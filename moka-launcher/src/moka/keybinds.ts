// SPDX-License-Identifier: GPL-3.0-or-later
// The Keybinds page's rows: bindings.ini's mouse and keyboard keys, after LMB's Controls tab
// (packaging/frontier-launcher/bin/launcher.ps1, $rows). Pad rows bind keys to a controller button,
// which the game then reads natively for everything that button does. Action rows bind keys to the
// game's actions by name: "none:" first takes the button's keys off the action, "axis:" is a stick
// axis (plus key, then minus key), "@X" a mapping the game lacks, made in action X's context.

export const GROUPS = ['pad', 'foot', 'vehicle', 'air', 'bike', 'swim', 'menu'] as const
export type Group = (typeof GROUPS)[number]

export interface Row {
  /** Its key in bindings.ini. */
  key: string
  /** What the page calls it (a pad row: the button). */
  name: string
  group: Group
  /** Action rows: the lines it writes. Pad rows have none (one line, their own key). */
  specs?: string[]
}

const pad = (key: string, name: string): Row => ({ key, name, group: 'pad' })
const act = (key: string, group: Group, ...specs: string[]): Row => ({ key, name: key, group, specs })

export const ROWS: Row[] = [
  pad('MoveUp', 'LS ↑'), pad('MoveDown', 'LS ↓'), pad('MoveLeft', 'LS ←'), pad('MoveRight', 'LS →'),
  pad('LookUp', 'RS ↑'), pad('LookDown', 'RS ↓'), pad('LookLeft', 'RS ←'), pad('LookRight', 'RS →'),
  pad('RT', 'RT'), pad('LT', 'LT'), pad('RB', 'RB'), pad('LB', 'LB'),
  pad('A', 'A'), pad('B', 'B'), pad('X', 'X'), pad('Y', 'Y'),
  pad('LS', 'LS'), pad('RS', 'RS'), pad('View', 'View'), pad('Menu', 'Menu'),
  pad('DpadUp', 'D-pad ↑'), pad('DpadDown', 'D-pad ↓'), pad('DpadLeft', 'D-pad ←'), pad('DpadRight', 'D-pad →'),
  act('INPUT_RELOAD', 'foot', 'INPUT_RELOAD'),
  act('INPUT_SWITCH_SHOULDER', 'foot', 'INPUT_SWITCH_SHOULDER'),
  act('INPUT_QUICK_THROW_AIM', 'foot', 'INPUT_QUICK_THROW_AIM'),
  act('INPUT_DETONATE', 'foot', 'INPUT_DETONATE'),
  act('INPUT_NEXT_CAMERA', 'foot', 'INPUT_NEXT_CAMERA', 'INPUT_SWITCH_CAMERA'),
  act('INPUT_SELECT_NEXT_WEAPON', 'foot', 'INPUT_SELECT_NEXT_WEAPON@INPUT_JUMP', 'INPUT_HUD_QUICK_SELECT_NEXT_ITEM'),
  act('INPUT_SELECT_PREV_WEAPON', 'foot', 'INPUT_SELECT_PREV_WEAPON@INPUT_JUMP', 'INPUT_HUD_QUICK_SELECT_PREV_ITEM'),
  act('INPUT_SNIPER_ZOOM_IN_SECONDARY', 'foot', 'INPUT_SNIPER_ZOOM_IN_SECONDARY', 'INPUT_SNIPER_ZOOM_IN_ONLY'),
  act('INPUT_SNIPER_ZOOM_OUT_SECONDARY', 'foot', 'INPUT_SNIPER_ZOOM_OUT_SECONDARY', 'INPUT_SNIPER_ZOOM_OUT_ONLY'),
  act('INPUT_VEH_ACCELERATE', 'vehicle', 'none:INPUT_VEH_ACCELERATE', 'none:INPUT_VEH_CAR_ACCELERATE', 'none:INPUT_VEH_BOAT_ACCELERATE', 'none:INPUT_VEH_OAR_DRIVEN_BOAT_ACCELERATE', 'none:INPUT_VEH_UNDOCK_FROM_ACCELERATE'),
  act('INPUT_VEH_BRAKE', 'vehicle', 'none:INPUT_VEH_BRAKE', 'none:INPUT_VEH_CAR_BRAKE', 'none:INPUT_VEH_BOAT_BRAKE', 'none:INPUT_VEH_UNDOCK_FROM_REVERSE'),
  act('INPUT_VEH_HANDBRAKE', 'vehicle', 'INPUT_VEH_HANDBRAKE'),
  act('INPUT_VEH_ATTACK', 'vehicle', 'none:INPUT_VEH_ATTACK', 'none:INPUT_VEH_CAR_ATTACK', 'none:INPUT_VEH_FLY_ATTACK', 'none:INPUT_VEH_PLANE_ATTACK'),
  act('INPUT_VEH_AIM', 'vehicle', 'INPUT_VEH_AIM', 'none:INPUT_VEH_CAR_AIM', 'none:INPUT_VEH_BOAT_AIM', 'INPUT_VEH_PLANE_AIM'),
  act('INPUT_VEH_HEADLIGHT_NEXT', 'vehicle', 'INPUT_VEH_HEADLIGHT_NEXT'),
  act('INPUT_VEH_PREV_RADIO', 'vehicle', 'INPUT_VEH_PREV_RADIO'),
  act('INPUT_VEH_NEXT_RADIO', 'vehicle', 'INPUT_VEH_NEXT_RADIO'),
  act('INPUT_VEH_FLY_THROTTLE_UP', 'air', 'none:INPUT_VEH_FLY_THROTTLE_UP', 'none:INPUT_VEH_PLANE_THROTTLE_UP'),
  act('INPUT_VEH_FLY_THROTTLE_DOWN', 'air', 'none:INPUT_VEH_FLY_THROTTLE_DOWN', 'none:INPUT_VEH_PLANE_THROTTLE_DOWN'),
  act('INPUT_VEH_FLY_YAW_LEFT', 'air', 'none:INPUT_VEH_FLY_YAW_LEFT', 'none:INPUT_VEH_PLANE_YAW_LEFT'),
  act('INPUT_VEH_FLY_YAW_RIGHT', 'air', 'none:INPUT_VEH_FLY_YAW_RIGHT', 'none:INPUT_VEH_PLANE_YAW_RIGHT'),
  act('Axis INPUT_VEH_FLY_PITCH_UD', 'air', 'axis:INPUT_VEH_FLY_PITCH_UD', 'axis:INPUT_VEH_FLY_PITCH_UP_ONLY', 'axis:INPUT_VEH_FLY_PITCH_DOWN_ONLY', 'axis:INPUT_VEH_PLANE_PITCH_UD', 'axis:INPUT_VEH_PLANE_PITCH_UP_ONLY', 'axis:INPUT_VEH_PLANE_PITCH_DOWN_ONLY'),
  act('Axis INPUT_VEH_FLY_ROLL_LR', 'air', 'axis:INPUT_VEH_FLY_ROLL_LR', 'axis:INPUT_VEH_FLY_ROLL_LEFT_ONLY', 'axis:INPUT_VEH_FLY_ROLL_RIGHT_ONLY', 'axis:INPUT_VEH_PLANE_ROLL_LR', 'axis:INPUT_VEH_PLANE_ROLL_LEFT_ONLY', 'axis:INPUT_VEH_PLANE_ROLL_RIGHT_ONLY'),
  act('INPUT_VEH_PUSHBIKE_PEDAL', 'bike', 'INPUT_VEH_PUSHBIKE_PEDAL@INPUT_VEH_PUSHBIKE_FRONT_BRAKE', 'none:INPUT_VEH_PUSHBIKE_PEDAL_ALT'),
  act('INPUT_VEH_PUSHBIKE_FRONT_BRAKE', 'bike', 'none:INPUT_VEH_PUSHBIKE_FRONT_BRAKE'),
  act('INPUT_VEH_PUSHBIKE_SPRINT', 'bike', 'INPUT_VEH_PUSHBIKE_SPRINT@INPUT_VEH_PUSHBIKE_FRONT_BRAKE', 'none:INPUT_VEH_PUSHBIKE_SPRINT_ALT'),
  act('INPUT_VEH_PUSHBIKE_JUMP', 'bike', 'none:INPUT_VEH_PUSHBIKE_JUMP'),
  act('INPUT_VEH_PUSHBIKE_BELL', 'bike', 'none:INPUT_VEH_PUSHBIKE_BELL'),
  act('INPUT_DIVE', 'swim', 'none:INPUT_DIVE'),
  act('INPUT_PARACHUTE_BRAKE_LEFT', 'swim', 'none:INPUT_PARACHUTE_BRAKE_LEFT'),
  act('INPUT_PARACHUTE_BRAKE_RIGHT', 'swim', 'none:INPUT_PARACHUTE_BRAKE_RIGHT'),
  act('INPUT_PARACHUTE_DETACH', 'swim', 'none:INPUT_PARACHUTE_DETACH'),
  act('INPUT_FRONTEND_ACCEPT', 'menu', 'INPUT_FRONTEND_ACCEPT', 'INPUT_CURSOR_ACCEPT'),
  act('INPUT_FRONTEND_CANCEL', 'menu', 'INPUT_FRONTEND_CANCEL', 'INPUT_CURSOR_CANCEL', 'INPUT_MAP_MENU_CANCEL'),
  act('INPUT_FRONTEND_UP', 'menu', 'INPUT_FRONTEND_UP'),
  act('INPUT_FRONTEND_DOWN', 'menu', 'INPUT_FRONTEND_DOWN'),
]

/** The locale key of what a pad row does (the four stick rows share one). */
export function padDoes(row: Row): string {
  if (row.key.startsWith('Move')) return 'Move'
  if (row.key.startsWith('Look')) return 'Look'
  return row.key
}

/** A value as the page shows it: without "none" in front or "@ action" behind. */
export function plainKeys(value: string | undefined): string[] {
  if (!value) return []
  return value
    .replace(/@.*$/, '')
    .split(',')
    .map(k => k.trim())
    .filter(k => k && k.toLowerCase() !== 'none')
}

interface Line {
  key: string
  none: boolean
  anchor: string
}

function lines(row: Row): Line[] {
  if (!row.specs) return [{ key: row.key, none: false, anchor: '' }]
  return row.specs.map(spec => {
    const none = spec.startsWith('none:')
    const axis = spec.startsWith('axis:')
    const [name, anchor = ''] = spec.replace(/^(none|axis):/, '').split('@')
    return { key: axis ? `Axis ${name}` : name, none, anchor }
  })
}

/** The keys of a row: those of its first line (values keyed in lower case). */
export function rowKeys(values: Record<string, string>, row: Row): string[] {
  return plainKeys(values[lines(row)[0].key.toLowerCase()])
}

/** The (key, value) lines a row writes for `keys`; no keys empties them. */
export function rowLines(row: Row, keys: string[]): [string, string][] {
  return lines(row).map(l => [
    l.key,
    keys.length ? `${l.none ? 'none, ' : ''}${keys.join(', ')}${l.anchor ? ` @ ${l.anchor}` : ''}` : '',
  ])
}

const NAMED: Record<string, string> = {
  Space: 'Space', Enter: 'Enter', NumpadEnter: 'Enter', Escape: 'Esc', Tab: 'Tab', Backspace: 'Backspace',
  ShiftLeft: 'Shift', ShiftRight: 'Shift', ControlLeft: 'Ctrl', ControlRight: 'Ctrl', AltLeft: 'Alt', AltRight: 'Alt',
  ArrowUp: 'Up', ArrowDown: 'Down', ArrowLeft: 'Left', ArrowRight: 'Right', CapsLock: 'CapsLock',
  Insert: 'Insert', Delete: 'Delete', Home: 'Home', End: 'End', PageUp: 'PageUp', PageDown: 'PageDown',
}

/** A key press as bindings.ini names it (the engine's parse_vk); others by their virtual-key code. */
export function keyToken(e: { code: string; keyCode: number }): string {
  const m = /^(?:Key([A-Z])|Digit(\d)|Numpad(\d)|(F(?:[1-9]|1[0-2])))$/.exec(e.code)
  if (m) return m[1] ?? m[2] ?? (m[3] !== undefined ? `Num${m[3]}` : m[4])
  return NAMED[e.code] ?? `0x${(e.keyCode & 0xff).toString(16).toUpperCase().padStart(2, '0')}`
}

/** MouseEvent.button to Mouse1-5 (left, right, middle, back, forward). */
export function mouseToken(button: number): string {
  return ['Mouse1', 'Mouse3', 'Mouse2', 'Mouse4', 'Mouse5'][button] ?? 'Mouse1'
}

/** Pad rows that share a key: the game would press both buttons. */
export function conflicts(values: Record<string, string>): Set<string> {
  const owner = new Map<string, string[]>()
  for (const row of ROWS.filter(r => r.group === 'pad')) {
    for (const k of rowKeys(values, row)) owner.set(k.toLowerCase(), [...(owner.get(k.toLowerCase()) ?? []), row.key])
  }
  return new Set([...owner.values()].filter(rows => rows.length > 1).flat())
}
