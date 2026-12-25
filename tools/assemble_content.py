#!/usr/bin/env python3
"""Build the package's `assets/` + `data/` for the cutting board and the barrel from the ATM10 jar.

Carries the board's and the barrel's blockstate, block model and texture, the
items' models and textures, and the lang strings that name them; re-spells the
loot tables and the crafting recipes in 26.3's shape; and writes the
declarations this campaign owns (the blocks, the items, the menu, the creative
tab, the tags).

Every decision is recorded in `CONTENT.md`. Rerun it to rebuild: it deletes the
`assets/sushigocrafting/` and `data/` trees it owns first, so the output is
reproducible.

    python3 tools/assemble_content.py [--jar PATH]
"""
import argparse
import json
import shutil
import struct
import zipfile
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_JAR = ROOT.parent / "_shared/licence-cache/sushigocrafting-1.21-0.6.7.jar"
NS = "sushigocrafting"

# The two machines and the items their loops need: the board's six recipe inputs
# and six outputs (`FINDINGS.md`), and the barrel's one tag input and two
# outputs (`recipe/fermenting_barrel/*.json`).
BLOCK = "cutting_board"
BARREL = "fermentation_barrel"
COOKER = "rice_cooker"
COOLER = "cooler_box"
ROLLER = "roller"
# The crops this port ships: (crop block, seed item, ripe drop). The jar's
# `CustomCropBlock`/`WaterCropBlock` is a four-age `CropBlock` for every one of
# them (blockstate age=0..3), and each has its own seed item, block, four age
# models and stage textures.
CROPS = [
    ("rice_crop", "rice_seeds", "rice"),
    ("cucumber_crop", "cucumber_seeds", "cucumber"),
    ("soy_crop", "soy_seeds", "soy_bean"),
    ("wasabi_crop", "wasabi_seeds", "wasabi_root"),
    ("sesame_crop", "sesame_seeds", "sesame_seed"),
]
# `CustomCropBlock.SHAPE_BY_AGE` (the jar): a full-width box 2, 6, 12 and 16
# pixels tall at age 0..3, `Block.box(0, 0, 0, 16, h, 16)`. The outline is the
# jar's; the collision stays empty (`CropBlock`'s noCollission), so the crops
# are walked through as upstream's are.
CROP_SHAPE_HEIGHTS = [2, 6, 12, 16]


def crop_shapes():
    return {
        "properties": ["age"],
        "values": {
            str(age): [[0, 0, 0, 1, height / 16, 1]]
            for age, height in enumerate(CROP_SHAPE_HEIGHTS)
        },
    }


def crop_collision_shapes():
    return {"properties": ["age"], "values": {str(age): [] for age in range(len(CROP_SHAPE_HEIGHTS))}}
PLAIN_ITEMS = [
    "cucumber",
    "avocado",
    "wasabi_root",
    "raw_tuna",
    "cleaver_knife",
    "soy_bean",
    "rice",
    "nori_sheets",
]
# (name, min, max, combine, poison probability) from `SushiContent.Items`
# `amountItem(...)` calls and `AmountItem`'s food builder.
AMOUNT_ITEMS = [
    ("avocado_slices", 100, 500, 1000, 0.01),
    ("cucumber_slices", 50, 200, 400, 0.01),
    ("imitation_crab", 50, 200, 400, 0.01),
    ("salmon_fillet", 500, 2000, 4000, 0.01),
    ("tuna_fillet", 1000, 3000, 6000, 0.01),
    ("wasabi_paste", 10, 50, 100, 0.6),
    ("cheese", 50, 250, 500, 0.01),
    ("soy_sauce", 10, 50, 100, 0.6),
    ("cooked_rice", 50, 500, 2000, 0.01),
    ("sesame_seed", 10, 100, 200, 0.01),
    ("tobiko", 10, 50, 100, 0.01),
    ("shrimp", 20, 50, 100, 0.01),
]
ITEMS = PLAIN_ITEMS + [entry[0] for entry in AMOUNT_ITEMS]

# The fish's items: the jar's two mob buckets (its models and textures exist)
# and the two spawn eggs (NeoForge registers an egg per modded entity type and
# the jar ships no egg asset, so the port draws its own).
BUCKET_ITEMS = ["shrimp_bucket", "tuna_bucket"]
# (base, spot) of each generated egg texture: the fish's own colours.
EGG_ITEMS = {
    "shrimp_spawn_egg": ("Shrimp Spawn Egg", (232, 96, 74), (168, 56, 40)),
    "tuna_spawn_egg": ("Tuna Spawn Egg", (92, 122, 170), (52, 76, 120)),
}
FISH_ITEMS = BUCKET_ITEMS + list(EGG_ITEMS)

# The jar's three mob effects (`SushiContent.Effects`): id -> (category, colour).
# The colours are `Color.CYAN/GREEN/ORANGE.getRGB()` in the effect classes; all
# three extend `MobEffect(MobEffectCategory.BENEFICIAL, …)`. The behaviour the
# two listeners and the board read is the port's (`src/food.rs`, `src/board.rs`).
MOB_EFFECTS = [
    ("acquired_taste", "beneficial", 0x00FFFF),
    ("small_bites", "beneficial", 0x00FF00),
    ("steady_hands", "beneficial", 0xFFC800),
]

# The roller's generated foods (`FoodHelper.generateFood` over `FoodType`'s
# static rows): every combination of one option per slot, named by the type's
# name-index ingredients plus the type name. The same table lives in
# `src/runtime.rs` (`FOOD_TYPES`, unit tested against this exact list).
FOOD_TYPES = [
    ("maki", [2], [["nori"], ["rice"], ["salmon", "tuna", "avocado", "cucumber", "crab"]]),
    ("gunkan", [2], [["nori"], ["rice"], ["salmon", "tuna", "wakame"]]),
    ("california", [5, 2, 4], [["nori"], ["rice"], ["tuna", "salmon", "crab"], ["avocado"],
                              ["cucumber", "empty", "cheese"], ["tobiko", "empty"]]),
    ("nigiri", [2], [["nori"], ["rice"], ["salmon", "tuna", "shrimp"]]),
    ("onigiri", [], [["nori"], ["rice"]]),
    ("temaki", [2], [["nori"], ["rice"], ["salmon", "tuna", "shrimp", "chicken"], ["avocado"]]),
]


def generated_foods():
    """Every generated food's item id, in `FoodHelper`'s generation order."""
    out = []

    def walk(name, indices, ingredients, slot, chosen):
        if slot == len(ingredients):
            parts = [chosen[i] for i in indices if chosen[i] != "empty"]
            parts.append(name)
            out.append(f"{NS}:{'_'.join(parts)}")
            return
        for option in ingredients[slot]:
            walk(name, indices, ingredients, slot + 1, chosen + [option])

    for name, indices, ingredients in FOOD_TYPES:
        walk(name, indices, ingredients, 0, [])
    return out


FOODS = generated_foods()

# The board's shape, `Block.box(1, 0, 3, 15, 1, 13)` for north/south and
# `Block.box(3, 0, 1, 13, 1, 15)` for east/west (`CuttingBoardBlock`).
SHAPE_NS = [[0.0625, 0.0, 0.1875, 0.9375, 0.0625, 0.8125]]
SHAPE_EW = [[0.1875, 0.0, 0.0625, 0.8125, 0.0625, 0.9375]]

# The barrel's shape: the eight boxes `FermentationBarrelBlock.NORMAL` unions (the staves
# and the base, the hoop, the two uprights and the two posts), in block units over 16.
BARREL_SHAPE = [
    [2 / 16, 1 / 16, 1 / 16, 14 / 16, 15 / 16, 2 / 16],
    [2 / 16, 1 / 16, 14 / 16, 14 / 16, 15 / 16, 15 / 16],
    [2 / 16, 0.0, 2 / 16, 14 / 16, 1 / 16, 14 / 16],
    [2 / 16, 14.5 / 16, 2 / 16, 14 / 16, 15.5 / 16, 14 / 16],
    [1 / 16, 1 / 16, 2 / 16, 2 / 16, 15 / 16, 14 / 16],
    [14 / 16, 1 / 16, 2 / 16, 15 / 16, 15 / 16, 14 / 16],
    [4 / 16, 15 / 16, 6 / 16, 5 / 16, 1.0, 10 / 16],
    [11 / 16, 15 / 16, 6 / 16, 12 / 16, 1.0, 10 / 16],
]

# The rice cooker's shape per `subfacing`: the boxes `RiceCookerBlock.NORTH/
# SOUTH/EAST/WEST` union, in block units over 16 (one list per horizontal direction).
def merge_lid(boxes):
    """Merge the lid assembly (handle + its two posts) into one bounding box.

    The platform takes at most 16 boxes per shape and upstream unions 17. The
    three boxes with a bottom at or above 14/16 are the lid's handle and posts;
    their bounding box is a superset that fills only the small gaps between
    them, so the merged shape differs from upstream's by those gaps.
    """
    lid = [box for box in boxes if box[1] >= 0.875]
    rest = [box for box in boxes if box[1] < 0.875]
    if len(lid) <= 1:
        return boxes
    merged = [min(box[i] for box in lid) for i in range(3)] + [
        max(box[i] for box in lid) for i in range(3, 6)
    ]
    return rest + [merged]


RICE_COOKER_SHAPES = {
    "north": [
        [0.25, 0.9375, 0.4375, 0.75, 1.0, 0.5625],
        [0.125, 0.0, 0.8125, 0.1875, 0.0625, 0.875],
        [0.8125, 0.0, 0.8125, 0.875, 0.0625, 0.875],
        [0.125, 0.0, 0.125, 0.1875, 0.0625, 0.1875],
        [0.8125, 0.0, 0.125, 0.875, 0.0625, 0.1875],
        [0.0625, 0.0625, 0.0625, 0.9375, 0.8125, 0.9375],
        [0.375, 0.1875, 0.9375, 0.625, 0.4375, 0.96875],
        [0.4375, 0.25, 0.96875, 0.5625, 0.375, 1.0],
        [0.0, 0.375, 0.625, 0.0625, 0.5, 0.6875],
        [0.9375, 0.375, 0.625, 1.0, 0.5, 0.6875],
        [0.0, 0.375, 0.3125, 0.0625, 0.5, 0.375],
        [0.9375, 0.375, 0.3125, 1.0, 0.5, 0.375],
        [0.0, 0.5, 0.3125, 0.0625, 0.5625, 0.6875],
        [0.9375, 0.5, 0.3125, 1.0, 0.5625, 0.6875],
        [0.125, 0.8125, 0.125, 0.875, 0.875, 0.875],
        [0.25, 0.875, 0.4375, 0.3125, 0.9375, 0.5625],
        [0.6875, 0.875, 0.4375, 0.75, 0.9375, 0.5625],
    ],
    "south": [
        [0.25, 0.9375, 0.4375, 0.75, 1.0, 0.5625],
        [0.8125, 0.0, 0.125, 0.875, 0.0625, 0.1875],
        [0.125, 0.0, 0.125, 0.1875, 0.0625, 0.1875],
        [0.8125, 0.0, 0.8125, 0.875, 0.0625, 0.875],
        [0.125, 0.0, 0.8125, 0.1875, 0.0625, 0.875],
        [0.0625, 0.0625, 0.0625, 0.9375, 0.8125, 0.9375],
        [0.375, 0.1875, 0.03125, 0.625, 0.4375, 0.0625],
        [0.4375, 0.25, 0.0, 0.5625, 0.375, 0.03125],
        [0.9375, 0.375, 0.3125, 1.0, 0.5, 0.375],
        [0.0, 0.375, 0.3125, 0.0625, 0.5, 0.375],
        [0.9375, 0.375, 0.625, 1.0, 0.5, 0.6875],
        [0.0, 0.375, 0.625, 0.0625, 0.5, 0.6875],
        [0.9375, 0.5, 0.3125, 1.0, 0.5625, 0.6875],
        [0.0, 0.5, 0.3125, 0.0625, 0.5625, 0.6875],
        [0.125, 0.8125, 0.125, 0.875, 0.875, 0.875],
        [0.6875, 0.875, 0.4375, 0.75, 0.9375, 0.5625],
        [0.25, 0.875, 0.4375, 0.3125, 0.9375, 0.5625],
    ],
    "east": [
        [0.4375, 0.9375, 0.25, 0.5625, 1.0, 0.75],
        [0.125, 0.0, 0.125, 0.1875, 0.0625, 0.1875],
        [0.125, 0.0, 0.8125, 0.1875, 0.0625, 0.875],
        [0.8125, 0.0, 0.125, 0.875, 0.0625, 0.1875],
        [0.8125, 0.0, 0.8125, 0.875, 0.0625, 0.875],
        [0.0625, 0.0625, 0.0625, 0.9375, 0.8125, 0.9375],
        [0.03125, 0.1875, 0.375, 0.0625, 0.4375, 0.625],
        [0.0, 0.25, 0.4375, 0.03125, 0.375, 0.5625],
        [0.3125, 0.375, 0.0, 0.375, 0.5, 0.0625],
        [0.3125, 0.375, 0.9375, 0.375, 0.5, 1.0],
        [0.625, 0.375, 0.0, 0.6875, 0.5, 0.0625],
        [0.625, 0.375, 0.9375, 0.6875, 0.5, 1.0],
        [0.3125, 0.5, 0.0, 0.6875, 0.5625, 0.0625],
        [0.3125, 0.5, 0.9375, 0.6875, 0.5625, 1.0],
        [0.125, 0.8125, 0.125, 0.875, 0.875, 0.875],
        [0.4375, 0.875, 0.25, 0.5625, 0.9375, 0.3125],
        [0.4375, 0.875, 0.6875, 0.5625, 0.9375, 0.75],
    ],
    "west": [
        [0.4375, 0.9375, 0.25, 0.5625, 1.0, 0.75],
        [0.8125, 0.0, 0.8125, 0.875, 0.0625, 0.875],
        [0.8125, 0.0, 0.125, 0.875, 0.0625, 0.1875],
        [0.125, 0.0, 0.8125, 0.1875, 0.0625, 0.875],
        [0.125, 0.0, 0.125, 0.1875, 0.0625, 0.1875],
        [0.0625, 0.0625, 0.0625, 0.9375, 0.8125, 0.9375],
        [0.9375, 0.1875, 0.375, 0.96875, 0.4375, 0.625],
        [0.96875, 0.25, 0.4375, 1.0, 0.375, 0.5625],
        [0.625, 0.375, 0.9375, 0.6875, 0.5, 1.0],
        [0.625, 0.375, 0.0, 0.6875, 0.5, 0.0625],
        [0.3125, 0.375, 0.9375, 0.375, 0.5, 1.0],
        [0.3125, 0.375, 0.0, 0.375, 0.5, 0.0625],
        [0.3125, 0.5, 0.9375, 0.6875, 0.5625, 1.0],
        [0.3125, 0.5, 0.0, 0.6875, 0.5625, 0.0625],
        [0.125, 0.8125, 0.125, 0.875, 0.875, 0.875],
        [0.4375, 0.875, 0.6875, 0.5625, 0.9375, 0.75],
        [0.4375, 0.875, 0.25, 0.5625, 0.9375, 0.3125],
    ],
}
RICE_COOKER_SHAPES = {name: merge_lid(boxes) for name, boxes in RICE_COOKER_SHAPES.items()}

# The cooler box's two shapes (`CoolerBoxBlock.SHAPE_NORTH` and `SHAPE_EAST`), in
# block units over 16: north/south is the deep one, east/west the wide one.
COOLER_SHAPE_NS = [[0.5 / 16, 0.0, 1.5 / 16, 15.5 / 16, 14 / 16, 14.5 / 16]]
COOLER_SHAPE_EW = [[1.5 / 16, 0.0, 0.5 / 16, 14.5 / 16, 14 / 16, 15.5 / 16]]

# The item tags for these items (`data/c/tags/item/**`). Upstream's code tests
# `c:tools/knife` (singular) while its own data ships only `c:tools/knives`
# (plural) holding the cleaver, so its cleaver cannot cut on its own board
# without another mod supplying the singular tag. The port declares the cleaver
# under BOTH names (the fix, `notes.md` "Upstream defects fixed") and the runtime
# accepts either (`runtime::KNIFE_TAGS`).
TAGS = {
    "c/tags/item/crops/cucumber": ["sushigocrafting:cucumber"],
    "c/tags/item/fruits/avocado": ["sushigocrafting:avocado"],
    "c/tags/item/crops/wasabi_root": ["sushigocrafting:wasabi_root"],
    "c/tags/item/raw_fishes/tuna": ["sushigocrafting:raw_tuna"],
    "c/tags/item/raw_fishes/salmon": ["minecraft:salmon"],
    "c/tags/item/tools/knives": ["sushigocrafting:cleaver_knife"],
    "c/tags/item/tools/knife": ["sushigocrafting:cleaver_knife"],
    "c/tags/item/crops/soybean": ["sushigocrafting:soy_bean"],
    "c/tags/item/crops/rice": ["sushigocrafting:rice"],
    # The jar names this crop tag `crops/sesame_seed` (its ripe drop is the
    # singular ingredient item) while the seed tag is `seeds/sesame`.
    "c/tags/item/crops/sesame_seed": ["sushigocrafting:sesame_seed"],
    # The crops' seed tags: the jar's `data/c/tags/item/seeds{,/<crop>}.json`
    # list only this mod's seeds, so the port declares its own members.
    "c/tags/item/seeds": [
        "sushigocrafting:rice_seeds",
        "sushigocrafting:cucumber_seeds",
        "sushigocrafting:soy_seeds",
        "sushigocrafting:wasabi_seeds",
        "sushigocrafting:sesame_seeds",
    ],
    "c/tags/item/seeds/rice": ["sushigocrafting:rice_seeds"],
    "c/tags/item/seeds/cucumber": ["sushigocrafting:cucumber_seeds"],
    # The jar names this one `seeds/soy.json` while its crop tag is `crops/soybean`
    # (the jar's own spelling, both carried).
    "c/tags/item/seeds/soy": ["sushigocrafting:soy_seeds"],
    "c/tags/item/seeds/wasabi": ["sushigocrafting:wasabi_seeds"],
    "c/tags/item/seeds/sesame": ["sushigocrafting:sesame_seeds"],
    # The rice cooker's recipe names `#c:ingots/iron`, which a bare 26.3 does not
    # declare; the port declares it for vanilla's iron ingot (packs merge it) so
    # the carried recipe is craftable, as `notes.md` records.
    "c/tags/item/ingots/iron": ["minecraft:iron_ingot"],
    # The cooler box's recipe names `#c:chests`; a bare 26.3 does not declare it,
    # so the port declares the vanilla chest family (packs merge their own).
    "c/tags/item/chests": [
        "minecraft:chest",
        "minecraft:trapped_chest",
        "minecraft:barrel",
        "minecraft:ender_chest",
    ],
    # The avocado tree's own block/item tags from the jar's data
    # (`minecraft/tags/{block,item}/{leaves,logs,saplings}.json`).
    "minecraft/tags/block/leaves": [f"{NS}:avocado_leaves"],
    "minecraft/tags/block/logs": [f"{NS}:avocado_log", f"{NS}:avocado_leaves_logged"],
    "minecraft/tags/block/saplings": [f"{NS}:avocado_sapling"],
    "minecraft/tags/item/logs": [f"{NS}:avocado_log", f"{NS}:avocado_leaves_logged"],
    "minecraft/tags/item/saplings": [f"{NS}:avocado_sapling"],
}


def read(jar, path):
    with zipfile.ZipFile(jar) as archive:
        return archive.read(path)


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, sort_keys=False) + "\n")


def carry(jar, source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(read(jar, source))


def carry_model(jar, content, path):
    """Carry a model JSON and every texture it names.

    `path` is relative to `assets/<ns>/` without the extension, e.g.
    `models/block/avocado_log`.
    """
    model = json.loads(read(jar, f"assets/{NS}/{path}.json"))
    write_json(content / "assets" / NS / f"{path}.json", model)
    for texture in model.get("textures", {}).values():
        _, tex = texture.split(":", 1)
        carry(jar, f"assets/{NS}/textures/{tex}.png",
              content / "assets" / NS / "textures" / f"{tex}.png")


def write_png(path, rows):
    """Write an RGBA PNG of 8-bit rows (`rows[y][x]` is an (r, g, b, a) tuple)."""
    height = len(rows)
    width = len(rows[0])

    def chunk(kind, data):
        return (
            struct.pack(">I", len(data))
            + kind
            + data
            + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
        )

    raw = b"".join(b"\x00" + b"".join(bytes(pixel) for pixel in row) for row in rows)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


# The weight markers' glyphs, in cell order on the sheet: the down arrow, the
# up arrow and the perfect dot (the jar's `TextUtil.ARROW_DOWN/ARROW_UP/PERFECT`).
MARKER_GLYPHS = "\u25be\u25b4\uff65"


def marker_sheet():
    """A 24x8 RGBA sheet for the marker font: three 8x8 cells, one glyph each,
    white so the tooltip's chat colour tints them. The triangles are three
    pixels wide and the dot one; a bitmap glyph's advance is its used width
    plus one, so every marker is narrower than the default font's
    missing-glyph box (six)."""
    rows = [[(0, 0, 0, 0) for _x in range(24)] for _y in range(8)]

    def put(cell, x, y):
        rows[y][cell * 8 + x] = (255, 255, 255, 255)

    # Down arrow: the wide row on top, the tip under it.
    for x in range(3):
        put(0, x, 3)
    put(0, 1, 4)
    # Up arrow: the tip on top, the wide row under it.
    put(1, 1, 3)
    for x in range(3):
        put(1, x, 4)
    # Perfect: one pixel.
    put(2, 1, 4)
    return rows


def marker_font():
    """The marker font's provider: one bitmap row of the three glyphs."""
    return {
        "providers": [
            {
                "type": "bitmap",
                "file": f"{NS}:font/markers.png",
                "ascent": 7,
                "height": 8,
                "chars": [MARKER_GLYPHS],
            }
        ]
    }


def egg_texture(base, spot):
    """A 16x16 spawn egg in a fish's colours: an egg silhouette, a shaded
    bottom, a highlight and spots. The jar has no egg texture (NeoForge draws a
    default tinted one), so this is the port's own generated art."""
    rows = []
    for y in range(16):
        row = []
        for x in range(16):
            dx = (x + 0.5 - 7.5) / 4.6
            dy = (y + 0.5 - 8.5) / 6.4
            if dx * dx + dy * dy > 1.0:
                row.append((0, 0, 0, 0))
                continue
            colour = base
            if dy > 0.35:
                colour = tuple(max(0, value - 30) for value in base)
            if (x, y) in {(5, 5), (6, 5), (5, 6)}:
                colour = (255, 255, 255)
            elif (x * 7 + y * 13) % 29 == 0:
                colour = spot
            row.append((*colour, 255))
        rows.append(row)
    return rows


def block_declaration():
    return {
        "template": "minecraft:oak_planks",
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 3.0,
            "requires_tool": False,
            "sounds": "minecraft:oak_planks",
            "occludes": False,
        },
        "state_properties": {
            "subfacing": {"type": "enum", "values": ["north", "south", "east", "west"]}
        },
        "default_state": {"subfacing": "north"},
        "shapes": {
            "property": "subfacing",
            "values": {
                "north": SHAPE_NS,
                "south": SHAPE_NS,
                "east": SHAPE_EW,
                "west": SHAPE_EW,
            },
        },
        "collision_shapes": {
            "property": "subfacing",
            "values": {
                "north": SHAPE_NS,
                "south": SHAPE_NS,
                "east": SHAPE_EW,
                "west": SHAPE_EW,
            },
        },
    }


def barrel_declaration():
    # `FermentationBarrelBlock`: `Properties.ofFullCopy(Blocks.OAK_WOOD)` (hardness 2.0,
    # blast resistance 3.0, wooden sounds), `RotationType.NONE` (no state property), and
    # `NORMAL` for both shapes. The template is vanilla's barrel so the block opens a menu
    # as a container does; `item: true` gives it the item that places it.
    return {
        "template": "minecraft:barrel",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 3.0,
            "requires_tool": False,
            "sounds": "minecraft:oak_wood",
            "occludes": False,
        },
        "item": True,
        "shapes": {"default": BARREL_SHAPE},
        "collision_shapes": {"default": BARREL_SHAPE},
    }


def barrel_blockstate():
    # The jar's own state is `{"variants": {"": …}}` because upstream's block has no
    # properties (`RotationType.NONE`). The `minecraft:barrel` template it is declared on
    # carries vanilla's `facing` and `open`, so the state must be spelled out for them:
    # the model is symmetric about its axis, so a `y` rotation changes nothing visible.
    y = {"north": None, "east": 90, "south": 180, "west": 270}
    variants = {}
    for facing, rotation in y.items():
        for open_ in ("false", "true"):
            variant = {"model": f"{NS}:block/{BARREL}"}
            if rotation is not None:
                variant["y"] = rotation
            variants[f"facing={facing},open={open_}"] = variant
    return {"variants": variants}


def barrel_menu():
    # The two slots and the four gauge data slots (the bar and its total, the
    # tank and its fluid); the output is a result slot, which players take from
    # and automation reaches as `outputs`.
    return {"slots": 2, "data_slots": 4, "results": [1]}


def rice_cooker_declaration():
    # `RiceCookerBlock`: `Properties.ofFullCopy(Blocks.IRON_BLOCK)` (hardness 5.0,
    # blast resistance 6.0, iron sounds, a tool required), `RotationType.FOUR_WAY`
    # (`subfacing`), and a per-direction shape. The template is vanilla's barrel so
    # the block has a block entity and opens a menu; `item: true` gives it an item.
    return {
        "template": "minecraft:barrel",
        "properties": {
            "hardness": 5.0,
            "explosion_resistance": 6.0,
            "requires_tool": True,
            "sounds": "minecraft:iron_block",
            "occludes": False,
        },
        "item": True,
        "state_properties": {
            "subfacing": {"type": "enum", "values": ["north", "south", "east", "west"]}
        },
        "default_state": {"subfacing": "north"},
        "shapes": {"property": "subfacing", "values": RICE_COOKER_SHAPES},
        "collision_shapes": {"property": "subfacing", "values": RICE_COOKER_SHAPES},
    }


def rice_cooker_blockstate():
    # The jar's blockstate selects on `subfacing` only; the `minecraft:barrel`
    # template adds `facing` and `open`, so every combination is spelled out. The
    # model's y rotation is the jar's own mapping (south none, west 90, north 180,
    # east 270).
    y = {"north": 180, "east": 270, "south": None, "west": 90}
    variants = {}
    for facing in ("north", "east", "south", "west"):
        for open_ in ("false", "true"):
            for subfacing, rotation in y.items():
                variant = {"model": f"{NS}:block/{COOKER}"}
                if rotation is not None:
                    variant["y"] = rotation
                variants[f"facing={facing},open={open_},subfacing={subfacing}"] = variant
    return {"variants": variants}


def rice_cooker_menu():
    # Four rice inputs, the fuel and the output; the bar, its total, the tank,
    # its fluid and the remaining burn are the five data slots the flame draws,
    # and the output is a result slot.
    return {"slots": 6, "data_slots": 5, "results": [5]}


def cooler_declaration():
    # `CoolerBoxBlock`: `Properties.ofFullCopy(Blocks.STONE)` (hardness 1.5, blast
    # resistance 6.0, stone sounds, a tool required), `RotationType.FOUR_WAY`
    # (`subfacing`), a shape per direction, and its item is `stacksTo(1)`
    # (`SushiContent.Items.COOLER_BOX`). The template is vanilla's barrel so the
    # block has a block entity and opens a menu.
    return {
        "template": "minecraft:barrel",
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "requires_tool": True,
            "sounds": "minecraft:stone",
            "occludes": False,
        },
        "item": True,
        "components": {"minecraft:max_stack_size": 1},
        "state_properties": {
            "subfacing": {"type": "enum", "values": ["north", "south", "east", "west"]}
        },
        "default_state": {"subfacing": "north"},
        "shapes": {
            "property": "subfacing",
            "values": {
                "north": COOLER_SHAPE_NS,
                "south": COOLER_SHAPE_NS,
                "east": COOLER_SHAPE_EW,
                "west": COOLER_SHAPE_EW,
            },
        },
        "collision_shapes": {
            "property": "subfacing",
            "values": {
                "north": COOLER_SHAPE_NS,
                "south": COOLER_SHAPE_NS,
                "east": COOLER_SHAPE_EW,
                "west": COOLER_SHAPE_EW,
            },
        },
    }


def cooler_blockstate():
    # The jar's blockstate selects on `subfacing` with its own y mapping (north
    # 180, south none, west 90, east 270); the `minecraft:barrel` template adds
    # `facing` and `open`, so every combination is spelled out.
    y = {"north": 180, "east": 270, "south": None, "west": 90}
    variants = {}
    for facing in ("north", "east", "south", "west"):
        for open_ in ("false", "true"):
            for subfacing, rotation in y.items():
                variant = {"model": f"{NS}:block/{COOLER}"}
                if rotation is not None:
                    variant["y"] = rotation
                variants[f"facing={facing},open={open_},subfacing={subfacing}"] = variant
    return {"variants": variants}


def cooler_menu():
    # The 5x4 input grid: twenty slots, no data slots, no result slot.
    return {"slots": 20, "data_slots": 0, "results": []}


def cooler_recipe():
    # The jar's `recipe/cooler_box.json`, re-spelled for 26.3 (`#tag` for a tag).
    return {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {
            "F": "#c:chests",
            "G": "minecraft:iron_trapdoor",
            "I": "minecraft:snow_block",
        },
        "pattern": ["IGI", "IFI", "III"],
        "result": {"count": 1, "id": f"{NS}:{COOLER}"},
    }


def combine_amount_recipe():
    # The jar's `recipe/combine_amount.json`: a code-defined recipe with no
    # fields. The serializer is the port's `src/combine.rs`
    # (`CombineAmountItemRecipe`: two matching AmountItem stacks in any grid).
    return {"type": f"{NS}:amount_combine_recipe"}


# The roller's two shapes (`RollerBlock.SHAPE_NORTH` and `SHAPE_EAST`), in block
# units over 16: a half-high slab, deep on north/south and wide on east/west.
ROLLER_SHAPE_NS = [[2 / 16, 0.0, 1 / 16, 14 / 16, 0.5 / 16, 15 / 16]]
ROLLER_SHAPE_EW = [[1 / 16, 0.0, 2 / 16, 15 / 16, 0.5 / 16, 14 / 16]]


def roller_declaration():
    # `RollerBlock`: `Properties.ofFullCopy(Blocks.OAK_TRAPDOOR)` (hardness 3.0,
    # blast resistance 3.0, wooden sounds), `RotationType.FOUR_WAY`
    # (`subfacing`), and a per-direction shape. The template is vanilla's barrel
    # so the block has a block entity and opens a menu; `item: true` gives it an item.
    return {
        "template": "minecraft:barrel",
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 3.0,
            "requires_tool": False,
            "sounds": "minecraft:oak_planks",
            "occludes": False,
        },
        "item": True,
        "state_properties": {
            "subfacing": {"type": "enum", "values": ["north", "south", "east", "west"]}
        },
        "default_state": {"subfacing": "north"},
        "shapes": {
            "property": "subfacing",
            "values": {
                "north": ROLLER_SHAPE_NS,
                "south": ROLLER_SHAPE_NS,
                "east": ROLLER_SHAPE_EW,
                "west": ROLLER_SHAPE_EW,
            },
        },
        "collision_shapes": {
            "property": "subfacing",
            "values": {
                "north": ROLLER_SHAPE_NS,
                "south": ROLLER_SHAPE_NS,
                "east": ROLLER_SHAPE_EW,
                "west": ROLLER_SHAPE_EW,
            },
        },
    }


def roller_blockstate():
    # The jar's blockstate selects on `subfacing` with its own y mapping (east
    # 270, north 180, south none, west 90); the `minecraft:barrel` template adds
    # `facing` and `open`, so every combination is spelled out.
    y = {"north": 180, "east": 270, "south": None, "west": 90}
    variants = {}
    for facing in ("north", "east", "south", "west"):
        for open_ in ("false", "true"):
            for subfacing, rotation in y.items():
                variant = {"model": f"{NS}:block/{ROLLER}"}
                if rotation is not None:
                    variant["y"] = rotation
                variants[f"facing={facing},open={open_},subfacing={subfacing}"] = variant
    return {"variants": variants}


def roller_menu():
    # Six ingredient slots and two spice slots; the two special data slots are the
    # selected type, the progress and the six weights (8); no result slot - the
    # food is dropped at the block, as upstream's `dropItemStack` does.
    return {"slots": 8, "data_slots": 8, "results": []}


def roller_recipe():
    # The jar's `recipe/roller.json`: bamboo over string over bamboo.
    return {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {"B": "minecraft:bamboo", "S": "minecraft:string"},
        "pattern": ["BBB", "SSS", "BBB"],
        "result": {"count": 1, "id": f"{NS}:{ROLLER}"},
    }


def rice_cooker_recipe():
    # The jar's `recipe/rice_cooker.json`, re-spelled for 26.3 (`#tag` for a tag).
    return {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {
            "F": "minecraft:furnace",
            "G": "minecraft:light_weighted_pressure_plate",
            "I": "#c:ingots/iron",
            "R": "minecraft:redstone",
        },
        "pattern": ["IGI", "IFI", "IRI"],
        "result": {"count": 1, "id": f"{NS}:{COOKER}"},
    }


def plain_item_declaration():
    return {"template": "minecraft:paper"}


def food_item_declaration():
    """A generated sushi food (`FoodItem`): an empty static food whose real
    hunger, saturation and effects `finishUsingItem` computes per stack, and
    vanilla's eat consumable (1.6 s, the eat animation and sound) so the game
    runs the eating use and fires the finish hook."""
    return {
        "template": "minecraft:paper",
        "components": {
            "minecraft:food": {"nutrition": 0, "saturation": 0.0},
            "minecraft:consumable": {
                "consume_seconds": 1.6,
                "animation": "eat",
                "sound": "minecraft:entity.generic.eat",
                "has_consume_particles": True,
            },
        },
    }


def amount_item_declaration(poison):
    # `AmountItem`: stacksTo(1), nutrition 2, saturationModifier 0.3 (26.3's
    # absolute saturation is nutrition * modifier * 2 = 1.2), poison 100 ticks
    # at amplifier 0 with the item's own probability.
    return {
        "template": "minecraft:apple",
        "max_stack_size": 1,
        "components": {
            "minecraft:food": {"nutrition": 2, "saturation": 1.2},
            "minecraft:consumable": {
                "on_consume_effects": [
                    {
                        "type": "minecraft:apply_effects",
                        "effects": [
                            {
                                "id": "minecraft:poison",
                                "duration": 100,
                                "amplifier": 0,
                                "show_icon": True,
                            }
                        ],
                        "probability": poison,
                    }
                ]
            },
        },
    }


def loot_table(block=BLOCK):
    # 26.3: one typed condition on the pool (the jar's 1.21.1 `conditions` list).
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [{"type": "minecraft:item", "name": f"{NS}:{block}"}],
                "rolls": 1,
            }
        ],
        "random_sequence": f"{NS}:blocks/{block}",
    }


def crop_declaration(crop, seeds):
    # `CustomCropBlock`/`WaterCropBlock` is a `CropBlock`: four ages (its
    # blockstate is age=0..3, so `maxAge` is 3) on a ground predicate. The
    # template is vanilla's beetroots - the one CropBlock with the same
    # four-age ladder on farmland - so the jar's age ladder, blockstate and
    # loot condition carry unchanged. The seed item is the crop's item, as
    # the jar's `SushiContent.Items.*_SEEDS` are its block items.
    #
    # Its `SHAPE_BY_AGE` is the jar's per-age outline; the collision is
    # declared empty because a `CropBlock` has none (the template's
    # noCollission) and a declared outline would otherwise become it too.
    return {
        "template": "minecraft:beetroots",
        "properties": {"hardness": 0.0, "random_ticks": True},
        "shapes": crop_shapes(),
        "collision_shapes": crop_collision_shapes(),
        "item": False,
        "block_item": f"{NS}:{seeds}",
    }


def crop_seeds_declaration(crop):
    # `SushiContent.Items.*_SEEDS`, a `BlockItem` for the crop: the wheat
    # seed template, made to place this crop.
    return {"template": "minecraft:wheat_seeds", "block": f"{NS}:{crop}"}


def crop_loot_table(crop, seeds, drop):
    # The jar's `loot_table/blocks/<crop>.json`, re-spelled for 26.3: one
    # typed `condition` (singular) on the pool and on the alternatives child,
    # `match_block` for the jar's `block_state_property`, and `modifier` for
    # the jar's functions. The crop's item only at age 3; seeds always, plus
    # the jar's fortune-bonus pool at age 3.
    ripe = {"type": "minecraft:match_block", "blocks": f"{NS}:{crop}", "state": {"age": "3"}}
    return {
        "type": "minecraft:block",
        "modifier": {"type": "minecraft:explosion_decay"},
        "pools": [
            {
                "entries": [
                    {
                        "type": "minecraft:alternatives",
                        "children": [
                            {"type": "minecraft:item", "condition": ripe, "name": f"{NS}:{drop}"},
                            {"type": "minecraft:item", "name": f"{NS}:{seeds}"},
                        ],
                    }
                ],
                "rolls": 1,
            },
            {
                "condition": ripe,
                "entries": [
                    {
                        "type": "minecraft:item",
                        "modifier": {
                            "type": "minecraft:apply_bonus",
                            "enchantment": "minecraft:fortune",
                            "formula": "minecraft:binomial_with_bonus_count",
                            "parameters": {"extra": 3, "probability": 0.5714286},
                        },
                        "name": f"{NS}:{seeds}",
                    }
                ],
                "rolls": 1,
            },
        ],
        "random_sequence": f"{NS}:blocks/{crop}",
    }


# The avocado tree's blocks, as the jar declares them (`SushiContent.Blocks`).
AVOCADO_BLOCKS = ["avocado_log", "avocado_leaves", "avocado_leaves_logged", "avocado_sapling"]


def avocado_log_declaration():
    # `AvocadoLogBlock extends RotatedPillarBlock`, `OAK_WOOD` numbers. Its own
    # collision shape per axis is compiled behaviour (not readable from the
    # archive without decompiling), so the oak template's full cube stands in
    # (recorded deviation).
    return {"template": "minecraft:oak_log", "item": True}


def avocado_leaves_logged_declaration():
    # `RotatedPillarBlock(OAK_WOOD.noOcclusion())`: a full cube that occludes
    # nothing.
    return {
        "template": "minecraft:oak_wood",
        "item": True,
        "properties": {"occludes": False},
    }


def avocado_leaves_declaration():
    # `AvocadoLeavesBlock extends SushiGoCraftingBlock` with `OAK_LEAVES`
    # numbers, vanilla's DISTANCE/PERSISTENT and its own `stage` 0..2
    # (`IntegerProperty.create("stage", 0, 2)`). The oak leaves template brings
    # the distance/persistent/waterlogged states and the leaf decay; `stage` is
    # declared here, and `random_ticks` forces every state to tick as upstream's
    # `isRandomlyTicking` does for stage 1 (the template only ticks at
    # distance 7).
    return {
        "template": "minecraft:oak_leaves",
        "item": True,
        "properties": {"random_ticks": True},
        "state_properties": {
            "stage": {"type": "enum", "values": ["0", "1", "2"]},
        },
        "default_state": {"stage": "0"},
    }


def avocado_sapling_declaration():
    # `SaplingBlock(OAK_SAPLING numbers, new TreeGrower("avocado", …, avocado_tree, …))`:
    # the same vanilla class as the oak sapling template, so it plants, ticks
    # and (with the port's `block_grow_feature`) grows our feature.
    return {
        "template": "minecraft:oak_sapling",
        "item": True,
        "properties": {"random_ticks": True},
    }


def avocado_leaves_loot_table():
    # The jar's `loot_table/blocks/avocado_leaves.json`, re-spelled for 26.3:
    # `condition` singular, `modifier` for the functions, and vanilla's named
    # tool conditions for the jar's `match_tool` predicates. There is no
    # avocado in it - the avocado comes from the block's stage-2 hand harvest
    # (`AvocadoLeavesBlock.useItemOn`), not from breaking it.
    shears_or_silk = {
        "type": "minecraft:any_of",
        "terms": ["minecraft:tool/can_shear", "minecraft:tool/can_silk_touch"],
    }
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "entries": [
                    {
                        "type": "minecraft:alternatives",
                        "children": [
                            {
                                "type": "minecraft:item",
                                "condition": shears_or_silk,
                                "name": f"{NS}:avocado_leaves",
                            },
                            {
                                "type": "minecraft:item",
                                "condition": {
                                    "type": "minecraft:all_of",
                                    "terms": [
                                        {"type": "minecraft:survives_explosion"},
                                        {
                                            "type": "minecraft:table_bonus",
                                            "chances": [0.2, 0.25, 0.35, 0.45],
                                            "enchantment": "minecraft:fortune",
                                        },
                                    ],
                                },
                                "name": f"{NS}:avocado_sapling",
                            },
                        ],
                    }
                ],
                "rolls": 1,
            },
            {
                "condition": {"type": "minecraft:inverted", "term": shears_or_silk},
                "entries": [
                    {
                        "type": "minecraft:item",
                        "condition": {
                            "type": "minecraft:table_bonus",
                            "chances": [0.02, 0.022222223, 0.025, 0.033333335, 0.1],
                            "enchantment": "minecraft:fortune",
                        },
                        "modifier": [
                            {
                                "type": "minecraft:set_count",
                                "count": {"type": "minecraft:uniform", "max": 2, "min": 1},
                            },
                            {"type": "minecraft:explosion_decay"},
                        ],
                        "name": "minecraft:stick",
                    }
                ],
                "rolls": 1,
            },
        ],
        "random_sequence": f"{NS}:blocks/avocado_leaves",
    }


def avocado_leaves_logged_loot_table():
    # The jar's `loot_table/blocks/avocado_leaves_logged.json`: itself when
    # sheared or silk-touched, its log otherwise.
    shears_or_silk = {
        "type": "minecraft:any_of",
        "terms": ["minecraft:tool/can_shear", "minecraft:tool/can_silk_touch"],
    }
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "entries": [
                    {
                        "type": "minecraft:alternatives",
                        "children": [
                            {
                                "type": "minecraft:item",
                                "condition": shears_or_silk,
                                "name": f"{NS}:avocado_leaves_logged",
                            },
                            {
                                "type": "minecraft:item",
                                "condition": {"type": "minecraft:survives_explosion"},
                                "name": f"{NS}:avocado_log",
                            },
                        ],
                    }
                ],
                "rolls": 1,
            }
        ],
        "random_sequence": f"{NS}:blocks/avocado_leaves_logged",
    }


def avocado_tree_feature():
    # The jar's `worldgen/configured_feature/avocado_tree.json`, re-spelled for
    # 26.3: a state provider is `{id, properties}` (or a weighted list of
    # them), and the dirt under the trunk is `below_trunk_provider` (vanilla
    # oak's own shape at this pin; the jar's `dirt_provider`/`force_dirt` are
    # gone from the format). The sapling's growth places it through the port's
    # `block_grow_feature` hook.
    def leaves(stage):
        return {
            "id": f"{NS}:avocado_leaves",
            "properties": {
                "distance": "6",
                "persistent": "false",
                "waterlogged": "false",
                "stage": str(stage),
            },
        }

    return {
        "type": "minecraft:tree",
        "below_trunk_provider": "minecraft:soil_beneath_tree",
        "decorators": [],
        "foliage_placer": {
            "type": "minecraft:blob_foliage_placer",
            "height": 1,
            "offset": 0,
            "radius": 2,
        },
        "foliage_provider": {
            "type": "minecraft:weighted",
            "entries": [
                {"data": leaves(0), "weight": 2},
                {"data": leaves(1), "weight": 1},
                {"data": leaves(2), "weight": 1},
            ],
        },
        "ignore_vines": True,
        "minimum_size": {
            "type": "minecraft:two_layers_feature_size",
            "limit": 1,
            "lower_size": 0,
            "upper_size": 1,
        },
        "trunk_placer": {
            "type": "minecraft:straight_trunk_placer",
            "base_height": 2,
            "height_rand_a": 1,
            "height_rand_b": 0,
        },
        "trunk_provider": {"id": f"{NS}:avocado_log", "properties": {"axis": "y"}},
    }


def board_recipe():
    # The jar's `recipe/cutting_board.json`, re-spelled: 26.3 ingredients are a
    # bare item id or `#tag`, and the `neoforge:item_exists` gate is dropped
    # (the item exists whenever this mod does).
    return {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {"B": "#minecraft:logs", "S": "#minecraft:slabs"},
        "pattern": ["   ", "SSS", "BBB"],
        "result": {"count": 1, "id": f"{NS}:{BLOCK}"},
    }


def barrel_recipe():
    # The jar's `recipe/fermentation_barrel.json`, re-spelled: `#tag` for a tag, a bare item
    # id otherwise, and the `neoforge:item_exists` gate dropped. Its ingredients are all
    # vanilla's (`minecraft:furnace`, planks, wooden pressure plates), so it is craftable in
    # a bare 26.3 — unlike the cleaver's `#c:ingots/iron`.
    return {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {
            "F": "minecraft:furnace",
            "G": "#minecraft:wooden_pressure_plates",
            "I": "#minecraft:planks",
        },
        "pattern": ["IGI", "IFI", "III"],
        "result": {"count": 1, "id": f"{NS}:{BARREL}"},
    }


def knife_recipe():
    return {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {"I": "#c:ingots/iron", "S": "minecraft:stick"},
        "pattern": [" II", "II ", "S  "],
        "result": {"count": 1, "id": f"{NS}:cleaver_knife"},
    }


def lang(jar):
    carried = json.loads(read(jar, f"assets/{NS}/lang/en_us.json"))
    keys = [
        f"block.{NS}.{BLOCK}",
        f"block.{NS}.{BARREL}",
        f"block.{NS}.{COOKER}",
        f"block.{NS}.{COOLER}",
        f"block.{NS}.{ROLLER}",
        "itemGroup.sushigocrafting",
    ]
    # The food tooltip's lines (`FoodItem.appendHoverText`).
    keys += [
        f"text.{NS}.{name}"
        for name in (
            "effects",
            "hold",
            "sushi_effect",
            "hunger",
            "saturation",
            "perfect",
            "weirdly_balanced",
            "almost_hollow",
            "overflowing",
            "discovered_a",
            "perfect_weight",
        )
    ]
    keys += [f"block.{NS}.{crop}" for crop, _seeds, _drop in CROPS]
    keys += [f"block.{NS}.{state}" for state in AVOCADO_BLOCKS]
    keys += [f"entity.{NS}.shrimp", f"entity.{NS}.tuna"]
    keys += [f"item.{NS}.{name}" for name in ITEMS]
    keys += [f"item.{NS}.{name}" for name in BUCKET_ITEMS]
    keys += [f"item.{NS}.{food.split(':', 1)[1]}" for food in FOODS]
    for name, _category, _color in MOB_EFFECTS:
        keys += [f"effect.{NS}.{name}", f"effect.{NS}.{name}.description"]
    out = {key: carried[key] for key in keys}
    # The spawn eggs are the port's own items: the jar has no egg (NeoForge
    # registers a default one), so their names are written here.
    for name, (display, _base, _spot) in EGG_ITEMS.items():
        out[f"item.{NS}.{name}"] = display
    # The tooltip's ingredients header: upstream asks for
    # `itemGroup.ingredients`, which its own lang does not define (it comes
    # from the Titanium ecosystem), so the port writes the plain English.
    out["itemGroup.ingredients"] = "Ingredients"
    # The jar's seed items are the crops' block items, so they are named by the
    # blocks' keys ("Rice Seeds", "Cucumber Seeds"); this port's seeds are
    # separate items and need their own.
    for crop, seeds, _drop in CROPS:
        out[f"item.{NS}.{seeds}"] = carried[f"block.{NS}.{crop}"]
    return out


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--jar", type=Path, default=DEFAULT_JAR)
    args = parser.parse_args()
    jar = args.jar
    # The package root is the content root now (the SDK layout): `assets/` and
    # `data/` sit beside `src/` and the one manifest, and there is no separate
    # `content/` folder with its own manifest to write.
    content = ROOT
    for stale in (content / "assets" / NS, content / "data"):
        shutil.rmtree(stale, ignore_errors=True)

    # Carried byte-for-byte from the jar.
    carry(jar, f"assets/{NS}/blockstates/{BLOCK}.json",
          content / "assets" / NS / "blockstates" / f"{BLOCK}.json")
    for block in (BLOCK, BARREL, COOKER, COOLER, ROLLER):
        carry(jar, f"assets/{NS}/models/block/{block}.json",
              content / "assets" / NS / "models/block" / f"{block}.json")
        carry(jar, f"assets/{NS}/textures/block/{block}.png",
              content / "assets" / NS / "textures/block" / f"{block}.png")
        write_json(
            content / "assets" / NS / "models/item" / f"{block}.json",
            json.loads(read(jar, f"assets/{NS}/models/item/{block}.json")),
        )
        write_json(
            content / "assets" / NS / "items" / f"{block}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{block}"}},
        )
    # The roller's GUI texture (the weights' bar and pointer, the type buttons).
    carry(jar, f"assets/{NS}/textures/gui/{ROLLER}.png",
          content / "assets" / NS / "textures/gui" / f"{ROLLER}.png")
    # The roller's block-renderer texture (the drawn ingredients' faces).
    carry(jar, f"assets/{NS}/textures/block/{ROLLER}_texture.png",
          content / "assets" / NS / "textures/block" / f"{ROLLER}_texture.png")
    # The crops' shared age-3 parent model (each crop's fourth age model names it).
    carry(jar, f"assets/{NS}/models/block/big_crop.json",
          content / "assets" / NS / "models/block" / "big_crop.json")
    # The crops: each jar blockstate, its four age models and stage textures.
    for crop, _seeds, _drop in CROPS:
        stage = crop.removesuffix("_crop")
        carry(jar, f"assets/{NS}/blockstates/{crop}.json",
              content / "assets" / NS / "blockstates" / f"{crop}.json")
        for age in range(4):
            carry(jar, f"assets/{NS}/models/block/{crop}_{age}.json",
                  content / "assets" / NS / "models/block" / f"{crop}_{age}.json")
            carry(jar, f"assets/{NS}/textures/block/{stage}_stage_{age}.png",
                  content / "assets" / NS / "textures/block" / f"{stage}_stage_{age}.png")
    # The avocado tree: the jar's blockstates, block models and item models
    # (each model's textures carried with it).
    for state in AVOCADO_BLOCKS:
        carry(jar, f"assets/{NS}/blockstates/{state}.json",
              content / "assets" / NS / "blockstates" / f"{state}.json")
        carry_model(jar, content, f"models/item/{state}")
        write_json(
            content / "assets" / NS / "items" / f"{state}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{state}"}},
        )
    for model in (
        "avocado_log",
        "avocado_leaves",
        "avocado_leaves_0",
        "avocado_leaves_1",
        "avocado_leaves_2",
        "avocado_leaves_logged",
        "avocado_sapling",
    ):
        carry_model(jar, content, f"models/block/{model}")
    for name in ITEMS + [seeds for _crop, seeds, _drop in CROPS] + [food.split(":", 1)[1] for food in FOODS]:
        model = json.loads(read(jar, f"assets/{NS}/models/item/{name}.json"))
        write_json(content / "assets" / NS / "models/item" / f"{name}.json", model)
        for texture in model.get("textures", {}).values():
            _, path = texture.split(":", 1)
            carry(jar, f"assets/{NS}/textures/{path}.png",
                  content / "assets" / NS / "textures" / f"{path}.png")
        # 26.3 item model definition: `assets/<ns>/items/<name>.json`.
        write_json(
            content / "assets" / NS / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{name}"}},
        )
    # The fish's items: the jar's bucket models and textures, and the port's
    # own generated egg models and textures.
    for name in BUCKET_ITEMS:
        carry_model(jar, content, f"models/item/{name}")
        write_json(
            content / "assets" / NS / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{name}"}},
        )
    for name, (_display, base, spot) in EGG_ITEMS.items():
        write_json(
            content / "assets" / NS / "models/item" / f"{name}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/{name}"},
            },
        )
        write_png(content / "assets" / NS / "textures/item" / f"{name}.png", egg_texture(base, spot))
        write_json(
            content / "assets" / NS / "items" / f"{name}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{name}"}},
        )

    write_json(content / "assets" / NS / "blockstates" / f"{BARREL}.json", barrel_blockstate())
    write_json(content / "assets" / NS / "blockstates" / f"{COOKER}.json", rice_cooker_blockstate())
    write_json(content / "assets" / NS / "blockstates" / f"{COOLER}.json", cooler_blockstate())
    write_json(content / "assets" / NS / "blockstates" / f"{ROLLER}.json", roller_blockstate())
    write_json(content / "assets" / NS / "lang/en_us.json", lang(jar))
    # The weight markers' font (the tooltip's marker segment names it): the
    # provider row and its generated sheet.
    write_json(content / "assets" / NS / "font" / "markers.json", marker_font())
    write_png(content / "assets" / NS / "textures" / "font" / "markers.png", marker_sheet())

    # Written here: the declarations, the 26.3 spellings and the slice's tags.
    write_json(content / "data" / NS / "horizon/block" / f"{BLOCK}.json", block_declaration())
    write_json(content / "data" / NS / "horizon/block" / f"{BARREL}.json", barrel_declaration())
    write_json(content / "data" / NS / "horizon/block" / f"{COOKER}.json", rice_cooker_declaration())
    write_json(content / "data" / NS / "horizon/block" / f"{COOLER}.json", cooler_declaration())
    write_json(content / "data" / NS / "horizon/block" / f"{ROLLER}.json", roller_declaration())
    for crop, seeds, _drop in CROPS:
        write_json(content / "data" / NS / "horizon/block" / f"{crop}.json", crop_declaration(crop, seeds))
        write_json(content / "data" / NS / "horizon/item" / f"{seeds}.json", crop_seeds_declaration(crop))
    for state, declaration in (
        ("avocado_log", avocado_log_declaration()),
        ("avocado_leaves", avocado_leaves_declaration()),
        ("avocado_leaves_logged", avocado_leaves_logged_declaration()),
        ("avocado_sapling", avocado_sapling_declaration()),
    ):
        write_json(content / "data" / NS / "horizon/block" / f"{state}.json", declaration)
    write_json(content / "data" / NS / "horizon/menu" / f"{BARREL}.json", barrel_menu())
    write_json(content / "data" / NS / "horizon/menu" / f"{COOKER}.json", rice_cooker_menu())
    write_json(content / "data" / NS / "horizon/menu" / f"{COOLER}.json", cooler_menu())
    write_json(content / "data" / NS / "horizon/menu" / f"{ROLLER}.json", roller_menu())
    for name, category, color in MOB_EFFECTS:
        write_json(
            content / "data" / NS / "horizon/mob_effect" / f"{name}.json",
            {"category": category, "color": color},
        )
        # The HUD icon: the jar's own effect sprite, looked up by effect path.
        carry(jar, f"assets/{NS}/textures/mob_effect/{name}.png",
              content / "assets" / NS / "textures" / "mob_effect" / f"{name}.png")
    for name in PLAIN_ITEMS:
        write_json(content / "data" / NS / "horizon/item" / f"{name}.json",
                   plain_item_declaration())
    # The fish's items: a mob bucket holds one, a spawn egg stacks as vanilla's.
    for name in BUCKET_ITEMS:
        write_json(content / "data" / NS / "horizon/item" / f"{name}.json",
                   {"template": "minecraft:paper", "max_stack_size": 1})
    for name in EGG_ITEMS:
        write_json(content / "data" / NS / "horizon/item" / f"{name}.json",
                   {"template": "minecraft:paper"})
    for name, _min, _max, _combine, poison in AMOUNT_ITEMS:
        write_json(content / "data" / NS / "horizon/item" / f"{name}.json",
                   amount_item_declaration(poison))
    for food in FOODS:
        write_json(
            content / "data" / NS / "horizon/item" / f"{food.split(':', 1)[1]}.json",
            food_item_declaration(),
        )
    write_json(
        content / "data" / NS / "horizon/creative_tab" / "sushigocrafting.json",
        {
            "icon": f"{NS}:{BLOCK}",
            "items": [f"{NS}:{BLOCK}", f"{NS}:{BARREL}", f"{NS}:{COOKER}", f"{NS}:{COOLER}", f"{NS}:{ROLLER}"]
            + [f"{NS}:{state}" for state in AVOCADO_BLOCKS]
            + [f"{NS}:{name}" for name in ITEMS]
            + [f"{NS}:{seeds}" for _crop, seeds, _drop in CROPS]
            + [f"{NS}:{name}" for name in FISH_ITEMS]
            + FOODS,
            "title": "itemGroup.sushigocrafting",
        },
    )
    write_json(content / "data" / NS / "loot_table/blocks" / f"{BLOCK}.json", loot_table())
    write_json(content / "data" / NS / "loot_table/blocks" / f"{BARREL}.json",
               loot_table(BARREL))
    write_json(content / "data" / NS / "loot_table/blocks" / f"{COOKER}.json",
               loot_table(COOKER))
    write_json(content / "data" / NS / "loot_table/blocks" / f"{COOLER}.json",
               loot_table(COOLER))
    write_json(content / "data" / NS / "loot_table/blocks" / f"{ROLLER}.json",
               loot_table(ROLLER))
    for crop, seeds, drop in CROPS:
        write_json(content / "data" / NS / "loot_table/blocks" / f"{crop}.json",
                   crop_loot_table(crop, seeds, drop))
    write_json(content / "data" / NS / "loot_table/blocks/avocado_log.json",
               loot_table("avocado_log"))
    write_json(content / "data" / NS / "loot_table/blocks/avocado_sapling.json",
               loot_table("avocado_sapling"))
    write_json(content / "data" / NS / "loot_table/blocks/avocado_leaves.json",
               avocado_leaves_loot_table())
    write_json(content / "data" / NS / "loot_table/blocks/avocado_leaves_logged.json",
               avocado_leaves_logged_loot_table())
    # The harness's chest tables for the container-loot leg: one AmountItem
    # (`cheese`) and one plain item (`stick`), each alone, so a chest fill is
    # asserted to roll the first and leave the second untouched.
    for name, item in (("amount", f"{NS}:cheese"), ("plain", "minecraft:stick")):
        write_json(
            content / "data" / NS / "loot_table/harness" / f"{name}.json",
            {
                "type": "minecraft:chest",
                "pools": [
                    {
                        "rolls": 1,
                        "entries": [{"type": "minecraft:item", "name": item}],
                    }
                ],
            },
        )
    # The tree the sapling grows: a mod's own configured feature loads from the
    # content root's worldgen bundle, and the port's block_grow_feature hook
    # names it for its sapling.
    write_json(content / "data" / NS / "worldgen/feature/avocado_tree.json",
               avocado_tree_feature())
    # The tree's natural generation: the jar's placed feature and its plains
    # biome modifier, carried unchanged. 26.3 reads the same placement chain
    # (count over a weighted int list, in_square, the surface water depth
    # filter, a heightmap, biome) and the same neoforge:add_features shape, so
    # there is nothing to re-spell (docs/modding/src/how-to/content-mods.md).
    carry(jar, f"data/{NS}/worldgen/placed_feature/trees_avocado.json",
          content / "data" / NS / "worldgen/placed_feature/trees_avocado.json")
    carry(jar, f"data/{NS}/neoforge/biome_modifier/avocado.json",
          content / "data" / NS / "neoforge/biome_modifier/avocado.json")
    write_json(content / "data" / NS / "recipe" / f"{BLOCK}.json", board_recipe())
    write_json(content / "data" / NS / "recipe" / f"{BARREL}.json", barrel_recipe())
    write_json(content / "data" / NS / "recipe" / f"{COOKER}.json", rice_cooker_recipe())
    write_json(content / "data" / NS / "recipe" / f"{COOLER}.json", cooler_recipe())
    write_json(content / "data" / NS / "recipe" / f"{ROLLER}.json", roller_recipe())
    write_json(content / "data" / NS / "recipe/cleaver_knife.json", knife_recipe())
    write_json(content / "data" / NS / "recipe/combine_amount.json",
               combine_amount_recipe())
    for path, values in TAGS.items():
        write_json(content / "data" / Path(path).with_suffix(".json"), {"values": values})
    write_json(
        content / "data/minecraft/tags/block/mineable/axe.json",
        {"values": [f"{NS}:{BLOCK}", f"{NS}:{BARREL}", f"{NS}:{ROLLER}",
                    f"{NS}:avocado_log", f"{NS}:avocado_leaves_logged"]},
    )
    write_json(
        content / "data/minecraft/tags/block/mineable/pickaxe.json",
        {"values": [f"{NS}:{COOKER}", f"{NS}:{COOLER}"]},
    )
    # The jar's own tags for the crops: vanilla's crop tags (bees grow them) and
    # the seed tags are merged by the pack, so only this mod's members are listed.
    write_json(
        content / "data/minecraft/tags/block/crops.json",
        {"values": [f"{NS}:{crop}" for crop, _seeds, _drop in CROPS]},
    )
    write_json(
        content / "data/minecraft/tags/block/bee_growables.json",
        {"values": [f"{NS}:{crop}" for crop, _seeds, _drop in CROPS]},
    )

    files = sorted(
        path
        for tree in (content / "assets", content / "data")
        for path in tree.rglob("*")
        if path.is_file()
    )
    print(f"content: {len(files)} files under {content}/assets and {content}/data")


if __name__ == "__main__":
    main()
