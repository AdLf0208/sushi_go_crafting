#!/usr/bin/env python3
"""The cutting board's random tilt, Java's way: an independent oracle for the e2e.

`CuttingBoardRenderer` seeds `new java.util.Random(clicks + pos.asLong())` and
turns the item by `random.nextInt(15) - random.nextInt(15)` degrees. This
re-implements Java's `Random` (the 48-bit LCG) and `BlockPos.asLong` from their
specifications in Python, so the harness compares the port against something
that is not the port.

Usage: tilt_expected.py CLICKS X Y Z  ->  prints the tilt in degrees.
"""

import sys


class JavaRandom:
    """`java.util.Random`: the 48-bit LCG, as the JDK documents it."""

    MASK = (1 << 48) - 1
    MULTIPLIER = 0x5DEECE66D
    ADDEND = 0xB

    def __init__(self, seed):
        # (seed ^ multiplier) & ((1 << 48) - 1), on the seed's low 48 bits.
        self.seed = (seed ^ self.MULTIPLIER) & self.MASK

    def next(self, bits):
        self.seed = (self.seed * self.MULTIPLIER + self.ADDEND) & self.MASK
        return self.seed >> (48 - bits)

    def next_int(self, bound):
        if bound & (bound - 1) == 0:
            return (bound * self.next(31)) >> 31
        while True:
            bits = self.next(31)
            value = bits % bound
            if bits - value + (bound - 1) < (1 << 31):
                return value


def as_long(x, y, z):
    """`BlockPos.asLong`: x in the top 26 bits, z in the middle 26, y in the low 12."""
    value = ((x & 0x3FFFFFF) << 38) | ((z & 0x3FFFFFF) << 12) | (y & 0xFFF)
    return value - (1 << 64) if value >= (1 << 63) else value


def tilt(clicks, x, y, z):
    """The board item's tilt in degrees: `nextInt(15) - nextInt(15)`."""
    random = JavaRandom((clicks + as_long(x, y, z)) & ((1 << 64) - 1))
    return random.next_int(15) - random.next_int(15)


if __name__ == "__main__":
    if len(sys.argv) != 5:
        print(__doc__.strip().splitlines()[-1], file=sys.stderr)
        sys.exit(2)
    clicks, x, y, z = (int(value) for value in sys.argv[1:5])
    print(tilt(clicks, x, y, z))
