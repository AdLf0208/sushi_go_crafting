#!/usr/bin/env python3
"""Parse `/sushigocrafting roller X Y Z` into shell assignments for the e2e.

The line this port prints (`runtime::roller_summary`):
  sushigocrafting:roller at 205 101 16: type=maki progress=0
  weights=0,0,0,0,0,0 slots=0:sushigocrafting:nori_sheets x1=0,... spices=0:none,1:none
  next=sushigocrafting:salmon_maki
(one line). Every ingredient slot is emitted as `S<index>_ITEM`,
`S<index>_COUNT` and `S<index>_AMOUNT` (an empty slot as `none`, 0, 0), and every
spice slot as `SP<index>_ITEM` and `SP<index>_COUNT`, so an assertion can name
any slot.
"""
import re
import sys

SLOTS = 6
SPICES = 2

LINE = re.compile(
    r"^(?P<block>\S+) at (?P<x>-?\d+) (?P<y>-?\d+) (?P<z>-?\d+): "
    r"type=(?P<type>\S+) progress=(?P<progress>\d+) "
    r"weights=(?P<weights>[\d,]+) "
    r"slots=(?P<slots>.+?) "
    r"spices=(?P<spices>\S+) "
    r"next=(?P<next>\S+)$"
)
SLOT = re.compile(r"^(?P<index>\d+):(?P<item>\S+) x(?P<count>\d+)=(?P<amount>\d+)$")
SPICE = re.compile(r"^(?P<index>\d+):(?P<item>\S+)(?:=(?P<count>\d+))?$")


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
            held[int(slot.group("index"))] = (
                slot.group("item"),
                int(slot.group("count")),
                int(slot.group("amount")),
            )
    spice = {}
    for entry in fields["spices"].split(","):
        row = SPICE.match(entry)
        if not row:
            print("ok=0")
            return 1
        if row.group("item") != "none":
            spice[int(row.group("index"))] = (row.group("item"), int(row.group("count") or 0))
    print("ok=1")
    print(f"BLOCK={fields['block']}")
    print(f"TYPE={fields['type']}")
    print(f"PROGRESS={fields['progress']}")
    print(f"WEIGHTS={fields['weights']}")
    print(f"NEXT={fields['next']}")
    for index in range(SLOTS):
        item, count, amount = held.get(index, ("none", 0, 0))
        print(f"S{index}_ITEM={item}")
        print(f"S{index}_COUNT={count}")
        print(f"S{index}_AMOUNT={amount}")
    for index in range(SPICES):
        item, count = spice.get(index, ("none", 0))
        print(f"SP{index}_ITEM={item}")
        print(f"SP{index}_COUNT={count}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
