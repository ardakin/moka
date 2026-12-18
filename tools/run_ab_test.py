#!/usr/bin/env python3
# Moka: one unattended A/B run of the engine: reset the save, set an option, start the game,
# drive the menu and a fixed route with comacro profiles, stop the game, archive and summarise the log.
# SPDX-License-Identifier: GPL-3.0-or-later
#
#   python tools\run_ab_test.py --label kept512 --option kept_textures=512
#   python tools\run_ab_test.py --label base                      (no option change)
#
# Needs: Moka-0.1 closed, ViGEmBus + vgamepad, tools\play_macro.py, the baseline save folder and the two
# comacro profiles (menu path and route). The PC must stay unlocked and the game window in front:
# the virtual pad only reaches the focused window.
import argparse
import hashlib
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

MOKA = Path(r"C:\Games\Moka-0.1")
BASELINE = Path(r"C:\Games\_ab-baseline-save2")
PROFILES = Path(r"C:\Dev\comacro\profiles")
ARCHIVE = Path(r"C:\Games\_ab-logs")
sys.path.insert(0, str(Path(__file__).parent))
LOG = MOKA / "logs" / "play.log.err"  # launch.ps1 sends the engine log (stderr) here
SAVES = MOKA / "data" / "7952987A" / "saves"
ANSI = re.compile(r"\x1b\[[0-9;]*m")
FPS = re.compile(r"host: ([0-9.]+) fps.*?\(([0-9.]+) ms preparing.*?; ([0-9.]+) ms on the GPU.*?, (\d+) draws/frame")


def tree_hash(root):
    out = {}
    for p in sorted(Path(root).rglob("*")):
        if p.is_file():
            out[str(p.relative_to(root))] = hashlib.sha256(p.read_bytes()).hexdigest()
    return out


def procs():
    r = subprocess.run(["tasklist", "/fo", "csv", "/nh"], capture_output=True, text=True)
    return [l.split('","')[0].strip('"').lower() for l in r.stdout.splitlines()]


def reset_save():
    if SAVES.exists():
        shutil.rmtree(SAVES)
    shutil.copytree(BASELINE, SAVES)
    if tree_hash(BASELINE) != tree_hash(SAVES):
        sys.exit("save reset failed: hashes differ")


def set_option(kv):
    key, val = kv.split("=", 1)
    p = MOKA / "options.ini"
    text = p.read_text(encoding="utf-8")
    new, n = re.subn(rf"(?m)^{re.escape(key)}\s*=.*$", f"{key} = {val}", text)
    if n != 1:
        sys.exit(f"option {key} not found exactly once in options.ini")
    p.write_text(new, encoding="utf-8", newline="")


def fps_lines():
    if not LOG.exists():
        return []
    out = []
    for line in ANSI.sub("", LOG.read_text(encoding="utf-8", errors="replace")).splitlines():
        m = FPS.search(line)
        if m:
            out.append((float(m[1]), float(m[2]), float(m[3]), int(m[4])))
    return out


def tap(pad, button, hold=0.12, after=0.5):
    pad.press_button(button=button)
    pad.update()
    time.sleep(hold)
    pad.release_button(button=button)
    pad.update()
    time.sleep(after)


def summarise(rows):
    heavy = [r for r in rows if r[3] > 3000]
    if not heavy:
        return "no heavy-scene windows"
    n = len(heavy)
    mean = lambda i: sum(r[i] for r in heavy) / n
    return (f"heavy windows {n}: mean fps {mean(0):.2f}, prep {mean(1):.2f} ms, gpu {mean(2):.2f} ms, "
            f"below 29: {sum(r[0] < 29 for r in heavy)}, below 25: {sum(r[0] < 25 for r in heavy)}, "
            f"min {min(r[0] for r in heavy):.1f}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--label", required=True)
    ap.add_argument("--option", action="append", default=[], help="key=value written into options.ini")
    ap.add_argument("--menu", default="gtaMENU2")
    ap.add_argument("--settle", type=float, default=10, help="seconds to wait after the world is up")
    ap.add_argument("--route", default="gtaTEST1")
    ap.add_argument("--route-seconds", type=float, default=0.0)
    a = ap.parse_args()

    busy = [p for p in procs() if p in ("larp.exe", "larp-znver5.exe", "moka-launcher.exe", "larp-launcher.exe")]
    if busy:
        sys.exit(f"close first: {busy}")
    reset_save()
    for kv in a.option:
        set_option(kv)

    import play_macro as pm
    import vgamepad as vg
    # One pad for the whole run, created before the game starts: a pad that vanishes between macros
    # makes the game stop on "controller disconnected".
    pad = vg.VX360Gamepad()
    pad.update()
    before = LOG.stat().st_mtime if LOG.exists() else 0
    t_start = time.time()
    shell = subprocess.Popen(
        ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(MOKA / "bin" / "launch.ps1"),
         "-NoAutoPreset", "-SeriesS"], cwd=str(MOKA), creationflags=subprocess.CREATE_NO_WINDOW)
    print("launch.ps1 pid", shell.pid, flush=True)
    rows = []
    try:
        deadline = time.time() + 180
        while time.time() < deadline:
            if LOG.exists() and LOG.stat().st_mtime > before and fps_lines():
                break
            time.sleep(1)
        else:
            sys.exit("game did not start")
        print(f"game up after {time.time() - t_start:.0f} s; menu macro (ends on the load list)", flush=True)
        pm.play(pad, str(PROFILES / f"{a.menu}.json"))
        # the macro leaves the cursor on the right slot ("Car Service (43%)", 03:20): load, then confirm
        n0 = len(fps_lines())
        tap(pad, vg.XUSB_BUTTON.XUSB_GAMEPAD_A, after=2.0)
        tap(pad, vg.XUSB_BUTTON.XUSB_GAMEPAD_A, after=0.5)
        print("load confirmed; waiting for the world", flush=True)
        # the load shows as a black screen (few draws), then the world streams in (thousands of draws)
        deadline = time.time() + 150
        black = False
        while time.time() < deadline:
            rows = fps_lines()[n0:]
            if any(r[3] < 200 for r in rows[1:]):
                black = True
            if black and len(rows) >= 2 and rows[-1][3] > 3000 and rows[-2][3] > 3000:
                break
            time.sleep(2)
        else:
            sys.exit("world did not load")
        time.sleep(a.settle)
        print("world loaded; route macro", flush=True)
        n1 = len(fps_lines())
        pm.play(pad, str(PROFILES / f"{a.route}.json"), duration=a.route_seconds)
        time.sleep(6)
        rows = fps_lines()[n1:]
    finally:
        # launch.ps1 moves play.log.err into play.log when the game ends: keep a copy first
        snapshot = LOG.read_bytes() if LOG.exists() else b""
        subprocess.run(["taskkill", "/f", "/im", "larp-znver5.exe"], capture_output=True)
        subprocess.run(["taskkill", "/f", "/im", "larp.exe"], capture_output=True)
        time.sleep(3)
    dest = ARCHIVE / a.label
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "play.log").write_bytes(snapshot)  # the engine log, named play.log so the other analysis scripts read it
    shutil.copy2(MOKA / "options.ini", dest / "options.ini")
    print(f"[{a.label}] {summarise(rows)}")
    print("log archived in", dest)
    # the game autosaves during a run: put the baseline back so the saves menu never shows a run's autosave
    reset_save()
    print("saves put back to the baseline")


if __name__ == "__main__":
    main()
