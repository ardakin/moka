// SPDX-License-Identifier: GPL-3.0-or-later
// The System and Mods pages' data (as VODKA's launcher shows them): what the backend reports,
// and the small sums the pages draw from.

export interface Facts {
  gpu: string
  vram_mb: number | null
  driver: string
  cpu: string
  threads: number
  ram_mb: number | null
  os: string
}

export interface SystemCheck {
  id: string
  ok: boolean
  value: string
  fix: string | null
  admin: boolean
  reboot: boolean
}

export interface Runtime {
  id: string
  title: string
  status: 'verified' | 'changed' | 'missing'
  files: number
  version: string
  folder: string
}

/** A runtime package the launcher can download (the pinned build of DLSS, Streamline, FSR, XeSS...). */
export interface RuntimePackage {
  id: string
  title: string
  detail: string
  folder: string
  status: 'verified' | 'installed' | 'missing'
  missing: string[]
  mismatched: string[]
  /** The host the files come from. */
  from: string
  optional: boolean
}

export interface ModFile {
  name: string
  path: string
  folder: string
  enabled: boolean
  bytes: number
}

/** What the sidebar's System badge counts: recommendations not met and runtimes not as shipped. */
export function problemCount(checks: Pick<SystemCheck, 'ok'>[], runtimes: Pick<Runtime, 'status'>[]): number {
  return checks.filter(c => !c.ok).length + runtimes.filter(r => r.status !== 'verified').length
}

/** Megabytes as GB (binary, as the rest of Moka shows memory), one decimal when it is not whole. */
export function gib(mb: number | null, lang: string): string {
  if (mb === null || mb === undefined) return '—'
  return `${(mb / 1024).toLocaleString(lang, { maximumFractionDigits: 1 })} GB`
}

/** Mods under each folder, in the folders' order (empty folders included). */
export function modGroups<M extends Pick<ModFile, 'folder'>>(folders: string[], mods: M[]): { folder: string; mods: M[] }[] {
  return folders.map(folder => ({ folder, mods: mods.filter(m => m.folder === folder) }))
}
