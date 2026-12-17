// Moka: what the settings pages show, worked out from settings-schema.json.
// No DOM here, so the tests can load it on its own.

import { orList, t, type Key, type Lang } from './i18n'

export type { Lang }
export type PageId = 'graphics' | 'performance' | 'vram' | 'controls' | 'system' | 'advanced'

export interface Entry {
  key: string
  file: 'options' | 'settings'
  section?: string | null
  default: string
  pattern: string | null
  values: string[] | null
  range?: [number, number] | null
  page: PageId
  live: boolean
  help: { en: string; tr?: string }
}

export interface Group {
  id: string
  title: string
  entries: Entry[]
}

export type Control =
  | { kind: 'select'; options: string[] }
  | { kind: 'number'; min: number; max: number; step?: number; decimals?: number; words?: string[] }
  | { kind: 'text' }

export const PAGES: { id: PageId }[] = [
  { id: 'graphics' },
  { id: 'performance' },
  { id: 'vram' },
  { id: 'controls' },
  { id: 'system' },
  { id: 'advanced' },
]

export function pageName(page: PageId, lang: Lang): string {
  return t(lang, `page.${page}` as Key)
}

const GROUP_IDS = new Set(['picture', 'nvidia', 'hdr', 'main', 'options', 'settings:picture', 'settings:untested', 'settings:layer'])

const NVIDIA_KEYS = new Set(['reflex2', 'frame_warp', 'mfg_unlocker', 'dlss_preset', 'streamline'])

/** Settings with a name of their own in every catalog (label.<key>). */
const LABELLED = new Set([
  'reflex2', 'frame_warp', 'mfg_unlocker', 'nv_smooth_motion', 'nv_low_latency', 'nv_power', 'nv_vsync',
  'nv_shader_cache', 'dlss_preset', 'upscaler', 'upscaler_mode', 'upscaler_sharpening', 'frame_generation',
  'frame_generator', 'texture_detail', 'aniso_16', 'overlay_style', 'frame_rate', 'reflex', 'card_budget',
  'stream_budget', 'low_memory', 'vram_limit', 'resolution', 'weather_fix', 'hair_tile_shadows',
])
const lower = (text: string) => text.toLowerCase().replaceAll('ı', 'i').replaceAll('i̇', 'i')

/** "Frame-rate cap. Frames a second ..." splits into a title and the rest. */
function splitHelp(text: string): [string, string] {
  const at = text.search(/\.\s/)
  if (at < 0) return [text.replace(/\.$/, ''), '']
  return [text.slice(0, at), text.slice(at + 2).trim()]
}

function pretty(key: string) {
  const text = key.replaceAll('_', ' ')
  return text.charAt(0).toUpperCase() + text.slice(1)
}

export function labelFor(e: Entry, lang: Lang): string {
  if (LABELLED.has(e.key)) return t(lang, `label.${e.key}` as Key)
  return e.file === 'settings' && e.help.en ? splitHelp(e.help.en)[0] : pretty(e.key)
}

// "off, on or default": a plain list of values, which every language can say in its own words.
const PLAIN_LIST = /^[\w.+-]+(?:, [\w.+-]+)* or [\w.+-]+$/

export function helpFor(e: Entry, lang: Lang): string {
  if (lang === 'tr' && e.help.tr) return e.help.tr
  if (e.file === 'settings') return splitHelp(e.help.en)[1]
  if (lang !== 'en' && PLAIN_LIST.test(e.help.en)) return orList(lang, e.help.en.split(/, | or /))
  return e.help.en
}

export function badges(e: Entry): string[] {
  return e.live ? ['live'] : []
}

/** The page and group an entry is shown in: one place each. */
function placeOf(e: Entry): [PageId, string] {
  if (e.file === 'options' && (e.key.startsWith('nv_') || NVIDIA_KEYS.has(e.key))) return ['graphics', 'nvidia']
  if (e.page === 'advanced') return ['advanced', e.file === 'options' ? 'options' : `settings:${e.section}`]
  if (e.page === 'graphics') return ['graphics', e.key.startsWith('hdr') ? 'hdr' : 'picture']
  return [e.page, 'main']
}

export function rowsFor(schema: Entry[], page: PageId, lang: Lang = 'tr'): Group[] {
  const groups = new Map<string, Entry[]>()
  for (const e of schema) {
    const [p, group] = placeOf(e)
    if (p !== page) continue
    if (!groups.has(group)) groups.set(group, [])
    groups.get(group)!.push(e)
  }
  return [...groups].map(([id, entries]) => ({
    id,
    title: t(lang, `group.${GROUP_IDS.has(id) ? id : 'main'}` as Key),
    entries,
  }))
}

export function search(schema: Entry[], query: string, lang: Lang): Entry[] {
  const words = lower(query).split(/\s+/).filter(Boolean)
  if (!words.length) return []
  return schema.filter(e => {
    const labels = [labelFor(e, 'tr'), labelFor(e, 'en'), labelFor(e, lang)]
    const text = lower([e.key, pretty(e.key), ...labels, e.help.en, e.help.tr ?? ''].join(' '))
    return words.every(w => text.includes(w))
  }).sort((a, b) => labelFor(a, lang).localeCompare(labelFor(b, lang)))
}

// A values list longer than this, made only of evenly spaced numbers (plus "default"),
// is shown as a number input: nobody scrolls a 400-entry dropdown.
const LONG_LIST = 24

function numberList(values: string[]): Control | null {
  const isNum = (v: string) => /^-?\d+(\.\d+)?$/.test(v)
  const nums = values.filter(isNum)
  const words = values.filter(v => v !== 'default' && !isNum(v))
  if (nums.length <= LONG_LIST || words.length > 2) return null
  const decimals = nums[0].split('.')[1]?.length ?? 0
  const n = nums.map(Number)
  const gap = n[1] - n[0]
  const even = n.every((x, i) => i === 0 || Math.abs(x - n[i - 1] - gap) < 1e-9)
  const control: Control = { kind: 'number', min: Math.min(...n), max: Math.max(...n) }
  if (even) control.step = Number(gap.toFixed(decimals))
  control.decimals = decimals
  if (words.length) control.words = words
  return control
}

export function controlFor(e: Entry): Control {
  if (e.values?.length) return numberList(e.values) ?? { kind: 'select', options: e.values }
  if (e.range) return { kind: 'number', min: e.range[0], max: e.range[1] }
  return { kind: 'text' }
}

export type Picker = { kind: 'toggle' } | { kind: 'segment'; options: string[] }

// Segment buttons only while the choices fit beside the label, as in VODKA's settings.
const SEGMENT_MAX = 4
const SEGMENT_CHARS = 24

/** A dropdown that reads better as a switch or as segment buttons; null keeps the dropdown. */
export function pickerFor(e: Entry): Picker | null {
  const control = controlFor(e)
  if (control.kind !== 'select') return null
  // "default" stays a choice of its own: a switch could not show it.
  const options = control.options
  if (options.length === 2 && options.includes('on') && options.includes('off')) return { kind: 'toggle' }
  if (options.length >= 2 && options.length <= SEGMENT_MAX && options.join('').length <= SEGMENT_CHARS) {
    return { kind: 'segment', options }
  }
  return null
}

/** A written value that differs from the default: LMB writes many keys with their default value. */
export function isChanged(e: Entry, value: string | null): boolean {
  return value !== null && value !== e.default
}

/** How many settings of a section are changed from their default. */
export function changedCount(schema: Entry[], page: PageId, written: (e: Entry) => boolean): number {
  return schema.filter(e => placeOf(e)[0] === page && written(e)).length
}

/// What a typed value is stored as: "1.5" becomes "1.50" when the list is written that way.
export function normalize(e: Entry, value: string): string {
  const v = value.trim()
  const control = controlFor(e)
  if (control.kind !== 'number' || control.decimals === undefined || v === 'default' || control.words?.includes(v)) return v
  const n = Number(v)
  return v !== '' && Number.isFinite(n) ? n.toFixed(control.decimals) : v
}

export function valid(e: Entry, value: string): boolean {
  if (e.values?.length) return e.values.includes(value)
  const control = controlFor(e)
  if (control.kind === 'select') return control.options.includes(value)
  if (control.kind === 'number') {
    if (value === 'default') return true
    const n = Number(value)
    return value.trim() !== '' && Number.isFinite(n) && n >= control.min && n <= control.max
  }
  if (e.pattern) return new RegExp(e.pattern).test(value)
  return value.trim() !== ''
}

// ---- profiles ----

export type Active = { kind: 'custom' } | { kind: 'preset'; name: string } | { kind: 'saved'; name: string }
export interface Values {
  options: Record<string, string | null>
  settings: Record<string, string | null>
}
export interface Preset {
  id: string
  title: string
  note: string
  values: Values
}
export interface Store {
  custom: Values
  saved: Record<string, Values>
  active: Active
}

export function banner(store: Store, presets: Preset[], lang: Lang): { text: string; actions: string[] } | null {
  if (store.active.kind !== 'preset') return null
  const name = store.active.name
  const title = presets.find(p => p.id === name)?.title ?? name
  return { text: t(lang, 'presetTrying', title), actions: ['back', 'copy', 'saveAs'] }
}

export function profileChoices(store: Store, presets: Preset[], lang: Lang) {
  const active = store.active
  const choices = [{ value: 'custom', label: 'Custom', selected: active.kind === 'custom' }]
  for (const name of Object.keys(store.saved)) {
    choices.push({ value: `saved:${name}`, label: name, selected: active.kind === 'saved' && active.name === name })
  }
  for (const p of presets) {
    const label = `${t(lang, 'presetPrefix')}: ${p.title}`
    choices.push({ value: `preset:${p.id}`, label, selected: active.kind === 'preset' && active.name === p.id })
  }
  return choices
}

export function mustChoose(view: { outcome: string | null }): boolean {
  return view.outcome === 'needsChoice'
}

// ---- last session (logs\play.log.err) ----

export interface Session {
  vram_max_mb: number | null
  budget_mb: number | null
  fits: boolean | null
  fps_avg: number | null
  fps_low: number | null
  last_error: string | null
}

export function vramSummary(s: Session | null, lang: Lang): { tone: 'ok' | 'warn' | 'none'; text: string; detail: string } {
  if (!s || s.vram_max_mb === null || s.budget_mb === null) return { tone: 'none', text: t(lang, 'noSession'), detail: '' }
  const pct = Math.round((s.vram_max_mb / s.budget_mb) * 100)
  const used = `${s.vram_max_mb} MB / ${s.budget_mb} MB`
  const text = t(lang, s.fits ? 'sessionFit' : 'sessionOver', used, pct)
  const fps = s.fps_avg === null ? '' : t(lang, 'sessionFps', s.fps_avg.toFixed(1), s.fps_low?.toFixed(1) ?? '—')
  return { tone: s.fits ? 'ok' : 'warn', text, detail: fps }
}