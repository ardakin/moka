// Moka launcher UI: Play page, settings pages from the LMB schema, profile bar.
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open } from '@tauri-apps/plugin-dialog'
import schemaJson from '../settings-schema.json'
import {
  PAGES,
  badges,
  banner,
  controlFor,
  helpFor,
  labelFor,
  mustChoose,
  profileChoices,
  rowsFor,
  search,
  valid,
  normalize,
  pageName,
  pickerFor,
  isChanged,
  changedCount,
  vramSummary,
  type Entry,
  type Session,
  type Lang,
  type PageId,
  type Preset,
  type Store,
  type Values,
} from './model'
import { SCALES, THEMES, overlayTheme, pickScale, pickTheme } from './theme'
import { LANGS, dirOf, pickLang, t, type Key } from './i18n'
import { NAV_ICONS, icons } from './icons'
import { estimateFit } from './fit'
import { type Row, GROUPS, ROWS, conflicts, keyToken, mouseToken, padDoes, rowKeys, rowLines } from './keybinds'
import { type ImportPreview, type SaveSource, importCounts, savedAt } from './saveimport'
import { type GameStatus, crashReport, hexCode, showCrash } from './game'
import { type Facts, type ModFile, type Runtime, type RuntimePackage, type SystemCheck, gib, modGroups, problemCount } from './system'

const schema = schemaJson as Entry[]

// The Moka mark: a cat head whose ears are the two peaks of an M.
function logo(id: string, size: number): string {
  return `<svg class="moka-logo" width="${size}" height="${size}" viewBox="0 0 64 64" aria-hidden="true">
    <mask id="${id}"><rect x="-10" y="-10" width="84" height="84" fill="#fff"/>
      <path d="M17 42 Q21.5 37.5 26 42 Q21.5 45 17 42Z"/><path d="M38 42 Q42.5 37.5 47 42 Q42.5 45 38 42Z"/>
      <path d="M29.8 48 H34.2 L32 50.6Z"/>
      <path d="M32 50.6 Q30.2 53.4 27.8 52.6 M32 50.6 Q33.8 53.4 36.2 52.6" stroke="#000" stroke-width="1.5" fill="none" stroke-linecap="round"/>
      <path d="M14 16 L14 27 L22 24Z" opacity=".45"/><path d="M50 16 L50 27 L42 24Z" opacity=".45"/>
    </mask>
    <path mask="url(#${id})" fill="currentColor" stroke="currentColor" stroke-width="2.5" stroke-linejoin="round"
      d="M9 5 L32 30 L55 5 L56 36 C56 50 45.5 59 32 59 C18.5 59 8 50 8 36 Z"/>
    <g stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
      <path d="M7 45 L1.5 44"/><path d="M7.5 49 L2.5 51"/><path d="M57 45 L62.5 44"/><path d="M56.5 49 L61.5 51"/>
    </g></svg>`
}

function setLang(choice: string) {
  ui.langChoice = choice
  ui.lang = pickLang(choice, navigator.languages)
  localStorage.setItem('moka.lang', choice)
  document.documentElement.lang = ui.lang
  document.documentElement.dir = dirOf(ui.lang)
  render()
}

// Theme and scale apply to the whole document at once: no redraw, only the css tokens change.
function applyLook(fade: boolean) {
  const root = document.documentElement
  if (fade) {
    root.classList.add('moka-fade')
    window.setTimeout(() => root.classList.remove('moka-fade'), 260)
  }
  root.dataset.theme = ui.theme
  root.lang = ui.lang
  root.dir = dirOf(ui.lang)
  root.style.zoom = String(ui.scale)
}

interface Install {
  root: string
  bin: string
  data: string
  logs: string
  game_dir: string | null
  game_error: string | null
}
interface View {
  store: Store
  presets: Preset[]
  values: Values
  outcome: string | null
}
type ShaderEvent =
  | { kind: 'progress'; done: number; total: number }
  | { kind: 'line'; text: string }
  | { kind: 'finished'; ok: boolean; message: string }

const ui = {
  /** 'auto' follows the OS language; otherwise one of LANGS. */
  langChoice: localStorage.getItem('moka.lang') ?? 'auto',
  lang: pickLang(localStorage.getItem('moka.lang'), navigator.languages),
  page: 'play' as 'play' | 'settings' | 'keys' | 'pc' | 'mods' | 'saves' | 'log' | 'look',
  /** The settings section shown on the Settings page. */
  section: pickSection(localStorage.getItem('moka.section')),
  /** Only the settings that have a written value. */
  changedOnly: false,
  /** The card's memory from nvidia-smi, for the approximate VRAM bar. */
  gpuMb: null as number | null,
  theme: pickTheme(localStorage.getItem('moka.theme')),
  scale: pickScale(localStorage.getItem('moka.scale')),
  installDir: localStorage.getItem('moka.install') ?? '',
  /** True when the launcher runs from inside the LMB install: no folder to pick then. */
  ownInstall: false,
  install: null as Install | null,
  installError: '',
  view: null as View | null,
  query: '',
  notice: '',
  /** The last update check: what GitHub answered; null until the button is pressed. */
  update: null as { current: string; latest: string | null; url: string | null; newer: boolean } | null,
  shaders: { running: false, done: 0, total: 0, text: '' },
  choice: null as { entry: Entry; value: string | null } | null,
  session: null as Session | null,
  checks: [] as { id: string; ok: boolean; text: string }[],
  backups: [] as { name: string; files: number; bytes: number }[],
  /** Story saves of other installs, and the preview of the one chosen. */
  saveSources: [] as SaveSource[],
  importPreview: null as ImportPreview | null,
  importing: false,
  log: [] as string[],
  /** The System page: the PC, its recommendations and the runtimes; null until read. */
  system: null as { facts: Facts; checks: SystemCheck[] } | null,
  runtimes: [] as Runtime[],
  /** The runtime packages the launcher can download; pkgBusy is the id being installed, or 'all'. */
  pkgs: [] as RuntimePackage[],
  pkgBusy: '',
  systemBusy: false,
  showPassed: false,
  mods: { folders: [] as string[], mods: [] as ModFile[] },
  /** Off: Play starts the game with LARP_NO_MODS=1. */
  modsOn: localStorage.getItem('moka.modsOn') !== '0',
  /** The game as tasklist and logs\moka-launch.log show it, read every few seconds. */
  game: { running: false, crash: null } as GameStatus,
  stopping: false,
  /** The run whose crash card the player closed. */
  crashSeen: Number(localStorage.getItem('moka.crashSeen') ?? 0),
  /** bindings.ini (keys in lower case) and bin\presets\default.ini. */
  binds: null as { values: Record<string, string>; defaults: Record<string, string> } | null,
  /** The row waiting for a key: its next press replaces its keys, or is added to them. */
  recording: null as { row: string; add: boolean } | null,
}

function pickSection(stored: string | null): PageId {
  return PAGES.some(p => p.id === stored) ? (stored as PageId) : 'graphics'
}

const tx = (key: Key, ...args: (string | number)[]) => t(ui.lang, key, ...args)

const esc = (text: string) =>
  text.replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!)

const errorText = (error: unknown) => (typeof error === 'string' ? error : error instanceof Error ? error.message : String(error))

async function call<T>(command: string, args: Record<string, unknown>): Promise<T | null> {
  try {
    ui.notice = ''
    return await invoke<T>(command, args)
  } catch (error) {
    ui.notice = errorText(error)
    render()
    return null
  }
}

async function loadInstall() {
  ui.install = null
  ui.view = null
  if (!ui.installDir) return
  try {
    ui.install = await invoke<Install>('moka_inspect_install', { installDir: ui.installDir })
    ui.installError = ''
    ui.view = await call<View>('profiles_get', { installDir: ui.installDir })
    await loadSession()
    await loadChecks()
    await loadGame()
  } catch (error) {
    ui.installError = errorText(error)
  }
}

async function loadChecks() {
  if (!ui.installDir) return
  ui.checks = await invoke<typeof ui.checks>('moka_pc_checks', { installDir: ui.installDir }).catch(() => [])
}

async function loadBinds() {
  if (!ui.installDir) return
  ui.binds = (await call<typeof ui.binds>('moka_bindings_get', { installDir: ui.installDir })) ?? ui.binds
}

async function writeBinds(lines: [string, string][]) {
  const binds = await call<typeof ui.binds>('moka_bindings_set', { installDir: ui.installDir, lines })
  if (binds) {
    ui.binds = binds
    ui.notice = tx('kbSaved')
  }
  render()
}

const rowOf = (key: string) => ROWS.find(r => r.key === key)

function recordKey(token: string) {
  const rec = ui.recording
  const row = rec && rowOf(rec.row)
  ui.recording = null
  if (!row || !ui.binds) return render()
  const old = rowKeys(ui.binds.values, row)
  const keys = rec.add ? [...old.filter(k => k.toLowerCase() !== token.toLowerCase()), token] : [token]
  void writeBinds(rowLines(row, keys))
}

// While a row waits for a key, every key, button and wheel turn is the key (Esc cancels).
window.addEventListener(
  'keydown',
  event => {
    if (!ui.recording) return
    event.preventDefault()
    event.stopPropagation()
    if (event.code === 'Escape') {
      ui.recording = null
      return render()
    }
    recordKey(keyToken(event))
  },
  true,
)
window.addEventListener(
  'mousedown',
  event => {
    if (!ui.recording) return
    event.preventDefault()
    event.stopPropagation()
    recordKey(mouseToken(event.button))
  },
  true,
)
window.addEventListener(
  'wheel',
  event => {
    if (!ui.recording || !event.deltaY) return
    event.preventDefault()
    recordKey(event.deltaY < 0 ? 'WheelUp' : 'WheelDown')
  },
  { capture: true, passive: false },
)
window.addEventListener('contextmenu', event => ui.recording && event.preventDefault(), true)

const KEY_LABELS: Record<string, string> = { Mouse1: 'LMB', Mouse2: 'RMB', Mouse3: 'MMB', Mouse4: 'MB4', Mouse5: 'MB5', WheelUp: 'Wheel ↑', WheelDown: 'Wheel ↓', Up: '↑', Down: '↓', Left: '←', Right: '→' }

function bindRowHtml(row: Row, clash: Set<string>): string {
  const values = ui.binds!.values
  const keys = rowKeys(values, row)
  const defaults = rowKeys(ui.binds!.defaults, row)
  const changed = Object.keys(ui.binds!.defaults).length > 0 && keys.join(',').toLowerCase() !== defaults.join(',').toLowerCase()
  const waiting = ui.recording?.row === row.key
  const label = row.group === 'pad' ? row.name : tx(`kb.${row.key}` as Key)
  const help = row.group === 'pad' ? tx(`kbDo.${padDoes(row)}` as Key) : ''
  const chips = waiting
    ? `<span class="moka-key moka-key-wait">${tx('kbPress')}</span>`
    : keys.length
      ? keys.map(k => `<button class="moka-key" data-bind-rec="${esc(row.key)}" title="${esc(k)}">${esc(KEY_LABELS[k] ?? k)}</button>`).join('')
      : `<button class="moka-key moka-key-none" data-bind-rec="${esc(row.key)}">${tx('kbClear')}</button>`
  return `<div class="moka-row moka-bind${clash.has(row.key) ? ' moka-clash' : ''}">
    <div class="moka-row-text"><div class="moka-row-label">${esc(label)}${changed ? '<span class="moka-dot-changed" aria-hidden="true"></span>' : ''}</div>
      ${help ? `<div class="moka-row-help">${esc(help)}</div>` : ''}
      ${clash.has(row.key) ? `<div class="moka-row-help moka-warn-text">${tx('kbConflict')}</div>` : ''}</div>
    <div class="moka-keys">${chips}
      ${waiting ? '' : `<button class="moka-ghost moka-key-add" data-bind-add="${esc(row.key)}" title="${esc(tx('kbAdd'))}" aria-label="${esc(tx('kbAdd'))}">+</button>`}
      ${keys.length && !waiting ? `<button class="moka-ghost" data-bind-clear="${esc(row.key)}" title="${esc(tx('kbClear'))}" aria-label="${esc(tx('kbClear'))}">${icons.winClose}</button>` : ''}
      ${changed && !waiting ? `<button class="moka-ghost" data-bind-reset="${esc(row.key)}" title="${esc(tx('kbReset'))}" aria-label="${esc(tx('kbReset'))}">${icons.revert}</button>` : ''}
    </div></div>`
}

function keysHtml(): string {
  const b = ui.binds
  if (!b) return `<p class="moka-hint">…</p>`
  const flag = (key: string, fallback: boolean) => {
    const v = (b.values[key.toLowerCase()] ?? '').toLowerCase()
    return v ? v === 'on' || v === 'true' || v === '1' : fallback
  }
  const toggle = (key: string, label: Key, help: Key | null, fallback: boolean) => {
    const on = flag(key, fallback)
    return `<div class="moka-row"><div class="moka-row-text"><div class="moka-row-label">${tx(label)}</div>
      ${help ? `<div class="moka-row-help">${tx(help)}</div>` : ''}</div>
      <button class="moka-toggle${on ? ' on' : ''}" role="switch" aria-checked="${on}" aria-label="${esc(tx(label))}" data-kb-flag="${key}" data-value="${on ? 'off' : 'on'}"><i></i></button></div>`
  }
  const sens = b.values.sensitivity ?? '1.000'
  const clash = conflicts(b.values)
  const groups = GROUPS.map(g => `<h3 class="moka-group">${tx(`kbGroup.${g}` as Key)}</h3>
      ${ROWS.filter(r => r.group === g).map(r => bindRowHtml(r, clash)).join('')}`).join('')
  return `<div class="moka-page-head"><h2>${tx('keybinds')}</h2></div>
    <p class="moka-hint">${tx('keybindsHint')}</p>
    <h3 class="moka-group">${tx('kbMouse')}</h3>
    <div class="moka-row"><div class="moka-row-text"><div class="moka-row-label">${tx('kbSensitivity')}</div>
      <div class="moka-row-help">${tx('kbSensitivityHint')}</div></div>
      <input class="moka-input moka-num" type="text" inputmode="decimal" spellcheck="false" value="${esc(sens)}" data-kb-sens></div>
    ${toggle('InvertY', 'kbInvertY', null, false)}
    ${toggle('NativeAim', 'kbNativeAim', 'kbNativeAimHint', true)}
    ${toggle('MenuMouse', 'kbMenuMouse', 'kbMenuMouseHint', true)}
    ${groups}`
}

let gameKey = ''
async function loadGame() {
  if (!ui.installDir) return
  const game = await invoke<GameStatus>('moka_game_status', { installDir: ui.installDir }).catch(() => null)
  if (!game) return
  const key = JSON.stringify(game)
  if (key === gameKey) return
  const crashedNow = gameKey !== '' && !game.running && showCrash(game.crash, ui.crashSeen)
  gameKey = key
  ui.game = game
  if (game.running) playing = false
  if (crashedNow && ui.page !== 'play') ui.notice = tx('crashTitle')
  render()
}

/** `larp zip-logs` through the launcher: logs and settings in one zip, Windows user name removed. */
async function collectDiagnostics() {
  const path = await call<string>('moka_diagnostics', { installDir: ui.installDir })
  if (path) ui.notice = tx('logZipDone', path)
  render()
}

async function checkUpdate() {
  const answer = await call<NonNullable<typeof ui.update>>('moka_update_check', {})
  if (answer) ui.update = answer
  render()
}

/** Installs one runtime package (by id), or every missing core package (null), after the user agreed. */
async function installPackages(id: string | null) {
  if (ui.pkgBusy) return
  const chosen = id ? ui.pkgs.filter(p => p.id === id) : ui.pkgs.filter(p => !p.optional && p.status === 'missing')
  if (!chosen.length) return
  const hosts = [...new Set(chosen.map(p => p.from))].join(', ')
  const intro = id ? tx('pkgConfirmOne', chosen[0].title) : tx('pkgConfirmAll')
  const replaces = chosen.some(p => p.status === 'installed') ? `\n\n${tx('pkgReplaceWarn')}` : ''
  if (!window.confirm(`${intro}\n\n${tx('pkgSources', hosts)}\n\n${tx('pkgSafe')}${replaces}`)) return
  ui.pkgBusy = id ?? 'all'
  render()
  const done = await call<null>('moka_runtime_install', { installDir: ui.installDir, id })
  ui.pkgBusy = ''
  if (ui.notice === '') ui.notice = id ? tx('pkgDone', chosen[0].title) : tx('pkgAllDone')
  ui.system = null
  void loadSystem()
  if (done === null && !ui.notice) render()
}

async function makeShortcut() {
  const path = await call<string>('moka_desktop_shortcut', {})
  if (path) ui.notice = tx('shortcutDone', path)
  render()
}

async function stop() {
  if (ui.stopping) return
  ui.stopping = true
  render()
  await call<null>('moka_stop', { installDir: ui.installDir })
  ui.stopping = false
  await loadGame()
  render()
}

function crashCause(): string {
  const c = ui.game.crash!
  const cause = tx(`crash.${c.id}` as Key)
  return c.likely || c.id === 'unknown' ? cause : tx('possibleCause', cause)
}

function crashCardHtml(): string {
  const c = ui.game.crash
  if (!c || ui.game.running || !showCrash(c, ui.crashSeen)) return ''
  const details = [hexCode(c.code), c.module].filter(Boolean).join(' · ')
  return `<section class="moka-card moka-crash" role="alert">
      <div class="moka-crash-head"><h3>${tx('crashTitle')}</h3>
        <button class="moka-ghost" data-act="crash-dismiss" title="${esc(tx('dismiss'))}" aria-label="${esc(tx('dismiss'))}">${icons.winClose}</button></div>
      <p>${esc(crashCause())}</p>
      <ol>${c.steps.map(s => `<li>${esc(tx(`step.${s}` as Key))}</li>`).join('')}</ol>
      ${c.error ? `<code class="moka-crash-error">${esc(c.error)}</code>` : ''}
      <div class="moka-actions">
        <button data-act="crash-copy">${icons.copy}${tx('copyReport')}</button>
        <button data-act="crash-log">${icons.console}${tx('viewLog')}</button>
        <code dir="ltr">${esc(details)}</code>
      </div></section>`
}

async function loadSystem() {
  if (!ui.installDir || ui.systemBusy) return
  ui.systemBusy = true
  render()
  try {
    const [system, runtimes, pkgs] = await Promise.all([
      invoke<typeof ui.system>('moka_system', { installDir: ui.installDir }),
      invoke<Runtime[]>('moka_runtimes', { installDir: ui.installDir }).catch(error => {
        ui.notice = errorText(error)
        return [] as Runtime[]
      }),
      invoke<RuntimePackage[]>('moka_runtime_packages', { installDir: ui.installDir }).catch(() => [] as RuntimePackage[]),
    ])
    ui.system = system
    ui.runtimes = runtimes
    ui.pkgs = pkgs
  } catch (error) {
    ui.notice = errorText(error)
  } finally {
    ui.systemBusy = false
    render()
  }
}

async function loadMods() {
  if (!ui.installDir) return
  ui.mods = (await call<typeof ui.mods>('moka_mods_list', { installDir: ui.installDir })) ?? ui.mods
}

async function systemFix(id: string) {
  const ok = await call<null>('moka_system_fix', { installDir: ui.installDir, id })
  if (ok === null && !ui.notice) ui.notice = tx('fixDone')
  await loadSystem()
}

async function writeNvProfile() {
  const n = await call<number>('moka_nv_profile_write', { installDir: ui.installDir, heapMb: 1024 })
  if (n !== null) ui.notice = tx('nvDone', n)
  await loadSystem()
}

async function loadBackups() {
  if (!ui.installDir) return
  ui.backups = (await call<typeof ui.backups>('moka_saves_list', { installDir: ui.installDir })) ?? []
}

async function loadSaveSources() {
  if (!ui.installDir) return
  ui.saveSources = await invoke<SaveSource[]>('moka_saves_sources', { installDir: ui.installDir }).catch(() => [])
}

async function previewImport(source: string) {
  ui.importPreview = await call<ImportPreview>('moka_saves_preview', { installDir: ui.installDir, source })
  render()
}

async function pickImportFolder() {
  const dir = await open({ directory: true })
  if (typeof dir !== 'string') return
  const saves = await call<string>('moka_saves_resolve', { folder: dir })
  if (saves) await previewImport(saves)
}

async function importSaves() {
  const p = ui.importPreview
  if (!p || ui.importing) return
  const c = importCounts(p)
  const question = [tx('importConfirm', c.replaced, c.added, c.kept), p.older ? tx('importOlder') : ''].filter(Boolean).join('\n\n')
  if (!window.confirm(`${question}\n\n${p.source}`)) return
  ui.importing = true
  render()
  const done = await call<{ slots: number; kept: number; backup: string | null }>('moka_saves_import', { installDir: ui.installDir, preview: p })
  ui.importing = false
  if (done) {
    ui.notice = done.backup ? tx('importDone', done.slots, done.backup) : tx('importDoneFirst', done.slots)
    ui.importPreview = null
  }
  await Promise.all([loadBackups(), loadSaveSources()])
  render()
}

async function loadLog() {
  if (!ui.installDir) return
  ui.log = (await call<string[]>('moka_log_tail', { installDir: ui.installDir })) ?? []
}

async function backupNow() {
  const made = await call<{ name: string }>('moka_saves_backup', { installDir: ui.installDir })
  if (made) ui.notice = `✓ ${made.name}`
  await loadBackups()
  render()
}

async function restoreBackup(name: string) {
  if (!window.confirm(`${tx('restoreConfirm')}\n\n${name}`)) return
  const done = await call<null>('moka_saves_restore', { installDir: ui.installDir, name })
  if (done !== null || !ui.notice) ui.notice = `✓ ${tx('restore')}: ${name}`
  await loadBackups()
  render()
}

async function loadSession() {
  if (!ui.installDir) return
  ui.session = await invoke<Session | null>('moka_last_session', { installDir: ui.installDir }).catch(() => null)
}

async function pickInstall() {
  const dir = await open({ directory: true })
  if (typeof dir !== 'string') return
  ui.installDir = dir
  localStorage.setItem('moka.install', dir)
  await loadInstall()
  render()
}

async function pickGame() {
  const dir = await open({ directory: true })
  if (typeof dir !== 'string' || !ui.install) return
  const install = await call<Install>('moka_set_game_dir', { installDir: ui.installDir, gameDir: dir })
  if (install) ui.install = install
  render()
}

function currentValue(e: Entry): string | null {
  const map = ui.view?.values[e.file] ?? {}
  return e.key in map ? map[e.key] : null
}

async function edit(e: Entry, value: string | null) {
  if (value !== null && !valid(e, value)) {
    ui.notice = `${labelFor(e, ui.lang)}: ${value}?`
    render()
    return
  }
  const key = { file: e.file, key: e.key }
  const view = await call<View>('profiles_edit', { installDir: ui.installDir, key, value })
  if (!view) return
  if (mustChoose(view)) {
    ui.view = view
    await choose(e, value)
    return
  }
  ui.view = view
  render()
}

/** A change while a preset is tried: the person picks where it goes (dialog in render). */
async function choose(e: Entry, value: string | null) {
  ui.choice = { entry: e, value }
  render()
}

async function resolveChoice(how: 'saveAs' | 'copy' | 'cancel') {
  const choice = ui.choice
  ui.choice = null
  const active = ui.view?.store.active
  if (!choice || how === 'cancel' || active?.kind !== 'preset') return render()
  let view: View | null = null
  if (how === 'saveAs') {
    const name = document.querySelector<HTMLInputElement>('[data-choice-name]')?.value.trim() ?? ''
    if (!name) {
      ui.choice = choice
      return render()
    }
    view = await call<View>('profiles_save_as', { installDir: ui.installDir, name })
  } else {
    view = await call<View>('profiles_copy', { installDir: ui.installDir, id: active.name, confirmed: true })
  }
  if (!view) return
  ui.view = view
  await edit(choice.entry, choice.value)
}

async function selectProfile(value: string) {
  const [kind, ...rest] = value.split(':')
  const name = rest.join(':')
  const args = { installDir: ui.installDir }
  const view =
    kind === 'custom'
      ? await call<View>('profiles_back', args)
      : kind === 'preset'
        ? await call<View>('profiles_try', { ...args, id: name })
        : await call<View>('profiles_select_saved', { ...args, name })
  if (view) ui.view = view
  render()
}

async function bannerAction(action: string) {
  const store = ui.view?.store
  if (!store || store.active.kind !== 'preset') return
  const id = store.active.name
  let view: View | null = null
  if (action === 'back') view = await call<View>('profiles_back', { installDir: ui.installDir })
  if (action === 'copy' && window.confirm(tx('copyConfirm'))) {
    view = await call<View>('profiles_copy', { installDir: ui.installDir, id, confirmed: true })
  }
  if (action === 'saveAs') {
    const name = window.prompt(`${tx('newProfile')}:`, '')
    if (name?.trim()) view = await call<View>('profiles_save_as', { installDir: ui.installDir, name })
  }
  if (view) ui.view = view
  render()
}

/** Every written setting of the section back to its default, one by one (a preset still asks once). */
async function resetSection() {
  for (const e of sectionEntries(ui.section)) {
    if (!written(e)) continue
    await edit(e, null)
    if (ui.choice) return
  }
}

function sectionEntries(section: PageId): Entry[] {
  return rowsFor(schema, section, ui.lang).flatMap(g => g.entries)
}

let playing = false
async function play() {
  // One launch at a time: a second click before larp.exe shows up would start a second game.
  if (playing || ui.shaders.running) return
  playing = true
  render()
  try {
    // The in-game menu and FPS display take the launcher's theme (as VODKA's do).
    const style = getComputedStyle(document.documentElement)
    const theme = overlayTheme(ui.theme, name => style.getPropertyValue(name))
    const ok = await call<null>('moka_play', { installDir: ui.installDir, theme, noMods: !ui.modsOn })
    if (ok !== null || !ui.notice) ui.notice = tx('started')
  } finally {
    // Until larp.exe shows up (the status poll then clears it), or launch.ps1 gave up.
    setTimeout(() => {
      playing = false
      render()
    }, 15000)
    render()
  }
}

function shaderPct(): number {
  const s = ui.shaders
  return s.total ? Math.round((s.done / s.total) * 100) : 0
}

function shaderText(): string {
  const s = ui.shaders
  return `${s.total ? `${s.done} / ${s.total} (${shaderPct()}%)` : ''} ${s.text}`.trim()
}

async function prepareShaders(tier: 'essential' | 'full') {
  ui.shaders = { running: true, done: 0, total: 0, text: '' }
  render()
  const result = await call<null>('moka_prepare_shaders', { installDir: ui.installDir, tier })
  if (result === null && ui.notice) {
    ui.shaders.running = false
    render()
  }
}

void listen<ShaderEvent>('moka-shaders', ({ payload }) => {
  if (payload.kind === 'progress') Object.assign(ui.shaders, { done: payload.done, total: payload.total })
  if (payload.kind === 'line') ui.shaders.text = payload.text.replace(/^.*precompile: /, '')
  if (payload.kind === 'finished') {
    ui.shaders.running = false
    ui.shaders.text = payload.message
    if (payload.ok && ui.shaders.total) ui.shaders.done = ui.shaders.total
    return render()
  }
  if (!frame) frame = requestAnimationFrame(() => {
    frame = 0
    drawShaderProgress()
  })
})

void listen<{ id: string; message: string; bytes: number; total: number | null }>('moka-runtime-progress', ({ payload }) => {
  const el = document.querySelector<HTMLElement>(`[data-pkg-progress="${payload.id}"]`)
  if (!el) return
  const pct = payload.total ? ` ${Math.min(100, Math.round((payload.bytes / payload.total) * 100))}%` : ''
  el.textContent = `· ${payload.message}${pct}`
})

// ---- drawing ----

function controlHtml(e: Entry): string {
  const value = currentValue(e)
  const id = `${e.file}:${e.key}`
  const control = controlFor(e)
  const picker = pickerFor(e)
  const shown = value ?? e.default
  if (picker?.kind === 'toggle') {
    const on = shown === 'on'
    return `<button class="moka-toggle${on ? ' on' : ''}${value === null ? ' implicit' : ''}" role="switch" aria-checked="${on}"
      aria-label="${esc(labelFor(e, ui.lang))}" data-set="${esc(id)}" data-value="${on ? 'off' : 'on'}"><i></i></button>`
  }
  if (picker?.kind === 'segment') {
    return `<div class="moka-seg" role="group">${picker.options
      .map(o => `<button class="${o === shown ? (value === null ? 'active implicit' : 'active') : ''}" data-set="${esc(id)}" data-value="${esc(o)}">${esc(o)}</button>`)
      .join('')}</div>`
  }
  if (control.kind === 'select') {
    const options = control.options
      .map(o => `<option value="${esc(o)}"${o === value ? ' selected' : ''}>${esc(o)}</option>`)
      .join('')
    const unset = `<option value=""${value === null ? ' selected' : ''}>${tx('notWritten')}${e.default ? ` · ${esc(e.default)}` : ''}</option>`
    return `<select data-edit="${esc(id)}">${unset}${options}</select>`
  }
  let attrs = 'type="text"'
  let extra = ''
  if (control.kind === 'number' && control.words) {
    // A number or a word (e.g. hdr_peak_nits = display): free text with the words suggested.
    attrs = `type="text" inputmode="decimal" list="w-${esc(e.key)}"`
    extra = `<datalist id="w-${esc(e.key)}">${control.words.map(w => `<option value="${esc(w)}">`).join('')}</datalist>`
  } else if (control.kind === 'number') {
    attrs = `type="number" min="${control.min}" max="${control.max}" step="${control.step ?? 'any'}"`
  }
  return `<input ${attrs} data-edit="${esc(id)}" value="${esc(value ?? '')}" placeholder="${esc(e.default || tx('notWritten'))}" spellcheck="false">${extra}`
}

function rowHtml(e: Entry): string {
  const badge = badges(e).includes('live')
    ? `<span class="moka-badge live">${tx('live')}</span>`
    : `<span class="moka-badge">${tx('restart')}</span>`
  return `<div class="moka-row">
    <div class="moka-row-text">
      <div class="moka-row-label">${esc(labelFor(e, ui.lang))} ${badge}</div>
      <div class="moka-row-help">${esc(helpFor(e, ui.lang))}</div>
      <code class="moka-row-key">${e.file === 'options' ? 'options.ini' : `settings.ini [${esc(e.section ?? '')}]`} · ${esc(e.key)}</code>
    </div>
    <div class="moka-row-control">${controlHtml(e)}${!written(e) ? '' : `<button class="moka-revert" data-reset="${esc(`${e.file}:${e.key}`)}" title="${esc(tx('resetRow'))}" aria-label="${esc(tx('resetRow'))}">${icons.revert}</button>`}</div>
  </div>`
}

function profileBarHtml(): string {
  const view = ui.view
  if (!view) return ''
  const choices = profileChoices(view.store, view.presets, ui.lang)
    .map(c => `<option value="${esc(c.value)}"${c.selected ? ' selected' : ''}>${esc(c.label)}</option>`)
    .join('')
  return `<label class="moka-profile">${tx('profile')} <select data-profile>${choices}</select></label>`
}

function bannerHtml(): string {
  const view = ui.view
  const b = view && banner(view.store, view.presets, ui.lang)
  return b
    ? `<div class="moka-banner"><span>${esc(b.text)}</span>${b.actions
        .map(a => `<button data-banner="${a}">${tx(a as 'back' | 'copy' | 'saveAs')}</button>`)
        .join('')}</div>`
    : ''
}

function sessionHtml(): string {
  const v = vramSummary(ui.session, ui.lang)
  return `<section class="moka-card moka-tone-${v.tone}"><h3>${tx('lastSession')}</h3>
    <p>${esc(v.text)}</p>${v.detail ? `<p class="moka-hint">${esc(v.detail)}</p>` : ''}</section>`
}

function checksHtml(): string {
  if (!ui.checks.length) return ''
  const rows = ui.checks
    .map(c => `<li class="${c.ok ? 'moka-ok' : 'moka-warn'}">${c.ok ? '✓' : '!'} ${esc(c.text)}</li>`)
    .join('')
  return `<section class="moka-card"><h3>${tx('checks')}</h3><ul class="moka-checks">${rows}</ul></section>`
}

function packagesHtml(): string {
  if (!ui.pkgs.length) return ''
  const core = ui.pkgs.filter(p => !p.optional && p.status === 'missing').length
  const row = (p: RuntimePackage) => `<div class="moka-sys-row">
      <i class="moka-dot ${p.status === 'verified' ? 'ok' : 'warn'}"></i>
      <div class="moka-row-text"><div class="moka-row-label">${esc(p.title)}${p.optional ? `<span class="moka-badge">${tx('pkgOptional')}</span>` : ''}</div>
        <div class="moka-row-help">${esc(p.detail)} · <bdi>${esc(tx('pkgFrom', p.from))}</bdi> <span class="moka-pkg-progress" data-pkg-progress="${esc(p.id)}"></span></div></div>
      <span class="moka-sys-status ${p.status === 'verified' ? '' : p.status === 'missing' ? 'missing' : 'changed'}">${tx(p.status === 'verified' ? 'pkgVerified' : p.status === 'missing' ? 'pkgMissing' : 'pkgInstalled')}</span>
      ${p.status === 'verified' ? '' : `<button data-pkg-install="${esc(p.id)}"${ui.pkgBusy ? ' disabled' : ''}>${tx(p.status === 'missing' ? 'pkgInstall' : 'pkgReplace')}</button>`}
    </div>`
  return `<h3 class="moka-group">${tx('pkgTitle')} <span class="moka-sys-count">${ui.pkgs.filter(p => p.status === 'verified').length}/${ui.pkgs.length}</span></h3>
    <p class="moka-hint">${tx('pkgHint')}</p>
    <div class="moka-actions"><button data-act="pkg-all"${ui.pkgBusy || !core ? ' disabled' : ''}>${tx('pkgAll')}</button></div>
    ${ui.pkgs.map(row).join('')}`
}

function systemHtml(): string {
  const sys = ui.system
  if (!sys) return `<p class="moka-hint">${ui.systemBusy ? '…' : tx('setupHint')}</p>`
  const f = sys.facts
  const hw = [
    [tx('hwGpu'), f.gpu || '—'],
    [tx('hwVram'), gib(f.vram_mb, ui.lang)],
    [tx('hwDriver'), f.driver || '—'],
    [tx('hwCpu'), `${f.cpu || '—'}<br><span class="moka-hint">${tx('hwThreads', f.threads)}</span>`],
    [tx('hwRam'), gib(f.ram_mb, ui.lang)],
    [tx('hwOs'), f.os || '—'],
  ]
    .map(([k, v]) => `<div><span>${esc(k)}</span><strong>${k === tx('hwCpu') ? v : esc(v)}</strong></div>`)
    .join('')
  const failing = sys.checks.filter(c => !c.ok)
  const passed = sys.checks.filter(c => c.ok)
  const checkRow = (c: SystemCheck) => `<div class="moka-sys-row">
      <i class="moka-dot ${c.ok ? 'ok' : 'warn'}"></i>
      <div class="moka-row-text"><div class="moka-row-label">${esc(tx(`check.${c.id}` as Key))}${c.ok ? '' : `<span class="moka-badge warn">${tx('fixNeeded')}</span>`}</div>
        <div class="moka-row-help">${esc(tx(`checkHelp.${c.id}` as Key))}${c.value ? ` <bdi class="moka-sys-value">${esc(c.value)}</bdi>` : ''}${c.reboot && !c.ok ? ` ${tx('fixReboot')}` : ''}</div></div>
      ${c.fix ? `<button data-fix="${esc(c.fix)}">${icons.shield}${c.admin ? tx('fixAdmin') : tx('fix')}</button>` : ''}
    </div>`
  const runtimeRow = (r: Runtime) => `<div class="moka-sys-row">
      <i class="moka-dot ${r.status === 'verified' ? 'ok' : 'warn'}"></i>
      <div class="moka-row-text"><div class="moka-row-label">${esc(r.title)}${r.version ? ` <bdi class="moka-sys-value">${esc(r.version)}</bdi>` : ''}</div>
        <div class="moka-row-help">${r.files} · <bdi>${esc(r.folder)}</bdi></div></div>
      <span class="moka-sys-status ${r.status}">${tx(r.status === 'changed' ? 'changed2' : r.status)}</span>
      <button class="moka-ghost" data-open-folder="${esc(r.folder)}" title="${esc(tx('openFolder'))}" aria-label="${esc(tx('openFolder'))}">${icons.folder}</button>
    </div>`
  const verified = ui.runtimes.filter(r => r.status === 'verified').length
  return `<div class="moka-page-head"><h2>${tx('pcPage')}</h2>
      <button data-act="system-recheck"${ui.systemBusy ? ' disabled' : ''}>${icons.refresh}${tx('recheck')}</button></div>
    <section class="moka-card moka-hw">${hw}</section>
    <h3 class="moka-group">${tx('pcRecs')}</h3>
    ${failing.map(checkRow).join('')}
    <div class="moka-sys-row moka-sys-passed"><span>✓ ${tx('checksPassed', passed.length)}</span>
      <button class="moka-ghost" data-act="toggle-passed">${ui.showPassed ? tx('hide') : tx('show')}</button></div>
    ${ui.showPassed ? passed.map(checkRow).join('') : ''}
    <h3 class="moka-group">${tx('runtimes')} <span class="moka-sys-count">${verified}/${ui.runtimes.length}</span></h3>
    <p class="moka-hint">${tx('runtimesHint')}</p>
    ${ui.runtimes.map(runtimeRow).join('')}
    ${packagesHtml()}
    <h3 class="moka-group">${tx('nvTitle')}</h3>
    <section class="moka-card"><p class="moka-hint">${tx('nvHint')}</p>
      <div class="moka-actions"><button data-act="nv-write">${icons.shield}${tx('nvWrite')}</button></div></section>`
}

function modsHtml(): string {
  const kb = (bytes: number) => `${Math.max(1, Math.round(bytes / 1024))} KB`
  const groups = modGroups(ui.mods.folders, ui.mods.mods)
    .map(g => `<h3 class="moka-group moka-mods-folder"><bdi>${esc(g.folder)}</bdi>
        <button class="moka-ghost" data-open-path="${esc(g.folder)}" title="${esc(tx('openFolder'))}" aria-label="${esc(tx('openFolder'))}">${icons.folder}</button></h3>
      ${g.mods.length
        ? g.mods
            .map(m => `<div class="moka-sys-row"><div class="moka-row-text"><div class="moka-row-label">${esc(m.name)}</div>
              <div class="moka-row-help">${kb(m.bytes)}</div></div>
              <button class="moka-toggle${m.enabled ? ' on' : ''}" role="switch" aria-checked="${m.enabled}" aria-label="${esc(m.name)}"
                data-mod="${esc(m.path)}" data-value="${m.enabled ? 'off' : 'on'}"${ui.modsOn ? '' : ' disabled'}><i></i></button></div>`)
            .join('')
        : `<p class="moka-hint">${tx('modsNone')}</p>`}`)
    .join('')
  return `<div class="moka-page-head"><h2>${tx('modsPage')}</h2>
      <button data-act="mods-refresh">${icons.refresh}${tx('refresh')}</button></div>
    <p class="moka-hint">${tx('modsHint')}</p>
    <div class="moka-sys-row"><div class="moka-row-text"><div class="moka-row-label">${tx('modsAll')}</div>
      <div class="moka-row-help">${tx('modsAllHint')}</div></div>
      <button class="moka-toggle${ui.modsOn ? ' on' : ''}" role="switch" aria-checked="${ui.modsOn}" aria-label="${esc(tx('modsAll'))}" data-act="mods-all"><i></i></button></div>
    ${groups}`
}

function savesHtml(): string {
  const mb = (bytes: number) => (bytes / 1048576).toFixed(1)
  const rows = ui.backups.length
    ? ui.backups
        .map(b => `<div class="moka-row"><div class="moka-row-text"><div class="moka-row-label">${esc(b.name)}</div>
          <div class="moka-row-help">${b.files} · ${mb(b.bytes)} MB</div></div>
          <button data-restore="${esc(b.name)}">${icons.upload}${tx('restore')}</button></div>`)
        .join('')
    : `<p class="moka-hint">${tx('noBackups')}</p>`
  return `<section class="moka-card"><h3>${tx('saves')}</h3><p class="moka-hint">${tx('savesHint')}</p>
    <div class="moka-actions"><button data-act="backup">${icons.download}${tx('backupNow')}</button></div></section>${rows}
    ${importHtml()}`
}

function importHtml(): string {
  const p = ui.importPreview
  const sources = ui.saveSources.length
    ? ui.saveSources
        .map(src => `<div class="moka-sys-row${p?.source === src.path ? ' moka-picked' : ''}"><div class="moka-row-text">
            <div class="moka-row-label">${esc(src.name)}</div>
            <div class="moka-row-help">${tx('importSlots', src.slots)} · ${esc(savedAt(src.newest, ui.lang))} · <bdi>${esc(src.path)}</bdi></div></div>
            <button data-import-src="${esc(src.path)}">${tx('importPreview')}</button></div>`)
        .join('')
    : `<p class="moka-hint">${tx('importNone')}</p>`
  let panel = ''
  if (p) {
    const c = importCounts(p)
    panel = `<section class="moka-card moka-import-preview${p.older ? ' moka-tone-warn' : ''}">
      <h3>${tx('importPreview')}</h3><p class="moka-hint"><bdi>${esc(p.source)}</bdi></p>
      <div class="moka-hw">
        <div><span>${tx('importFrom')}</span><strong>${tx('importSlots', c.incoming)}</strong><span>${esc(savedAt(p.newest, ui.lang))}</span></div>
        <div><span>${tx('importHere')}</span><strong>${tx('importSlots', p.current_slots)}</strong><span>${esc(savedAt(p.current_newest, ui.lang))}</span></div>
        <div><span>${tx('importReplaced')}</span><strong>${c.replaced}</strong></div>
        <div><span>${tx('importAdded')}</span><strong>${c.added}</strong></div>
        <div><span>${tx('importKept')}</span><strong>${c.kept}</strong></div>
      </div>
      ${p.older ? `<p class="moka-warn-text">${tx('importOlder')}</p>` : ''}
      <p class="moka-hint">${tx('importBackupNote')}</p>
      <div class="moka-actions">
        <button class="moka-primary" data-act="import-saves"${ui.importing ? ' disabled' : ''}>${icons.download}${tx(ui.importing ? 'importing' : 'importNow')}</button>
        <button class="moka-ghost" data-act="import-cancel">${tx('cancel')}</button>
      </div></section>`
  }
  return `<h3 class="moka-group">${tx('importTitle')}</h3>
    <p class="moka-hint">${tx('importHint')}</p>
    ${sources}
    <div class="moka-actions moka-import-pick"><button data-act="import-pick">${icons.folder}${tx('importPick')}</button></div>
    ${panel}`
}

function logHtml(): string {
  return `<section class="moka-card"><h3>${tx('logPage')}</h3><p class="moka-hint">${tx('logHint')}</p>
    <div class="moka-actions"><button data-act="log-refresh">${icons.refresh}${tx('refresh')}</button>
      <button data-act="log-zip">${icons.folder}${tx('logZip')}</button>
      <button data-open-folder="logs">${icons.folder}${tx('logFolder')}</button></div></section>
    <pre class="moka-log">${esc(ui.log.join('\n'))}</pre>`
}

function langOptions(): string {
  const auto = `<option value="auto"${ui.langChoice === 'auto' ? ' selected' : ''}>${tx('systemLanguage')}</option>`
  return auto + LANGS.map(l => `<option value="${l.id}"${ui.langChoice === l.id ? ' selected' : ''}>${esc(l.name)}</option>`).join('')
}

function updateLine(): string {
  const u = ui.update
  if (!u) return ''
  return `<p class="moka-hint">${u.newer ? tx('updatesNew', u.latest ?? '') : tx('updatesNone', u.current)}</p>`
}

function lookHtml(): string {
  const cards = THEMES.map(th => {
    const [bg, surface, accent] = th.swatch
    return `<button class="moka-theme${th.id === ui.theme ? ' active' : ''}" data-theme-pick="${th.id}">
      <span class="moka-theme-preview" style="background:${bg}">
        <span style="background:${surface}"></span><span style="background:${surface}"></span>
        <span style="background:${accent}"></span>
      </span>
      <span class="moka-theme-name">${esc(ui.lang === 'tr' ? th.tr : th.en)}<small>${tx(th.scheme)}</small></span>
    </button>`
  }).join('')
  const scales = SCALES.map(
    s => `<button class="${s === ui.scale ? 'active' : ''}" data-scale="${s}">${Math.round(s * 100)}%</button>`,
  ).join('')
  return `<section class="moka-hero">${logo('moka-logo-hero', 72)}<div><div class="moka-hero-name">Moka</div>
      <div class="moka-hint">LMB + VODKA · v0.1</div></div></section>
    <section class="moka-card"><h3>${tx('language')}</h3><p class="moka-hint">${tx('languageHint')}</p>
      <select class="moka-lang-pick" data-lang-pick>${langOptions()}</select></section>
    <section class="moka-card"><h3>${tx('theme')}</h3><p class="moka-hint">${tx('themeHint')}</p>
      <div class="moka-themes">${cards}</div></section>
    <section class="moka-card"><h3>${tx('scale')}</h3><p class="moka-hint">${tx('scaleHint')}</p>
      <div class="moka-segment">${scales}</div></section>
    <section class="moka-card"><h3>${tx('shortcut')}</h3><p class="moka-hint">${tx('shortcutHint')}</p>
      <div class="moka-actions"><button data-act="shortcut">${tx('shortcutMake')}</button></div></section>
    <section class="moka-card"><h3>${tx('updates')}</h3><p class="moka-hint">${tx('updatesHint', ui.update?.current ?? '0.1.0')}</p>
      ${updateLine()}
      <div class="moka-actions"><button data-act="update-check">${tx('updatesCheck')}</button>${ui.update?.newer ? `<button data-act="update-open">${tx('updatesOpen')}</button>` : ''}</div></section>`
}

function crashHtml(): string {
  const error = ui.session?.last_error
  if (crashCardHtml()) return crashCardHtml()
  return error ? `<section class="moka-card moka-tone-warn"><h3>${tx('crashed')}</h3><code>${esc(error)}</code></section>` : ''
}

function playHtml(): string {
  const install = ui.install
  const game = install?.game_dir ?? ''
  const s = ui.shaders
  const ready = Boolean(install && game && !install.game_error) && !s.running && !playing
  return `<section class="moka-card">
      ${ui.ownInstall ? '' : `<p class="moka-hint">${tx('setupHint')}</p>`}
      <div class="moka-field"><span>${tx('installDir')}</span><code>${esc(ui.installDir || '—')}</code>${ui.ownInstall ? '' : `<button data-act="pick-install">${icons.folder}${tx('pick')}</button>`}</div>
      ${ui.installError ? `<p class="moka-error">${esc(ui.installError)}</p>` : ''}
      ${install ? `<div class="moka-field"><span>${tx('gameDir')}</span><code>${esc(game || '—')}</code><button data-act="pick-game">${icons.folder}${tx('pick')}</button></div>` : ''}
      ${install && !game ? `<p class="moka-hint">${tx('gameHint')}</p>` : ''}
      ${install?.game_error ? `<p class="moka-error">${esc(install.game_error)}</p>` : ''}
    </section>
    ${install ? `<section class="moka-card">
      <h3>${tx('shaders')}</h3>
      <p class="moka-hint">${tx('shadersHint')}</p>
      <div class="moka-actions">
        <button data-act="shaders-essential" ${s.running ? 'disabled' : ''}>${icons.shaders}${tx('essential')}</button>
        <button data-act="shaders-full" ${s.running ? 'disabled' : ''}>${icons.shaders}${tx('full')}</button>
      </div>
      ${s.running || s.text ? `<div class="moka-progress"><div data-shader-bar style="width:${shaderPct()}%"></div></div><p class="moka-hint" data-shader-text>${esc(shaderText())}</p>` : ''}
    </section>` : ''}
    ${checksHtml()}
    ${crashHtml()}
    ${ui.game.running
      ? `<button class="moka-play moka-stop" data-act="stop" ${ui.stopping ? 'disabled' : ''}>${icons.stop}${tx(ui.stopping ? 'stopping' : 'stop')}</button>`
      : `<button class="moka-play" data-act="play" ${ready ? '' : 'disabled'}>${icons.play}${tx('play')}</button>`}`
}

function pageHtml(): string {
  if (ui.query.trim()) {
    const found = search(schema, ui.query, ui.lang)
    return `<h2>${tx('results')}</h2>${found.length ? found.map(rowHtml).join('') : `<p class="moka-hint">${tx('none')}</p>`}`
  }
  if (ui.page === 'play') return playHtml()
  if (ui.page === 'look') return lookHtml()
  if (ui.page === 'keys') return ui.install ? keysHtml() : `<p class="moka-hint">${tx('setupHint')}</p>`
  if (ui.page === 'pc') return ui.install ? systemHtml() : `<p class="moka-hint">${tx('setupHint')}</p>`
  if (ui.page === 'mods') return ui.install ? modsHtml() : `<p class="moka-hint">${tx('setupHint')}</p>`
  if (ui.page === 'saves') return ui.install ? savesHtml() : `<p class="moka-hint">${tx('setupHint')}</p>`
  if (ui.page === 'log') return ui.install ? logHtml() : `<p class="moka-hint">${tx('setupHint')}</p>`
  if (!ui.view) return `<p class="moka-hint">${tx('setupHint')}</p>`
  return settingsHtml()
}

const written = (e: Entry) => isChanged(e, currentValue(e))

function settingsHtml(): string {
  const sections = PAGES.map(p => {
    const n = changedCount(schema, p.id, written)
    return `<button class="${p.id === ui.section ? 'active' : ''}" data-section="${p.id}"><span>${esc(pageName(p.id, ui.lang))}</span>${n ? `<b>${n}</b>` : ''}</button>`
  }).join('')
  const total = schema.filter(written).length
  const groups = rowsFor(schema, ui.section, ui.lang)
    .map(g => ({ ...g, entries: ui.changedOnly ? g.entries.filter(written) : g.entries }))
    .filter(g => g.entries.length)
  const rows = groups.length
    ? groups.map(g => `<h3 class="moka-group">${esc(g.title)}</h3>${g.entries.map(rowHtml).join('')}`).join('')
    : `<p class="moka-hint">${tx('none')}</p>`
  const fit = ui.section === 'graphics' || ui.section === 'vram' ? fitHtml() : ''
  return `<div class="moka-settings">
    <aside class="moka-sections">${sections}</aside>
    <div class="moka-settings-body">
      <div class="moka-toolbar">${profileBarHtml()}
        <button class="moka-chip${ui.changedOnly ? ' on' : ''}" data-act="changed-only" aria-pressed="${ui.changedOnly}">${tx('changed')} <b>${total}</b></button>
        <button class="moka-ghost" data-act="reset-section">${icons.revert}${tx('resetSection')}</button>
      </div>
      ${bannerHtml()}${fit}${ui.section === 'vram' ? sessionHtml() : ''}${rows}
    </div>
  </div>`
}

function gb(n: number): string {
  return n.toLocaleString(ui.lang, { maximumFractionDigits: 2 })
}

function fitHtml(): string {
  const valueOf = (file: 'options' | 'settings', key: string) => {
    const e = schema.find(x => x.file === file && x.key === key)
    return (e && currentValue(e)) ?? e?.default ?? 'default'
  }
  const fit = estimateFit(valueOf, ui.gpuMb, ui.session?.budget_mb ?? null)
  if (!fit || !ui.gpuMb) return ''
  const scale = Math.max(fit.estimated_gb, ui.gpuMb / 1024)
  const pct = (n: number) => (100 * n / scale).toFixed(2)
  const shades = [78, 48, 100, 59, 90, 52, 100]
  const parts = fit.segments.map((s, i) => `<i style="width:${pct(s.gb)}%;--shade:${shades[i]}%"></i>`).join('')
  const legend = fit.segments
    .map((s, i) => `<span style="--shade:${shades[i]}%">${esc(tx(`fit.${s.id}` as Key))} <bdi>${gb(s.gb)}</bdi></span>`)
    .join('')
  const reason = fit.verdict === 'over' ? tx('fitOver', gb(fit.budget_gb))
    : fit.verdict === 'tight' ? tx('fitHeadroom', gb(fit.headroom_gb)) : ''
  return `<div class="moka-fit ${fit.verdict}">
    <div class="moka-fit-summary"><strong>${tx('fitTitle')}</strong><span>${tx('fitUsable', gb(fit.estimated_gb), gb(fit.budget_gb))}</span></div>
    <div class="moka-fit-track" style="--limit:${pct(fit.budget_gb)}%">${parts}</div>
    <div class="moka-fit-legend">${legend}</div>
    ${reason ? `<div class="moka-fit-reason">${esc(reason)}</div>` : ''}
  </div>`
}

function choiceHtml(): string {
  if (!ui.choice) return ''
  return `<div class="moka-modal"><div class="moka-dialog">
    <p>${tx('chooseTitle')}</p>
    <p class="moka-hint">${esc(labelFor(ui.choice.entry, ui.lang))} = ${esc(ui.choice.value ?? tx('notWritten'))}</p>
    <label class="moka-field"><span>${tx('newProfile')}</span><input data-choice-name></label>
    <div class="moka-actions">
      <button data-choice="saveAs">${tx('saveAsNew')}</button>
      <button data-choice="copy">${tx('copyThenEdit')}</button>
      <button data-choice="cancel">${tx('cancel')}</button>
    </div>
    <p class="moka-hint">${tx('copyConfirm')}</p>
  </div></div>`
}

// One frame draws at most once, however many changes asked for it. The title bar (with the
// search box) is built once and never redrawn, so typing keeps focus, caret and IME state.
let frame = 0
function render() {
  if (!frame) frame = requestAnimationFrame(draw)
}

function navHtml(): string {
  return [
    { id: 'play', name: tx('play') },
    { id: 'settings', name: tx('settings') },
    { id: 'keys', name: tx('keybinds') },
    { id: 'mods', name: tx('modsPage') },
    { id: 'pc', name: tx('pcPage') },
    { id: 'saves', name: tx('saves') },
    { id: 'log', name: tx('logPage') },
    { id: 'look', name: tx('look') },
  ]
    .map(p => {
      const n = p.id === 'pc' && ui.system ? problemCount(ui.system.checks, ui.runtimes) : 0
      return `<button class="${ui.page === p.id && !ui.query ? 'active' : ''}" data-page="${p.id}">${icons[NAV_ICONS[p.id]]}<span>${esc(p.name)}</span>${n ? `<b class="moka-nav-badge">${n}</b>` : ''}</button>`
    })
    .join('')
}

function shell(app: HTMLElement) {
  app.innerHTML = `<div class="moka">
    <header class="moka-titlebar" data-tauri-drag-region>
      <span class="moka-brand" data-tauri-drag-region>${logo('moka-logo-bar', 30)}<span class="moka-wordmark" data-tauri-drag-region>Moka</span></span>
      <label class="moka-search-box">${icons.search}<input class="moka-search" data-search spellcheck="false" autocomplete="off"></label>
      <select class="moka-lang" data-lang-pick aria-label="Language"></select>
      <button class="moka-win" data-win="min" aria-label="Minimize">${icons.winMin}</button><button class="moka-win moka-win-close" data-win="close" aria-label="Close">${icons.winClose}</button>
    </header>
    <nav class="moka-nav"></nav>
    <main class="moka-main"></main>
    <div data-modal></div>
  </div>`
}

function draw() {
  frame = 0
  const app = document.getElementById('app')!
  if (!app.querySelector('.moka')) shell(app)
  const search = app.querySelector<HTMLInputElement>('[data-search]')!
  search.placeholder = tx('search')
  if (search.value !== ui.query) search.value = ui.query
  // The header picker is only rebuilt when the language changes, so an open dropdown survives redraws.
  const langPick = app.querySelector<HTMLSelectElement>('.moka-lang')!
  if (langPick.dataset.drawn !== `${ui.langChoice}:${ui.lang}`) {
    langPick.innerHTML = langOptions()
    langPick.dataset.drawn = `${ui.langChoice}:${ui.lang}`
  }
  app.querySelector('.moka-nav')!.innerHTML = navHtml()
  const main = app.querySelector<HTMLElement>('.moka-main')!
  const scroll = main.scrollTop
  const focused = (document.activeElement as HTMLElement | null)?.dataset?.edit
  main.innerHTML = `${ui.query ? `<div class="moka-toolbar">${profileBarHtml()}</div>${bannerHtml()}` : ''}
      ${ui.notice ? `<p class="moka-notice">${esc(ui.notice)}</p>` : ''}
      ${pageHtml()}`
  main.scrollTop = scroll
  if (focused) main.querySelector<HTMLElement>(`[data-edit="${CSS.escape(focused)}"]`)?.focus()
  app.querySelector('[data-modal]')!.innerHTML = choiceHtml()
}

// Shader progress arrives many times a second: move the bar in place instead of redrawing.
function drawShaderProgress() {
  const bar = document.querySelector<HTMLElement>('[data-shader-bar]')
  const text = document.querySelector<HTMLElement>('[data-shader-text]')
  if (!bar || !text) return render()
  bar.style.width = `${shaderPct()}%`
  text.textContent = shaderText()
}

document.addEventListener('click', event => {
  const target = (event.target as HTMLElement).closest<HTMLElement>('button')
  if (!target) return
  const { page, act, banner: bannerAct, win, choice } = target.dataset
  if (choice) return void resolveChoice(choice as 'saveAs' | 'copy' | 'cancel')
  if (page) {
    ui.page = page as typeof ui.page
    ui.query = ''
    document.querySelector('.moka-main')?.scrollTo(0, 0)
    render()
    if (page === 'settings' || page === 'play') void Promise.all([loadSession(), loadChecks()]).then(render)
    if (page === 'saves') void Promise.all([loadBackups(), loadSaveSources()]).then(render)
    if (page === 'pc' && !ui.system) void loadSystem()
    if (page === 'mods') void loadMods().then(render)
    if (page === 'keys') void loadBinds().then(render)
    if (page === 'log') void loadLog().then(render)
  }

  if (target.dataset.section) {
    ui.section = pickSection(target.dataset.section)
    localStorage.setItem('moka.section', ui.section)
    document.querySelector('.moka-main')?.scrollTo(0, 0)
    render()
  }
  if (target.dataset.set || target.dataset.reset) {
    const entry = entryOf(target, target.dataset.set ?? target.dataset.reset)
    if (entry) void edit(entry, target.dataset.set ? target.dataset.value ?? null : null)
  }
  if (act === 'changed-only') {
    ui.changedOnly = !ui.changedOnly
    render()
  }
  if (act === 'reset-section') void resetSection()
  if (act === 'system-recheck') void loadSystem()
  if (act === 'toggle-passed') {
    ui.showPassed = !ui.showPassed
    render()
  }
  if (act === 'nv-write') void writeNvProfile()
  if (target.dataset.fix) void systemFix(target.dataset.fix)
  if (target.dataset.openFolder) void call('moka_open_folder', { installDir: ui.installDir, folder: target.dataset.openFolder })
  if (target.dataset.openPath) void call('moka_mods_open', { installDir: ui.installDir, folder: target.dataset.openPath })
  if (act === 'mods-refresh') void loadMods().then(render)
  if (act === 'mods-all') {
    ui.modsOn = !ui.modsOn
    localStorage.setItem('moka.modsOn', ui.modsOn ? '1' : '0')
    render()
  }
  if (target.dataset.mod) {
    void call('moka_mods_toggle', { installDir: ui.installDir, path: target.dataset.mod, enabled: target.dataset.value === 'on' })
      .then(loadMods)
      .then(render)
  }
  if (target.dataset.themePick) {
    ui.theme = pickTheme(target.dataset.themePick)
    localStorage.setItem('moka.theme', ui.theme)
    applyLook(true)
    render()
  }
  if (target.dataset.scale) {
    ui.scale = pickScale(target.dataset.scale)
    localStorage.setItem('moka.scale', String(ui.scale))
    applyLook(false)
    render()
  }
  if (win === 'min') void getCurrentWindow().minimize()
  if (win === 'close') void getCurrentWindow().close()
  if (bannerAct) void bannerAction(bannerAct)
  if (act === 'pick-install') void pickInstall()
  if (act === 'pick-game') void pickGame()
  if (act === 'play') void play()
  if (act === 'stop') void stop()
  const d = target.dataset
  if (d.bindRec || d.bindAdd) {
    ui.recording = { row: (d.bindRec ?? d.bindAdd)!, add: Boolean(d.bindAdd) }
    return render()
  }
  if (d.bindClear) void writeBinds(rowLines(rowOf(d.bindClear)!, []))
  if (d.bindReset && ui.binds) {
    const row = rowOf(d.bindReset)!
    void writeBinds(rowLines(row, rowKeys(ui.binds.defaults, row)))
  }
  if (d.kbFlag) void writeBinds([[d.kbFlag, d.value === 'on' ? 'on' : 'off']])
  if (act === 'crash-dismiss' && ui.game.crash) {
    ui.crashSeen = ui.game.crash.run
    localStorage.setItem('moka.crashSeen', String(ui.crashSeen))
    render()
  }
  if (act === 'crash-copy' && ui.game.crash) {
    void navigator.clipboard.writeText(crashReport(ui.game.crash, crashCause())).then(() => {
      ui.notice = tx('reportCopied')
      render()
    })
  }
  if (act === 'crash-log') {
    ui.page = 'log'
    render()
    void loadLog().then(render)
  }
  if (act === 'backup') void backupNow()
  if (target.dataset.importSrc) void previewImport(target.dataset.importSrc)
  if (act === 'import-pick') void pickImportFolder()
  if (act === 'import-saves') void importSaves()
  if (act === 'import-cancel') {
    ui.importPreview = null
    render()
  }
  if (act === 'log-refresh') void loadLog().then(render)
  if (act === 'log-zip') void collectDiagnostics()
  if (act === 'shortcut') void makeShortcut()
  if (act === 'pkg-all') void installPackages(null)
  if (target.dataset.pkgInstall) void installPackages(target.dataset.pkgInstall)
  if (act === 'update-check') void checkUpdate()
  if (act === 'update-open' && ui.update?.url) void call('moka_open_release', { url: ui.update.url })
  if (target.dataset.restore) void restoreBackup(target.dataset.restore)
  if (act === 'shaders-essential') void prepareShaders('essential')
  if (act === 'shaders-full') void prepareShaders('full')
})

document.addEventListener('change', event => {
  const el = event.target as HTMLInputElement | HTMLSelectElement
  if (el.matches('[data-profile]')) return void selectProfile(el.value)
  if (el.matches('[data-lang-pick]')) return void setLang(el.value)
  if (el.matches('[data-kb-sens]')) {
    const v = Number(el.value.replace(',', '.'))
    if (!(v > 0 && v <= 10)) return void (el.value = ui.binds?.values.sensitivity ?? '1.000')
    el.value = v.toFixed(3)
    return void writeBinds([['Sensitivity', v.toFixed(3)]])
  }
  const id = el.dataset.edit
  if (!id) return
  const [file, key] = id.split(':')
  const entry = schema.find(e => e.file === file && e.key === key)
  if (!entry) return
  if (el.value.trim() === '') return void edit(entry, null)
  const value = normalize(entry, el.value)
  if (el.value !== value) el.value = value
  void edit(entry, value)
})

function entryOf(el: HTMLElement, id = el.dataset.edit): Entry | undefined {
  const [file, key] = (id ?? '').split(':')
  return schema.find(e => e.file === file && e.key === key)
}

document.addEventListener('input', event => {
  const el = event.target as HTMLInputElement
  if (el.matches('input[data-edit]')) {
    // Mark a bad value while typing; nothing is saved until the field is left.
    const entry = entryOf(el)
    const v = el.value.trim()
    el.classList.toggle('invalid', !!entry && v !== '' && !valid(entry, normalize(entry, v)))
    return
  }
  if (!el.matches('[data-search]')) return
  ui.query = el.value
  render()
})

export async function boot() {
  applyLook(false)
  render()
  // The Moka package is itself the LMB install: its own folder always wins over a stored pick,
  // so a new version unpacked next to an old one never drives the old folder.
  const own = await invoke<string | null>('moka_own_install').catch(() => null)
  if (own) {
    ui.installDir = own
    ui.ownInstall = true
  }
  ui.gpuMb = await invoke<number | null>('moka_gpu_vram_mb').catch(() => null)
  await loadInstall()
  render()
  // Running or not, and how the last run ended: redraws only when that changes.
  setInterval(() => void loadGame(), 2500)
}
