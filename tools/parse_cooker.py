#!/usr/bin/env python3
"""Parse `/sushigocrafting rice_cooker X Y Z` into shell assignments for the e2e.

The line this port prints (`runtime::rice_summary`):
  sushigocrafting:rice_cooker at 207 101 4: inputs=2/4
  fluid=minecraft:water 1000/8000 mB progress=0/100 burn=1600
  next=sushigocrafting:cooked_rice
(one line). `fluid=none` is an empty tank (0 mB); `burn` is the saved burn in
ticks (a batch costs 200, so a coal's 1,600 are the jar's 8 batches); `next` is
`none` unless a batch can start.
"""
import re
import sys

LINE = re.compile(
    r"^(?P<block>\S+) at (?P<x>-?\d+) (?P<y>-?\d+) (?P<z>-?\d+): "
    r"inputs=(?P<filled>\d+)/(?P<slots>\d+) "
    r"fluid=(?P<fluid>\S+) (?P<mb>\d+)/(?P<cap>\d+) mB "
    r"progress=(?P<progress>\d+)/(?P<per>\d+) "
    r"burn=(?P<burn>\d+) "
    r"next=(?P<next>\S+)$"
)


def main():
    text = " ".join(sys.argv[1:]).strip()
    match = LINE.match(text)
    if not match:
        print("ok=0")
        return 1
    fields = match.groupdict()
    print("ok=1")
    print(f"BLOCK={fields['block']}")
    print(f"FILLED={fields['filled']}")
    print(f"SLOTS={fields['slots']}")
    print(f"FLUID={fields['fluid']}")
    print(f"MB={fields['mb']}")
    print(f"CAP={fields['cap']}")
    print(f"PROGRESS={fields['progress']}")
    print(f"PER={fields['per']}")
    print(f"BURN={fields['burn']}")
    print(f"NEXT={fields['next']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
