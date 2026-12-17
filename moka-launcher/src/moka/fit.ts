// SPDX-License-Identifier: GPL-3.0-or-later
// Approximate VRAM fit for the settings page. The costs and the 88% / 0.55 GB rules are VODKA's
// (skuza-oss/vodka, launcher/src/budget.ts), mapped onto LMB's setting names. It is an estimate:
// the last session's log (VRAM section) is what the game really used.

/** A setting's effective value: what is written, or its default. */
export type ValueOf = (file: 'options' | 'settings', key: string) => string

export interface FitSegment { id: string; gb: number }
export interface Fit {
  verdict: 'fits' | 'tight' | 'over'
  estimated_gb: number
  budget_gb: number
  headroom_gb: number
  segments: FitSegment[]
}

const TIGHT = 55 // hundredths of a GB

/** VODKA's output cost: 0 at 1080p, +0.50 GB at 1440p, then +0.60 GB per 4.6 Mpx. */
function outputCost(output: string): number {
  if (!/^\d+x\d+$/.test(output)) return 0
  const [w, h] = output.split('x').map(Number)
  const pixels = w * h
  return pixels <= 3_686_400
    ? Math.round(Math.max(0, pixels - 2_073_600) * 50 / 1_612_800)
    : 50 + Math.round((pixels - 3_686_400) * 60 / 4_608_000)
}

/** Megabytes (MiB) to hundredths of a GiB. */
const hundredths = (mb: number) => Math.round(mb * 100 / 1024)

/**
 * gpuMb: the card's total memory (nvidia-smi); null hides the bar.
 * budgetMb: the usable budget the game reported in the last session, if there is one.
 */
export function estimateFit(value: ValueOf, gpuMb: number | null, budgetMb: number | null): Fit | null {
  if (!gpuMb) return null
  const segments: FitSegment[] = []
  let estimate = 0
  const add = (id: string, cost: number) => {
    if (!cost) return
    estimate += cost
    segments.push({ id, gb: cost / 100 })
  }
  // launch.ps1 starts cards of 8.5 GB or less as a Series S.
  const seriesS = gpuMb <= 8704
  add(seriesS ? 'series-s' : 'series-x', seriesS ? 540 : 570)
  add('resolution', outputCost(value('settings', 'resolution')))
  // gpuMb comes from nvidia-smi, so the card is NVIDIA's.
  const up = value('settings', 'upscaler')
  const dlss = ['default', 'dlss', 'dlss-rr'].includes(up)
  if (up === 'dlss-rr') add('ray_reconstruction', 90)
  const fg = value('settings', 'frame_generation')
  add('frame_generation', fg === '2x' ? 45 : fg === '3x' ? 60 : ['4x', '5x', '6x'].includes(fg) ? 75 : 0)
  const warp = ['native', 'ngx', 'on'].includes(value('options', 'reflex2')) || value('options', 'frame_warp') === 'on'
  if (dlss && warp) add('frame_warp', 25)
  const mode = value('settings', 'upscaler_mode')
  if (dlss) add('upscaler_mode', mode === 'quality' ? 15 : mode === 'ultra quality' ? 30 : mode === 'native' ? 45 : 0)

  const budget = budgetMb ? hundredths(budgetMb) : Math.round(hundredths(gpuMb) * 88 / 100)
  const verdict = estimate >= budget ? 'over' : estimate + TIGHT >= budget ? 'tight' : 'fits'
  return {
    verdict,
    estimated_gb: estimate / 100,
    budget_gb: budget / 100,
    headroom_gb: Math.max(0, budget - estimate) / 100,
    segments,
  }
}
