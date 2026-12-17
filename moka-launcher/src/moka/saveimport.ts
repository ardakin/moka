// SPDX-License-Identifier: GPL-3.0-or-later
// Saves page: story saves from another install (VODKA, LMB, another Moka), as VODKA's Saves page
// offers them. The backend previews (moka_saves_preview) and imports exactly what was previewed.

export interface SaveSource {
  name: string
  path: string
  slots: number
  /** Newest save file, seconds since 1970. */
  newest: number
}

export interface ImportPreview {
  source: string
  slots: number
  newest: number
  current_slots: number
  current_newest: number
  /** The source's newest save is older than this install's. */
  older: boolean
  /** This install's story slots the import replaces. */
  replaced: string[]
  /** This install's story slots the source lacks: kept as they are. */
  kept: number
}

export function savedAt(seconds: number, lang: string): string {
  if (!seconds) return '—'
  return new Date(seconds * 1000).toLocaleString(lang, { dateStyle: 'medium', timeStyle: 'short' })
}

export function importCounts(p: ImportPreview) {
  return { incoming: p.slots, replaced: p.replaced.length, added: p.slots - p.replaced.length, kept: p.kept }
}
