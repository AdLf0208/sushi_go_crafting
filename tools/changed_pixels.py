#!/usr/bin/env python3
"""Count the pixels two screenshots of the same scene do not share.

Used by the board-renderer leg: an empty board and a board holding a cucumber
are the same camera, so every changed pixel in the board's region is the item
the block-entity renderer drew. The hosted e2e image installs python3-pil.

Exit 0 when the count is inside --min-changed/--max-changed, 1 otherwise (the
line printed either way carries the count and the changed bounding box).
"""

import argparse
import sys

from PIL import Image, ImageChops


def parse_region(text):
    parts = [int(part) for part in text.split(",")]
    if len(parts) != 4:
        raise argparse.ArgumentTypeError("region is x,y,width,height")
    return parts


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before")
    parser.add_argument("after")
    parser.add_argument("--region", type=parse_region, default=None)
    parser.add_argument("--threshold", type=int, default=8)
    parser.add_argument("--min-changed", type=int, default=1)
    parser.add_argument("--max-changed", type=int, default=None)
    parser.add_argument("--min-bounds-height", type=int, default=None)
    parser.add_argument("--max-bounds-height", type=int, default=None)
    # The largest mean per-channel difference the two frames may have: a pair
    # taken across the End's exposure ramp changes brightness everywhere
    # without pushing many pixels past --threshold, and its bounding box is then
    # the ramp, not the item.
    parser.add_argument("--max-mean-delta", type=float, default=None)
    # A global exposure ramp changes the whole block face, so its changed
    # bounds are tall; a drawn item is a thin band. Above this height the pair
    # is reported as an exposure ramp and the pixel bound is skipped.
    parser.add_argument("--skip-above-bounds-height", type=int, default=None)
    args = parser.parse_args(argv)

    before = Image.open(args.before).convert("RGBA")
    after = Image.open(args.after).convert("RGBA")
    if before.size != after.size:
        print(
            f"changed=unknown reason=size before={before.size} after={after.size}",
            file=sys.stderr,
        )
        return 1
    if args.region is not None:
        x, y, width, height = args.region
        box = (x, y, x + width, y + height)
        if box[0] < 0 or box[1] < 0 or box[2] > before.size[0] or box[3] > before.size[1]:
            print(f"changed=unknown reason=region {args.region} outside {before.size}", file=sys.stderr)
            return 1
        before = before.crop(box)
        after = after.crop(box)

    difference = ImageChops.difference(before, after)
    pixels = difference.load()
    changed = 0
    left = top = None
    right = bottom = 0
    total = [0, 0, 0]
    for y in range(difference.size[1]):
        for x in range(difference.size[0]):
            pixel = pixels[x, y]
            total = [total[i] + pixel[i] for i in range(3)]
            if max(pixel) > args.threshold:
                changed += 1
                left = x if left is None else min(left, x)
                top = y if top is None else min(top, y)
                right = max(right, x)
                bottom = max(bottom, y)

    pixels_total = difference.size[0] * difference.size[1]
    mean_delta = max(part / pixels_total for part in total) if pixels_total else 0.0
    bounds = "none" if left is None else f"{left},{top},{right - left + 1},{bottom - top + 1}"
    region = "full" if args.region is None else ",".join(str(part) for part in args.region)
    print(
        f"changed={changed} region={region} threshold={args.threshold} bounds={bounds} "
        f"mean_delta={mean_delta:.2f} size={before.size[0]}x{before.size[1]}"
    )
    if args.max_mean_delta is not None and mean_delta > args.max_mean_delta:
        print(
            f"mean delta {mean_delta:.2f} is above the maximum {args.max_mean_delta}",
            file=sys.stderr,
        )
        return 1
    height = 0 if top is None else bottom - top + 1
    if (
        args.skip_above_bounds_height is not None
        and height > args.skip_above_bounds_height
    ):
        print(
            f"EXPOSURE_RAMP bounds_height={height} is above "
            f"{args.skip_above_bounds_height}: the frame bound is skipped"
        )
        return 0
    if changed < args.min_changed:
        print(f"changed {changed} is below the minimum {args.min_changed}", file=sys.stderr)
        return 1
    if args.max_changed is not None and changed > args.max_changed:
        print(f"changed {changed} is above the maximum {args.max_changed}", file=sys.stderr)
        return 1
    if args.min_bounds_height is not None and height < args.min_bounds_height:
        print(
            f"bounds height {height} is below the minimum {args.min_bounds_height}",
            file=sys.stderr,
        )
        return 1
    if args.max_bounds_height is not None and height > args.max_bounds_height:
        print(
            f"bounds height {height} is above the maximum {args.max_bounds_height}",
            file=sys.stderr,
        )
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
