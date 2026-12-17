// SPDX-License-Identifier: GPL-3.0-or-later
// Icons: 16 px, 1.4 px stroke, single colour (currentColor), inline so they need no requests.
// play, settings, folder, shaders, palette, search, refresh, download, upload, copy, revert, console,
// winMin and winClose are taken from VODKA's launcher (skuza-oss/vodka, launcher/src/controls.ts);
// graphics, performance, vram, controls, system, advanced, stop, shield and puzzle are drawn here in the same style.

const stroke = (body: string, width = 1.4) =>
  `<svg class="moka-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${body}</svg>`

export const icons = {
  play: `<svg class="moka-icon" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M4.2 2.8a.6.6 0 0 1 .9-.52l8.1 4.8a.6.6 0 0 1 0 1.04l-8.1 4.8a.6.6 0 0 1-.9-.52V2.8Z"/></svg>`,
  // A monitor.
  graphics: stroke('<rect x="2" y="2.8" width="12" height="8.4" rx="1.4"/><path d="M6 13.6h4M8 11.2v2.4"/>'),
  // A gauge with its needle.
  performance: stroke('<path d="M2.6 11.4a5.6 5.6 0 1 1 10.8 0"/><path d="m8 9.6 2.6-3.4"/><circle cx="8" cy="9.8" r=".7" fill="currentColor" stroke="none"/>'),
  // A memory chip.
  vram: stroke('<rect x="3.6" y="3.6" width="8.8" height="8.8" rx="1.2"/><rect x="6.2" y="6.2" width="3.6" height="3.6" rx=".5"/><path d="M6 1.8v1.8M10 1.8v1.8M6 12.4v1.8M10 12.4v1.8M1.8 6h1.8M1.8 10h1.8M12.4 6h1.8M12.4 10h1.8"/>'),
  // A gamepad.
  controls: stroke('<path d="M4.6 4.4h6.8a2.8 2.8 0 0 1 2.7 2.1l.7 2.9a1.8 1.8 0 0 1-3.1 1.6L10.4 9.6H5.6L4.3 11a1.8 1.8 0 0 1-3.1-1.6l.7-2.9a2.8 2.8 0 0 1 2.7-2.1Z"/><path d="M5.4 6.2v2M4.4 7.2h2"/><circle cx="10.8" cy="7.2" r=".6" fill="currentColor" stroke="none"/>'),
  // A shield with a tick, as VODKA's "System".
  system: stroke('<path d="M8 1.8 13.2 4v3.6c0 3.1-2.2 5.6-5.2 6.6-3-1-5.2-3.5-5.2-6.6V4L8 1.8Z"/><path d="m5.6 8 1.7 1.7 3.2-3.4"/>'),
  // Sliders, as VODKA's "Settings".
  advanced: `<svg class="moka-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><path d="M2.5 4.2h11M2.5 8h11M2.5 11.8h11"/><circle cx="5.5" cy="4.2" r="1.5" fill="var(--bg)"/><circle cx="10.5" cy="8" r="1.5" fill="var(--bg)"/><circle cx="6.8" cy="11.8" r="1.5" fill="var(--bg)"/></svg>`,
  folder: stroke('<path d="M2 4.2A1.2 1.2 0 0 1 3.2 3h3l1.3 1.5h5.3A1.2 1.2 0 0 1 14 5.7v6.1a1.2 1.2 0 0 1-1.2 1.2H3.2A1.2 1.2 0 0 1 2 11.8V4.2Z"/>'),
  console: stroke('<rect x="2" y="2.5" width="12" height="11" rx="1.8"/><path d="M4.8 6.4 7 8.4l-2.2 2M8.4 10.4h2.8"/>'),
  palette: `<svg class="moka-icon" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><circle cx="8" cy="8" r="5.8"/><path d="M8 2.2a5.8 5.8 0 0 1 0 11.6V2.2Z" fill="currentColor"/></svg>`,
  shaders: stroke('<path d="M8 2.2 13.5 5.4v5.2L8 13.8 2.5 10.6V5.4L8 2.2Z"/><path d="M2.5 5.4 8 8.6l5.5-3.2M8 8.6v5.2"/>'),
  search: stroke('<circle cx="7.2" cy="7.2" r="4.5"/><path d="m10.8 10.8 2.8 2.8"/>'),
  refresh: stroke('<path d="M13 8a5 5 0 1 1-1.3-3.4L13 6"/><path d="M13 2.8V6H9.8"/>'),
  download: stroke('<path d="M8 2.5v7.8M5 7.5 8 10.6l3-3.1M3 13h10"/>'),
  upload: stroke('<path d="M8 10.5V2.7M5 5.6 8 2.5l3 3.1M3 13h10"/>'),
  stop: `<svg class="moka-icon" viewBox="0 0 16 16" aria-hidden="true"><rect x="4" y="4" width="8" height="8" rx="1.5" fill="currentColor"/></svg>`,
  shield: stroke('<path d="M8 2.2 13 4v3.8c0 3-2.1 5.2-5 6-2.9-.8-5-3-5-6V4l5-1.8Z"/><path d="m5.8 8 1.6 1.6 2.9-3"/>'),
  puzzle: stroke('<path d="M6.5 2.5h3v1.6a1.2 1.2 0 1 0 2.4 0V2.5h1.6v4h-1.6a1.2 1.2 0 1 0 0 2.4h1.6v4.6h-4v-1.6a1.2 1.2 0 1 0-2.4 0v1.6h-5v-5h1.6a1.2 1.2 0 1 0 0-2.4H2.5v-4h4Z"/>'),
  revert: stroke('<path d="M4 5.5H10a3.5 3.5 0 1 1 0 7H6.5"/><path d="M6.2 3.2 3.8 5.5l2.4 2.3"/>'),
  copy: stroke('<rect x="5.5" y="5.5" width="8" height="8" rx="1.2"/><path d="M10.5 5.5V3.7A1.2 1.2 0 0 0 9.3 2.5H3.7a1.2 1.2 0 0 0-1.2 1.2v5.6a1.2 1.2 0 0 0 1.2 1.2h1.8"/>'),
  winMin: stroke('<path d="M3.5 8.5h9"/>'),
  winClose: stroke('<path d="m4 4 8 8M12 4l-8 8"/>', 1.45),
}

export type IconName = keyof typeof icons

/** The icon in front of each sidebar page. */
export const NAV_ICONS: Record<string, IconName> = {
  play: 'play',
  settings: 'advanced',
  graphics: 'graphics',
  performance: 'performance',
  vram: 'vram',
  controls: 'controls',
  system: 'system',
  advanced: 'advanced',
  keys: 'controls',
  pc: 'shield',
  mods: 'puzzle',
  saves: 'folder',
  log: 'console',
  look: 'palette',
}
