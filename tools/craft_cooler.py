#!/usr/bin/env python3
"""Craft the cooler box's own recipe in a real table.

Called by `tools/e2e.sh` with the open game's control socket. The recipe is the
jar's `data/sushigocrafting/recipe/cooler_box.json`
(`IGI`/`IFI`/`III` with `I` = `minecraft:snow_block`, `G` =
`minecraft:iron_trapdoor`, `F` = `#c:chests`), re-spelled for 26.3 by
`tools/assemble_content.py`. The `#c:chests` tag is declared by the port's own
content (a bare 26.3 pack has no `c:` tags; packs merge them), so a vanilla chest
satisfies it. Uses the harness's crafting grid (`ctl screen`: slots 100-108
row-major, result 200), gives the ingredients and asserts, in this order:

1. the same ingredients with the chest where a snow block belongs and a snow
   block where the chest belongs craft nothing - the control, so an empty result
   is the recipe's answer and not a dead grid;
2. seven snow blocks, one iron trapdoor and one chest in the declared pattern
   craft exactly one `sushigocrafting:cooler_box`; the result is shift-clicked
   into the inventory and the counts are read back, so the assertion covers the
   output id, its count and that the grid was consumed.

The table is replaced before each case, so an untaken result cannot leak into
the next grid. Exits 1 with the observed result on the first mismatch.
"""
import json
import subprocess
import sys

# `IGI` / `IFI` / `III` row-major over slots 100..108.
SNOW_SLOTS = ["100", "102", "103", "105", "106", "107", "108"]
TRAPDOOR_SLOT = ["101"]
CHEST_SLOT = ["104"]
# The control: the chest where a snow block belongs, and snow where the chest was.
WRONG_CHEST_SLOT = ["102"]
WRONG_SNOW_SLOTS = ["104"]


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
        ("minecraft:snow_block", 7),
        ("minecraft:iron_trapdoor", 1),
        ("minecraft:chest", 1),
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
    # cooler box must be left in the inventory for the caller's own legs.
    expect_empty(
        "the same ingredients with the chest and a snow block swapped",
        [
            ("minecraft:snow_block", WRONG_SNOW_SLOTS),
            ("minecraft:chest", WRONG_CHEST_SLOT),
            ("minecraft:iron_trapdoor", TRAPDOOR_SLOT),
            ("minecraft:snow_block", SNOW_SLOTS),
        ],
    )
    expect(
        "7 snow, 1 iron trapdoor, 1 chest in the declared pattern",
        [
            ("minecraft:snow_block", SNOW_SLOTS),
            ("minecraft:iron_trapdoor", TRAPDOOR_SLOT),
            ("minecraft:chest", CHEST_SLOT),
        ],
        "sushigocrafting:cooler_box",
        1,
    )

    run("close")
    wait(3)
    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        raise SystemExit(1)
    print(
        "recipe PASS: the carried cooler box recipe crafts exactly one "
        "sushigocrafting:cooler_box from 7 snow blocks, an iron trapdoor and a "
        "chest, and consumes them; the same ingredients in another pattern craft "
        "nothing"
    )


if __name__ == "__main__":
    main()
