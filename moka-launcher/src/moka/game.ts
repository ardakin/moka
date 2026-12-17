// SPDX-License-Identifier: GPL-3.0-or-later
// The running game and the crash card (as VODKA's Play card has them): what the backend reports
// about the last run, and the small pieces the card is drawn from.

export interface Crash {
  id: string
  code: number
  module: string | null
  error: string | null
  likely: boolean
  steps: string[]
  /** Changes with every run. */
  run: number
}

export interface GameStatus {
  running: boolean
  crash: Crash | null
}

export const hexCode = (code: number) => '0x' + (code >>> 0).toString(16).toUpperCase().padStart(8, '0')

/** Plain text for a bug report: what the card shows, plus the evidence. */
export function crashReport(crash: Crash, cause: string): string {
  return [
    `Moka v0.1 crash: ${cause}`,
    `exit: ${hexCode(crash.code)}${crash.module ? ` · ${crash.module}` : ''}`,
    crash.error ? `last error: ${crash.error}` : '',
  ]
    .filter(Boolean)
    .join('\n')
}

/** The card shows until the player dismisses that run's crash. */
export function showCrash(crash: Pick<Crash, 'run'> | null, dismissedRun: number): boolean {
  return Boolean(crash && crash.run !== dismissedRun)
}
