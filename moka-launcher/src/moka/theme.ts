// Moka launcher themes and UI scale. The colours live in theme.css; a test keeps the swatches
// below equal to the css, so the theme picker shows exactly what a theme looks like.

export interface Theme {
  id: string
  tr: string
  en: string
  scheme: 'dark' | 'light'
  /** bg, surface, accent: the three colours the picker card shows. */
  swatch: [string, string, string]
}

export const THEMES: Theme[] = [
  { id: 'moka', tr: 'Moka', en: 'Moka', scheme: 'dark', swatch: ['#0f0e13', '#1d1b24', '#ff5fa2'] },
  { id: 'vice', tr: 'Vice', en: 'Vice', scheme: 'dark', swatch: ['#120a1c', '#221532', '#3ee8f5'] },
  { id: 'gece', tr: 'Gece', en: 'Midnight', scheme: 'dark', swatch: ['#0b0f1a', '#172036', '#8ea8ff'] },
  { id: 'matcha', tr: 'Matcha', en: 'Matcha', scheme: 'dark', swatch: ['#0c120e', '#18241c', '#9be39f'] },
  { id: 'ember', tr: 'Köz', en: 'Ember', scheme: 'dark', swatch: ['#0c0b0a', '#1c1917', '#f97316'] },
  { id: 'obsidian', tr: 'Obsidyen', en: 'Obsidian', scheme: 'dark', swatch: ['#0c0c0c', '#181818', '#f5f5f5'] },
  { id: 'latte', tr: 'Latte', en: 'Latte', scheme: 'light', swatch: ['#f6efe6', '#efe4d6', '#8a4b2a'] },
  { id: 'sakura', tr: 'Sakura', en: 'Sakura', scheme: 'light', swatch: ['#fbf1f4', '#f5e3ea', '#d63f84'] },
]

export const DEFAULT_THEME = 'moka'

/** The stored theme if Moka knows it, else the default. */
export function pickTheme(stored: string | null): string {
  return THEMES.some(t => t.id === stored) ? stored! : DEFAULT_THEME
}

export const SCALES = [0.9, 1, 1.15, 1.3]

/** The stored UI scale if it is one of SCALES, else 100%. */
export function pickScale(stored: string | null): number {
  const value = Number(stored)
  return SCALES.includes(value) ? value : 1
}

/** The CSS tokens the game's in-game menu and FPS display take over (LARP_OVERLAY_THEME). */
const OVERLAY_TOKENS = [
  'bg', 'bg-elevated', 'surface', 'surface-hover', 'border', 'border-strong',
  'fg', 'fg-muted', 'fg-subtle', 'accent', 'accent-fg', 'ok', 'warn', 'danger',
]

/** `id;bg=#rrggbb;...` from the theme's CSS variables; colours that are not #rrggbb are left out. */
export function overlayTheme(id: string, read: (cssVar: string) => string): string {
  const parts = [id]
  for (const token of OVERLAY_TOKENS) {
    const value = read(`--${token}`).trim().toLowerCase()
    if (/^#[0-9a-f]{6}$/.test(value)) parts.push(`${token.replace(/-/g, '_')}=${value}`)
  }
  return parts.join(';')
}
