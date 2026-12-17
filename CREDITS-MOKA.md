# Moka credits

Moka is free software under the GNU General Public License v3.0 or later (see `LICENSE`).
It stands on the work of these projects:

- **larp-more-better (LMB)**: the engine Moka is built on.
  https://github.com/larp-more-better/larp-more-better, tag `v0.6.3` (engine commit `e605cbd`).
  GPL-3.0. See `CREDITS.md` for LMB's own credits.
- **larp-frontier** by CuddlyBlanket: the base of LMB.
  https://git.gtahub.st/cuddlyblanket/larp-frontier. GPL-3.0-or-later.
- **Larp**: the Xbox Series to PC compatibility layer that larp-frontier and VODKA grew from.
- **VODKA** by skuza-oss: the Moka launcher (`moka-launcher/`) is VODKA's launcher, taken from
  https://github.com/skuza-oss/vodka at tag `v0.7.7` (commit `6a4f304a73eb96a7ba3504a956ec93f4d6527614`),
  then adapted to drive the LMB engine. GPL-3.0-or-later.
  `moka-launcher/src-tauri/vendor/vodka/` holds files from that same VODKA commit that the launcher
  code reads at build time.
