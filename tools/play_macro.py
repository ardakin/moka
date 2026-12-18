#!/usr/bin/env python3
# Moka: replay a comacro profile once on a virtual Xbox 360 pad, for repeatable A/B runs.
# SPDX-License-Identifier: GPL-3.0-or-later
#
#   python tools\play_macro.py <profile.json> [--duration SECONDS] [--delay SECONDS]
#
# Needs the ViGEmBus driver and `pip install vgamepad`. Plays the recorded frames one time (comacro's
# own player loops forever), then releases every control and exits. Frame format and axis/button
# numbering follow comacro (github.com/ardakin/comacro), app.py.
import argparse
import json
import sys
import time

import vgamepad as vg

BUTTONS = {
    0: vg.XUSB_BUTTON.XUSB_GAMEPAD_A,
    1: vg.XUSB_BUTTON.XUSB_GAMEPAD_B,
    2: vg.XUSB_BUTTON.XUSB_GAMEPAD_X,
    3: vg.XUSB_BUTTON.XUSB_GAMEPAD_Y,
    4: vg.XUSB_BUTTON.XUSB_GAMEPAD_LEFT_SHOULDER,
    5: vg.XUSB_BUTTON.XUSB_GAMEPAD_RIGHT_SHOULDER,
    6: vg.XUSB_BUTTON.XUSB_GAMEPAD_BACK,
    7: vg.XUSB_BUTTON.XUSB_GAMEPAD_START,
    8: vg.XUSB_BUTTON.XUSB_GAMEPAD_LEFT_THUMB,
    9: vg.XUSB_BUTTON.XUSB_GAMEPAD_RIGHT_THUMB,
}
LX, LY, RX, RY, LT, RT = 0, 1, 2, 3, 4, 5


def apply(pad, frame):
    buttons, axes, hats = frame.get("buttons", []), frame.get("axes", []), frame.get("hats", [])
    pad.reset()
    for i, down in enumerate(buttons):
        if down and i in BUTTONS:
            pad.press_button(button=BUTTONS[i])
    if hats:
        hx, hy = hats[0]
        if hy == 1:
            pad.press_button(button=vg.XUSB_BUTTON.XUSB_GAMEPAD_DPAD_UP)
        elif hy == -1:
            pad.press_button(button=vg.XUSB_BUTTON.XUSB_GAMEPAD_DPAD_DOWN)
        if hx == -1:
            pad.press_button(button=vg.XUSB_BUTTON.XUSB_GAMEPAD_DPAD_LEFT)
        elif hx == 1:
            pad.press_button(button=vg.XUSB_BUTTON.XUSB_GAMEPAD_DPAD_RIGHT)

    def axis(i):
        return axes[i] if i < len(axes) else 0.0

    def trigger(i):
        return int(max(0, min(255, (axis(i) + 1.0) / 2.0 * 255))) if i < len(axes) else 0

    pad.left_joystick_float(x_value_float=axis(LX), y_value_float=-axis(LY))
    pad.right_joystick_float(x_value_float=axis(RX), y_value_float=-axis(RY))
    pad.left_trigger(value=trigger(LT))
    pad.right_trigger(value=trigger(RT))
    pad.update()


def play(pad, profile, duration=0.0, delay=0.0):
    """Replays the profile once on an existing pad, so one pad can serve a whole run (a pad that
    disappears between macros makes the game show 'controller disconnected')."""
    with open(profile, encoding="utf-8") as fh:
        frames = json.load(fh)["frames"]
    if not frames:
        raise SystemExit("profile has no frames")
    time.sleep(delay)
    t0 = time.perf_counter()
    try:
        for f in frames:
            if duration and f["timestamp"] > duration:
                break
            wait = t0 + f["timestamp"] - time.perf_counter()
            if wait > 0:
                time.sleep(wait)
            apply(pad, f)
    finally:
        pad.reset()
        pad.update()
    return len(frames), time.perf_counter() - t0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("profile")
    ap.add_argument("--duration", type=float, default=0, help="stop after this many seconds (0 = whole profile)")
    ap.add_argument("--delay", type=float, default=0, help="wait this long before the first frame")
    a = ap.parse_args()
    n, secs = play(vg.VX360Gamepad(), a.profile, a.duration, a.delay)
    print(f"played {n} frames in {secs:.1f} s")


if __name__ == "__main__":
    main()
