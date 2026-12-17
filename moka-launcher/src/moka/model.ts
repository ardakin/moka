// Moka: what the settings pages show, worked out from settings-schema.json.
// No DOM here, so the tests can load it on its own.

export type Lang = 'tr' | 'en'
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

export const PAGES: { id: PageId; tr: string; en: string }[] = [
  { id: 'graphics', tr: 'Grafik', en: 'Graphics' },
  { id: 'performance', tr: 'Performans', en: 'Performance' },
  { id: 'vram', tr: 'VRAM', en: 'VRAM' },
  { id: 'controls', tr: 'Kontroller', en: 'Controls' },
  { id: 'system', tr: 'Sistem', en: 'System' },
  { id: 'advanced', tr: 'Gelişmiş', en: 'Advanced' },
]

const GROUPS: Record<string, { tr: string; en: string }> = {
  picture: { tr: 'Görüntü', en: 'Picture' },
  nvidia: { tr: 'NVIDIA', en: 'NVIDIA' },
  hdr: { tr: 'HDR', en: 'HDR' },
  main: { tr: 'Ayarlar', en: 'Settings' },
  options: { tr: 'Motor seçenekleri (options.ini)', en: 'Engine options (options.ini)' },
  'settings:picture': { tr: 'Oyun ayarları', en: 'Game settings' },
  'settings:untested': { tr: 'Denenmemiş oyun ayarları', en: 'Untested game settings' },
  'settings:layer': { tr: 'Katman', en: 'Layer' },
}

const NVIDIA_KEYS = new Set(['reflex2', 'frame_warp', 'mfg_unlocker', 'dlss_preset', 'streamline'])

const LABELS: Record<string, { tr: string; en: string }> = {
  reflex2: { tr: 'Reflex 2 kare kaydırma (Frame Warp)', en: 'Reflex 2 Frame Warp' },
  frame_warp: { tr: 'Frame Warp (eski anahtar)', en: 'Frame Warp (old key)' },
  mfg_unlocker: { tr: 'MFG unlocker', en: 'MFG unlocker' },
  nv_smooth_motion: { tr: 'Smooth Motion', en: 'Smooth Motion' },
  nv_low_latency: { tr: 'Düşük gecikme (sürücü)', en: 'Low latency (driver)' },
  nv_power: { tr: 'Güç modu (sürücü)', en: 'Power mode (driver)' },
  nv_vsync: { tr: 'V-Sync (sürücü)', en: 'V-Sync (driver)' },
  nv_shader_cache: { tr: 'Shader önbelleği (sürücü)', en: 'Shader cache (driver)' },
  dlss_preset: { tr: 'DLSS preset', en: 'DLSS preset' },
  upscaler: { tr: 'Ölçekleyici', en: 'Upscaler' },
  upscaler_mode: { tr: 'Ölçekleme modu', en: 'Upscaler mode' },
  upscaler_sharpening: { tr: 'Keskinlik', en: 'Sharpening' },
  frame_generation: { tr: 'Kare üretimi', en: 'Frame generation' },
  frame_generator: { tr: 'Kare üretici', en: 'Frame generator' },
  texture_detail: { tr: 'Doku kalitesi', en: 'Texture detail' },
  aniso_16: { tr: '16x anizotropik filtre', en: '16x anisotropic filtering' },
  overlay_style: { tr: 'F10 menü stili', en: 'F10 menu style' },
  frame_rate: { tr: 'FPS sınırı', en: 'Frame-rate cap' },
  reflex: { tr: 'NVIDIA Reflex', en: 'NVIDIA Reflex' },
  card_budget: { tr: 'VRAM bütçesi (MB)', en: 'VRAM budget (MB)' },
  stream_budget: { tr: 'Akış bütçesi (MB)', en: 'Streaming budget (MB)' },
  low_memory: { tr: 'Bellek modu', en: 'Memory mode' },
  vram_limit: { tr: 'VRAM sınırı', en: 'VRAM limit' },
  resolution: { tr: 'Çözünürlük', en: 'Resolution' },
  weather_fix: { tr: 'Hava düzeltmesi', en: 'Weather fix' },
  hair_tile_shadows: { tr: 'Saç gölgeleri', en: 'Hair shadows' },
}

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
  const own = LABELS[e.key]
  if (own) return own[lang]
  return e.file === 'settings' && e.help.en ? splitHelp(e.help.en)[0] : pretty(e.key)
}

export function helpFor(e: Entry, lang: Lang): string {
  if (lang === 'tr' && e.help.tr) return e.help.tr
  return e.file === 'settings' ? splitHelp(e.help.en)[1] : e.help.en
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
  return [...groups].map(([id, entries]) => ({ id, title: (GROUPS[id] ?? GROUPS.main)[lang], entries }))
}

export function search(schema: Entry[], query: string, lang: Lang): Entry[] {
  const words = lower(query).split(/\s+/).filter(Boolean)
  if (!words.length) return []
  return schema.filter(e => {
    const text = lower([e.key, pretty(e.key), labelFor(e, 'tr'), labelFor(e, 'en'), e.help.en, e.help.tr ?? ''].join(' '))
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
  const text =
    lang === 'tr'
      ? `"${title}" hazır ayarını deniyorsun. Custom ayarların değişmedi.`
      : `You are trying the "${title}" preset. Your Custom settings are unchanged.`
  return { text, actions: ['back', 'copy', 'saveAs'] }
}

export function profileChoices(store: Store, presets: Preset[], lang: Lang) {
  const active = store.active
  const choices = [{ value: 'custom', label: 'Custom', selected: active.kind === 'custom' }]
  for (const name of Object.keys(store.saved)) {
    choices.push({ value: `saved:${name}`, label: name, selected: active.kind === 'saved' && active.name === name })
  }
  for (const p of presets) {
    const label = `${lang === 'tr' ? 'Hazır' : 'Preset'}: ${p.title}`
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
  if (!s || s.vram_max_mb === null || s.budget_mb === null) {
    const text = lang === 'tr' ? 'Henüz oturum kaydı yok: bir kez oyna.' : 'No session log yet: play once.'
    return { tone: 'none', text, detail: '' }
  }
  const pct = Math.round((s.vram_max_mb / s.budget_mb) * 100)
  const used = `${s.vram_max_mb} MB / ${s.budget_mb} MB`
  const text = s.fits
    ? lang === 'tr'
      ? `Son oturum sığdı: en çok ${used} (%${pct}).`
      : `Last session fit: at most ${used} (${pct}%).`
    : lang === 'tr'
      ? `Son oturum bütçeyi aştı: en çok ${used} (%${pct}). Uzak dokular bulanıklaşabilir.`
      : `Last session went over budget: at most ${used} (${pct}%). Far textures may blur.`
  const fps =
    s.fps_avg === null
      ? ''
      : lang === 'tr'
        ? `Ortalama ${s.fps_avg.toFixed(1)} FPS, en düşük %10: ${s.fps_low?.toFixed(1) ?? '—'} FPS.`
        : `Average ${s.fps_avg.toFixed(1)} FPS, lowest 10%: ${s.fps_low?.toFixed(1) ?? '—'} FPS.`
  return { tone: s.fits ? 'ok' : 'warn', text, detail: fps }
}
