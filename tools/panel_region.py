#!/usr/bin/env python3
"""Map a GUI-pixel rectangle of a centred mod screen to a screenshot's pixels.

The engine centres a mod screen's panel (176x166 for the machines) in the GUI
batch and draws the GUI at an integer scale, so the screenshot's pixels of a
GUI rectangle are `(panel origin + rect) * scale`. The panel origin is
`(gui size - panel size) / 2` in GUI pixels, and the scale is the screenshot's
width over the GUI width `ctl ui` reports (`GuiSize` is the framebuffer size
divided by the scale, rounded up). The screen-gauge legs of `tools/e2e.sh` use
it so a screenshot region comes from the same origin the engine draws at
instead of a hard-coded guess.

Prints `x,y,w,h` (the screenshot's pixels). `--selftest` checks the mapping
against known cases.
"""

import argparse
import sys

from PIL import Image


def parse_size(text):
    """`WxH` or the GUI size's JSON array form `[W,H]` (floats allowed)."""
    cleaned = text.strip().strip("[]")
    for separator in ("x", ","):
        if separator in cleaned:
            width, height = cleaned.split(separator)[:2]
            return int(float(width)), int(float(height))
    raise argparse.ArgumentTypeError(f"size is WxH or [W,H]: {text!r}")


def parse_rect(text):
    parts = [int(part) for part in text.split(",")]
    if len(parts) != 4:
        raise argparse.ArgumentTypeError("rect is x,y,width,height")
    return parts


def gui_scale(frame, gui):
    """The integer GUI scale: the screenshot is the GUI size times it."""
    if gui[0] <= 0 or gui[1] <= 0:
        raise ValueError(f"bad GUI size {gui}")
    return max(1, round(frame[0] / gui[0]))


def panel_origin(gui, panel):
    """The panel's top-left in GUI pixels: the engine centres it."""
    return ((gui[0] - panel[0]) // 2, (gui[1] - panel[1]) // 2)


def region(frame, gui, panel, rect):
    """The screenshot's `x, y, width, height` of a GUI rectangle of the panel."""
    scale = gui_scale(frame, gui)
    origin = panel_origin(gui, panel)
    x = (origin[0] + rect[0]) * scale
    y = (origin[1] + rect[1]) * scale
    return x, y, rect[2] * scale, rect[3] * scale


def selftest():
    assert parse_size("176x166") == (176, 166)
    assert parse_size("[427.0,240.0]") == (427, 240)
    assert parse_size("[ 640.0 , 360.0 ]") == (640, 360)
    cases = [
        # 1280x720 at scale 3: GUI 427x240 (ceil), panel origin (125, 37).
        ((1280, 720), (427, 240), (176, 166), (59, 46, 12, 52), (552, 249, 36, 156)),
        # 1280x720 at scale 2: GUI 640x360, origin (232, 97).
        ((1280, 720), (640, 360), (176, 166), (93, 48, 22, 16), (650, 290, 44, 32)),
        # 854x480 at scale 2: GUI 427x240, the same origin as the first case.
        ((854, 480), (427, 240), (176, 166), (59, 46, 12, 52), (368, 166, 24, 104)),
    ]
    for frame, gui, panel, rect, want in cases:
        got = region(frame, gui, panel, rect)
        assert got == want, f"{frame} {gui} {rect}: {got} != {want}"
    print(f"panel_region selftest: {len(cases)} cases ok")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--shot", help="the screenshot PNG (its size is the framebuffer)")
    parser.add_argument("--gui-size", type=parse_size, help="the GUI size `ctl ui` reports, WxH")
    parser.add_argument("--panel", type=parse_size, default=(176, 166), help="the screen's GUI size")
    parser.add_argument("--rect", type=parse_rect, help="the GUI rectangle x,y,w,h")
    parser.add_argument("--selftest", action="store_true")
    args = parser.parse_args(argv)
    if args.selftest:
        selftest()
        return 0
    if not args.shot or not args.gui_size or not args.rect:
        parser.error("--shot, --gui-size and --rect are required (or --selftest)")
    with Image.open(args.shot) as image:
        frame = image.size
    x, y, width, height = region(frame, args.gui_size, args.panel, args.rect)
    print(f"{x},{y},{width},{height}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
