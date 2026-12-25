#!/usr/bin/env python3
"""Craft the rice cooker's own recipe in a real table.

Called by `tools/e2e.sh` with the open game's control socket. The recipe is the
jar's `data/sushigocrafting/recipe/rice_cooker.json`
(`IGI`/`IFI`/`IRI` with `I` = `#c:ingots/iron`, `G` =
`minecraft:light_weighted_pressure_plate`, `F` = `minecraft:furnace`, `R` =
`minecraft:redstone`), re-spelled for 26.3 by `tools/assemble_content.py`. The
`#c:ingots/iron` tag is declared by the port's own content (a bare 26.3 pack has
no `c:` tags; packs merge them), so iron ingots satisfy it. Uses the harness's
crafting grid (`ctl screen`: slots 100-108 row-major, result 200), gives the
ingredients and asserts, in this order:

1. the same ingredients with the furnace where an iron ingot belongs craft
   nothing - the control, so an empty result is the recipe's answer and not a
   dead grid;
2. six iron ingots, one pressure plate, one furnace and one redstone in the
   declared pattern craft exactly one `sushigocrafting:rice_cooker`; the result
   is shift-clicked into the inventory and the counts are read back, so the
   assertion covers the output id, its count and that the grid was consumed.

The table is replaced before each case, so an untaken result cannot leak into
the next grid. Exits 1 with the observed result on the first mismatch.
"""
import json
import subprocess
import sys

# `IGI` / `IFI` / `IRI` row-major over slots 100..108.
IRON_SLOTS = ["100", "102", "103", "105", "106", "108"]
PLATE_SLOT = ["101"]
FURNACE_SLOT = ["104"]
REDSTONE_SLOT = ["107"]
# The control: the furnace where an iron ingot belongs, and iron where it was.
WRONG_FURNACE_SLOT = ["103"]
WRONG_IRON_SLOTS = ["104"]


def main():
    sock, ctl, x, y, z = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]

    def run(*args):
        out = subprocess.run(
            [ctl, "--socket", sock, "--timeout", "30", *args],
            text=True,
            capture_output=True,
        )
        try:
            return json.loads(out.stdout)
        except json.JSONDecodeError:
            raise SystemExit(f"ctl {' '.join(args)}: {out.stdout}{out.stderr}")

    def wait(ticks=4):
        run("wait", str(ticks))

    def slots():
        screen = run("screen")
        if "slots" not in screen:
            raise SystemExit(f"no menu is open: {screen}")
        return screen["slots"]

    def find(item):
        for slot in slots():
            if slot.get("item") == item:
                return slot["slot"]
        raise SystemExit(f"missing ingredient {item} in the inventory")

    def result():
        stack = [s for s in slots() if s["slot"] == 200]
        if not stack or not stack[0].get("item"):
            return None
        return stack[0]

    def place(item, targets):
        slot = find(item)
        run("click-slot", str(slot))
        wait(1)
        for target in targets:
            run("click-slot", str(target), "right")
            wait(1)
        run("click-slot", str(slot))
        wait(2)

    def setup(items):
        try:
            run("close")
        except SystemExit:
            pass
        wait(5)
        run("setblock", x, y, z, "minecraft:air")
        run("setblock", x, y, z, "minecraft:crafting_table")
        wait(2)
        run("command", f"tp @s {float(x) - 0.5} {y} {float(z) + 0.5}")
        wait(3)
        run("command", "clear @s")
        for item, count in items:
            run("give", item, str(count))
        wait(3)
        run("interact", x, y, z)
        wait(5)
        for _ in range(10):
            screen = run("screen")
            if "slots" in screen:
                return
            wait(2)
        raise SystemExit(f"the crafting table did not open a menu: {screen}")

    def counts():
        return run("inventory").get("counts", {})

    ingredients = [
        ("minecraft:iron_ingot", 6),
        ("minecraft:light_weighted_pressure_plate", 1),
        ("minecraft:furnace", 1),
        ("minecraft:redstone", 1),
    ]
    failures = []

    def expect(label, placements, want_item, want_count):
        setup(ingredients)
        for item, targets in placements:
            place(item, targets)
        got = result()
        print(f"{label} ->", json.dumps(got))
        if not got or got.get("item") != want_item or got.get("count") != want_count:
            failures.append(f"{label}: expected {want_count} {want_item}, got {got}")
            return
        run("click-slot", "200", "shift")
        wait(3)
        run("close")
        wait(3)
        got_counts = counts()
        print("  inventory after taking it ->", json.dumps(got_counts))
        if got_counts.get(want_item, 0) != want_count:
            failures.append(
                f"{label}: the inventory holds {got_counts.get(want_item, 0)} {want_item}, "
                f"expected {want_count}"
            )
        for item, _ in ingredients:
            if got_counts.get(item, 0) != 0:
                failures.append(
                    f"{label}: {got_counts.get(item, 0)} {item} left, so the grid was not consumed"
                )

    def expect_empty(label, placements):
        setup(ingredients)
        for item, targets in placements:
            place(item, targets)
        got = result()
        print(f"{label} ->", json.dumps(got))
        if got is not None:
            failures.append(f"{label}: control crafted {got.get('count')} {got.get('item')}")

    # The control first: every case starts with `clear @s`, and the crafted
    # cooker must be left in the inventory for the caller's own legs.
    expect_empty(
        "the same ingredients with the furnace where an iron ingot goes",
        [
            ("minecraft:iron_ingot", WRONG_IRON_SLOTS),
            ("minecraft:furnace", WRONG_FURNACE_SLOT),
            ("minecraft:light_weighted_pressure_plate", PLATE_SLOT),
            ("minecraft:redstone", REDSTONE_SLOT),
        ],
    )
    expect(
        "6 iron, 1 pressure plate, 1 furnace, 1 redstone in the declared pattern",
        [
            ("minecraft:iron_ingot", IRON_SLOTS),
            ("minecraft:light_weighted_pressure_plate", PLATE_SLOT),
            ("minecraft:furnace", FURNACE_SLOT),
            ("minecraft:redstone", REDSTONE_SLOT),
        ],
        "sushigocrafting:rice_cooker",
        1,
    )

    run("close")
    wait(3)
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        raise SystemExit(1)
    print(
        "recipe PASS: the carried rice cooker recipe crafts exactly one "
        "sushigocrafting:rice_cooker from 6 iron ingots, a light weighted pressure "
        "plate, a furnace and redstone, and consumes them; the same ingredients in "
        "another pattern craft nothing"
    )


if __name__ == "__main__":
    main()
