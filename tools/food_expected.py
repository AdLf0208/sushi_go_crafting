#!/usr/bin/env python3
"""The jar's `FoodItem.Info` arithmetic, transcribed by hand from the Java.

An independent oracle for `tools/e2e.sh`: the tables are read off
`api/impl/FoodIngredient.java` and `api/impl/FoodType.java`, and the arithmetic
is Java's (every float step rounded to f32, every int cast truncating). It
shares no code with the port's `src/runtime.rs`, so a disagreement is a real
one.

    food_expected.py --food sushigocrafting:salmon_maki --weights 1,3,-1 \
        [--spices soy_sauce,wasabi] --field hunger|saturation|nutrition|effects
"""

import argparse
import struct
import sys

# name: (hunger, saturation, effect) with effect ("add", id, seconds, level),
# ("modify", time, level) or None (`FoodIngredient.java`).
INGREDIENTS = {
    "empty": (0, 0, None),
    "rice": (0, 2, ("modify", 1.75, 0)),
    "nori": (1, 1, None),
    "tuna": (3, 1, ("add", "sushigocrafting:acquired_taste", 30, 0)),
    "salmon": (3, 1, ("add", "sushigocrafting:small_bites", 30, 0)),
    "avocado": (2, 2, ("modify", 1.20, 1)),
    "cucumber": (2, 2, ("modify", 1.25, 0)),
    "sesame": (1, 1, ("modify", 2.0, 0)),
    "crab": (2, 1, ("add", "minecraft:speed", 3, 0)),
    "wakame": (0, 1, None),
    "tobiko": (1, 2, ("modify", 1.50, 0)),
    "cheese": (1, 2, ("add", "minecraft:saturation", 15, 0)),
    "shrimp": (2, 1, ("add", "sushigocrafting:steady_hands", 60, 0)),
    "chicken": (2, 1, ("add", "minecraft:slow_falling", 10, 0)),
    "soy_sauce": (0, 0, ("modify", 1.0, 1)),
    "wasabi": (0, 0, ("add", "minecraft:fire_resistance", 10, 0)),
}

# (name, name indices, one option list per slot) in `FoodType`'s order.
TYPES = [
    ("maki", [2], [["nori"], ["rice"], ["salmon", "tuna", "avocado", "cucumber", "crab"]]),
    ("gunkan", [2], [["nori"], ["rice"], ["salmon", "tuna", "wakame"]]),
    ("california", [5, 2, 4],
     [["nori"], ["rice"], ["tuna", "salmon", "crab"], ["avocado"],
      ["cucumber", "empty", "cheese"], ["tobiko", "empty"]]),
    ("nigiri", [2], [["nori"], ["rice"], ["salmon", "tuna", "shrimp"]]),
    ("onigiri", [], [["nori"], ["rice"]]),
    ("temaki", [2],
     [["nori"], ["rice"], ["salmon", "tuna", "shrimp", "chicken"], ["avocado"]]),
]


def f32(value):
    """`value` rounded to a Java float."""
    return struct.unpack("f", struct.pack("f", value))[0]


def food_name(indices, chosen, name):
    parts = [chosen[i] for i in indices if chosen[i] != "empty"]
    parts.append(name)
    return "_".join(parts)


def chosen_of(food_id):
    """The chosen ingredient names of a generated food id."""
    short = food_id.split(":", 1)[1] if ":" in food_id else food_id
    for name, indices, ingredients in TYPES:
        def walk(slot, chosen):
            if slot == len(ingredients):
                return chosen if food_name(indices, chosen, name) == short else None
            for option in ingredients[slot]:
                found = walk(slot + 1, chosen + [option])
                if found is not None:
                    return found
            return None
        found = walk(0, [])
        if found is not None:
            return found
    raise SystemExit(f"not a generated food: {food_id}")


def info(food_id, weights, spices):
    chosen = chosen_of(food_id)
    negative = sum(w for w in weights if w < 0)
    positive = sum(w for w in weights if w > 0)
    if negative == 0 and positive == 0:
        value = 1.25
    elif abs(negative) == positive:
        value = 0.9
    else:
        value = 0.8
    hunger_sum = sum(INGREDIENTS[name][0] for name in chosen)
    saturation_sum = sum(INGREDIENTS[name][1] for name in chosen)
    hunger = f32(f32(hunger_sum) * f32(value))
    saturation = f32(f32(f32(saturation_sum) * f32(value)) / f32(len(chosen) + 2))
    effects = []
    ordered = list(chosen) + sorted(spices)
    for name in ordered:
        effect = INGREDIENTS[name][2]
        if effect is not None and effect[0] == "add":
            effects.append([effect[1], effect[2] * 20, effect[3]])
    modifies = [INGREDIENTS[name][2] for name in ordered
                if INGREDIENTS[name][2] is not None and INGREDIENTS[name][2][0] == "modify"]
    if negative == 0 and positive == 0:
        modifies.append(("modify", 2.0, 1))
    elif abs(negative) == positive:
        modifies.append(("modify", 1.2, 0))
    else:
        modifies.append(("modify", 0.8, 0))
    for _, time, level in modifies:
        for effect in effects:
            effect[1] = int(f32(f32(effect[1]) * f32(time)))
            effect[2] += level
    return hunger, saturation, effects


def tooltip_lines(food_id, weights, spices, shift, alt):
    """`FoodItem.appendHoverText`'s line count, the item's own name included.

    The jar adds a header, one line per non-empty ingredient, one per spice,
    one per balance tag, a blank line, and then either the shift hint or (with
    shift held) the effect list - its header, the optional hunger and
    saturation lines, and one line per effect.
    """
    chosen = chosen_of(food_id)
    negative = sum(w for w in weights if w < 0)
    positive = sum(w for w in weights if w > 0)
    tags = 0
    if negative == 0 and positive == 0:
        tags += 1
    elif abs(negative) == positive:
        tags += 1
    if abs(negative) < positive:
        tags += 1
    if abs(negative) > positive:
        tags += 1
    lines = 1  # the item's own name
    lines += 1  # the ingredients header
    lines += sum(1 for name in chosen if name != "empty")
    lines += len(spices)
    lines += tags
    lines += 1  # the blank line
    if shift:
        _, _, effects = info(food_id, weights, spices)
        if effects:
            lines += 1  # the effects header
            if alt:
                lines += 2  # hunger and saturation
            lines += len(effects)
    else:
        lines += 1  # the shift hint
    return lines


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--food", required=True)
    parser.add_argument("--weights", default="")
    parser.add_argument("--spices", default="")
    parser.add_argument("--shift", action="store_true")
    parser.add_argument("--alt", action="store_true")
    parser.add_argument("--field", required=True,
                        choices=["hunger", "saturation", "nutrition", "effects",
                                 "tooltip_lines"])
    args = parser.parse_args()
    weights = [int(w) for w in args.weights.split(",") if w != ""]
    spices = [s for s in args.spices.split(",") if s != ""]
    if args.field == "tooltip_lines":
        print(tooltip_lines(args.food, weights, spices, args.shift, args.alt))
        return
    hunger, saturation, effects = info(args.food, weights, spices)
    if args.field == "hunger":
        print(f"{hunger:.6f}")
    elif args.field == "saturation":
        print(f"{saturation:.6f}")
    elif args.field == "nutrition":
        print(int(hunger))
    else:
        print(",".join(f"{e}:{d}:{a}" for e, d, a in effects) or "none")


if __name__ == "__main__":
    sys.exit(main())
