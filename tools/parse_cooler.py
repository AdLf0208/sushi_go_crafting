#!/usr/bin/env python3
"""Parse `/sushigocrafting cooler X Y Z` into shell assignments for the e2e.

The line this port prints (`runtime::cooler_summary`):
  sushigocrafting:cooler_box at 203 101 12: filled=2
  slots=0:sushigocrafting:cheese=150,1:sushigocrafting:cheese=200
(one line). `filled` counts occupied slots and `slots=none` is an empty box. Each occupied slot is emitted as `S<index>_ITEM`
and `S<index>_AMOUNT`; every slot of the twenty is emitted, an empty one as
`S<index>_ITEM=none S<index>_AMOUNT=0`, so an assertion can name any slot.
"""
import re
import sys

SLOTS = 20

LINE = re.compile(
    r"^(?P<block>\S+) at (?P<x>-?\d+) (?P<y>-?\d+) (?P<z>-?\d+): "
    r"filled=(?P<filled>\d+) "
    r"slots=(?P<slots>\S+)$"
)
SLOT = re.compile(r"^(?P<index>\d+):(?P<item>\S+)=(?P<amount>\d+)$")


def main():
    text = " ".join(sys.argv[1:]).strip()
    match = LINE.match(text)
    if not match:
        print("ok=0")
        return 1
    fields = match.groupdict()
    held = {}
    if fields["slots"] != "none":
        for entry in fields["slots"].split(","):
            slot = SLOT.match(entry)
            if not slot:
                print("ok=0")
                return 1
            held[int(slot.group("index"))] = (slot.group("item"), int(slot.group("amount")))
    print("ok=1")
    print(f"BLOCK={fields['block']}")
    print(f"FILLED={fields['filled']}")
    for index in range(SLOTS):
        item, amount = held.get(index, ("none", 0))
        print(f"S{index}_ITEM={item}")
        print(f"S{index}_AMOUNT={amount}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
