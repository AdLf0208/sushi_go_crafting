#!/usr/bin/env python3
"""Prove every ported crop ships as the jar's four-age crop, in the delivered `.hmod`.

The jar's `CustomCropBlock`/`WaterCropBlock` is a `CropBlock` with four ages
(its blockstates are age=0..3, so `maxAge` is 3) and each loot table gives the
crop's item only at age 3 and seeds otherwise. The port declares each crop on
vanilla's beetroots template - the CropBlock with the same four-age ladder on
farmland - and the seed item as the crop's block item. This asserts the
delivered bytes carry that whole shape per crop: the block declaration, the
blockstate, the four models and their textures, the loot table and the seed
item. A package that drops one of them fails here instead of in a world.

    python3 tools/check_crop.py             # the delivered sushigocrafting.hmod
    python3 tools/check_crop.py --selftest  # prove the check can fail

Exit 0 when every piece of every crop is in the package, 1 otherwise.
"""
import argparse
import io
import json
from pathlib import Path
import sys
import zipfile
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
# The one flat SDK package: code and content in the same file, built by the
# hosted workflow and deployed to the port root (the deliverable).
PACKAGE = ROOT / "sushigocrafting.hmod"
NS = "sushigocrafting"
AGES = range(4)
# `CustomCropBlock.SHAPE_BY_AGE` (the jar): a full-width box 2, 6, 12 and 16
# pixels tall at age 0..3.
SHAPE_HEIGHTS = [2, 6, 12, 16]


class Crop(NamedTuple):
    """One crop family: its block, seed item, ripe drop and stage texture prefix."""

    crop: str
    seeds: str
    drop: str
    stage: str

    @property
    def block_id(self) -> str:
        return f"{NS}:{self.crop}"

    @property
    def seed_id(self) -> str:
        return f"{NS}:{self.seeds}"

    @property
    def drop_id(self) -> str:
        return f"{NS}:{self.drop}"

    @property
    def block(self) -> str:
        return f"data/{NS}/horizon/block/{self.crop}.json"

    @property
    def seed_item(self) -> str:
        return f"data/{NS}/horizon/item/{self.seeds}.json"

    @property
    def blockstate(self) -> str:
        return f"assets/{NS}/blockstates/{self.crop}.json"

    @property
    def loot(self) -> str:
        return f"data/{NS}/loot_table/blocks/{self.crop}.json"

    @property
    def seed_model(self) -> str:
        return f"assets/{NS}/models/item/{self.seeds}.json"

    @property
    def seed_item_def(self) -> str:
        return f"assets/{NS}/items/{self.seeds}.json"

    def model(self, age: int) -> str:
        return f"assets/{NS}/models/block/{self.crop}_{age}.json"

    def texture(self, age: int) -> str:
        return f"assets/{NS}/textures/block/{self.stage}_{age}.png"


# The crops the port ships - every crop of the jar.
CROPS = (
    Crop("rice_crop", "rice_seeds", "rice", "rice_stage"),
    Crop("cucumber_crop", "cucumber_seeds", "cucumber", "cucumber_stage"),
    Crop("soy_crop", "soy_seeds", "soy_bean", "soy_stage"),
    Crop("sesame_crop", "sesame_seeds", "sesame_seed", "sesame_stage"),
    Crop("wasabi_crop", "wasabi_seeds", "wasabi_root", "wasabi_stage"),
)


def json_file(files: dict[str, bytes], name: str) -> dict | None:
    """The parsed file, or None when the archive does not carry it."""
    raw = files.get(name)
    return None if raw is None else json.loads(raw)


def age_condition(condition: dict | None, crop: Crop) -> bool:
    """The 26.3 `match_block` condition on this crop at age 3."""
    return (
        isinstance(condition, dict)
        and condition.get("type") == "minecraft:match_block"
        and condition.get("blocks") == crop.block_id
        and (condition.get("state") or {}).get("age") == "3"
    )


def check_crop(files: dict[str, bytes], crop: Crop, label: str, echo: bool) -> list[str]:
    """Every piece of one crop in `files`; return the problems found."""
    problems = []

    def note(ok: bool, message: str) -> bool:
        if ok:
            if echo:
                print(f"  {label}: {message}")
        else:
            problems.append(f"{label}: {message}")
        return ok

    block = json_file(files, crop.block)
    note(block is not None, f"{crop.block} exists")
    if block is not None:
        note(block.get("template") == "minecraft:beetroots",
             f"the crop template is minecraft:beetroots (got {block.get('template')!r})")
        note(block.get("item") is False, "the crop has no block item of its own")
        note(block.get("block_item") == crop.seed_id,
             f"the crop's block item is {crop.seed_id} (got {block.get('block_item')!r})")
        shapes = block.get("shapes") or {}
        note(shapes.get("properties") == ["age"],
             f"the outline selects on age (got {shapes.get('properties')!r})")
        for age, height in enumerate(SHAPE_HEIGHTS):
            want = [[0, 0, 0, 1, height / 16, 1]]
            got = (shapes.get("values") or {}).get(str(age))
            note(got == want, f"the age-{age} outline is the jar's {height}px box (got {got!r})")
        collisions = block.get("collision_shapes") or {}
        note(collisions.get("properties") == ["age"],
             f"the collision selects on age (got {collisions.get('properties')!r})")
        for age in AGES:
            got = (collisions.get("values") or {}).get(str(age))
            note(got == [], f"the age-{age} collision is empty, as a CropBlock's (got {got!r})")

    states = json_file(files, crop.blockstate)
    note(states is not None, f"{crop.blockstate} exists")
    if states is not None:
        variants = states.get("variants") or {}
        for age in AGES:
            variant = variants.get(f"age={age}") or {}
            want = f"{NS}:block/{crop.crop}_{age}"
            note(variant.get("model") == want,
                 f"blockstate age={age} draws {want} (got {variant.get('model')!r})")
        note(len(variants) == len(AGES),
             f"the blockstate has exactly {len(AGES)} ages (got {len(variants)})")

    for age in AGES:
        crop_model = json_file(files, crop.model(age))
        note(crop_model is not None, f"{crop.model(age)} exists")
        if crop_model is not None:
            want = f"{NS}:block/{crop.stage}_{age}"
            got = (crop_model.get("textures") or {}).get("crop")
            note(got == want, f"model {age} uses {want} (got {got!r})")
        note(crop.texture(age) in files, f"{crop.texture(age)} exists")

    loot = json_file(files, crop.loot)
    note(loot is not None, f"{crop.loot} exists")
    if loot is not None:
        pools = loot.get("pools") or []
        note(len(pools) == 2, f"the loot table has two pools (got {len(pools)})")
        first = ((pools[0].get("entries") or [{}])[0]) if pools else {}
        children = first.get("children") or []
        note(first.get("type") == "minecraft:alternatives",
             "the first pool is an alternatives entry")
        note(len(children) == 2, f"the alternatives have two children (got {len(children)})")
        if len(children) == 2:
            note(children[0].get("name") == crop.drop_id and age_condition(children[0].get("condition"), crop),
                 f"a ripe crop drops {crop.drop_id} (age 3)")
            note(children[1].get("name") == crop.seed_id, f"a young crop drops {crop.seed_id}")
        if len(pools) > 1:
            note(age_condition(pools[1].get("condition"), crop),
                 "the bonus pool is age 3 only")
            bonus = ((pools[1].get("entries") or [{}])[0]) if pools[1] else {}
            note(bonus.get("name") == crop.seed_id
                 and (bonus.get("modifier") or {}).get("type") == "minecraft:apply_bonus",
                 f"the age-3 bonus is an extra {crop.seed_id} with the fortune formula")

    seeds = json_file(files, crop.seed_item)
    note(seeds is not None, f"{crop.seed_item} exists")
    if seeds is not None:
        note(seeds.get("template") == "minecraft:wheat_seeds",
             f"the seeds item's template is minecraft:wheat_seeds (got {seeds.get('template')!r})")
        note(seeds.get("block") == crop.block_id,
             f"the seeds plant {crop.block_id} (got {seeds.get('block')!r})")

    definition = json_file(files, crop.seed_item_def)
    note(definition is not None, f"{crop.seed_item_def} exists")
    seed_model = json_file(files, crop.seed_model)
    note(seed_model is not None, f"{crop.seed_model} exists")
    if seed_model is not None:
        for layer in (seed_model.get("textures") or {}).values():
            _, path = layer.split(":", 1)
            note(f"assets/{NS}/textures/{path}.png" in files, f"the seed texture {path}.png exists")
    return problems


def check(files: dict[str, bytes], label: str, echo: bool) -> list[str]:
    """Every piece of every crop in `files`; return the problems found."""
    problems = []
    for crop in CROPS:
        problems += check_crop(files, crop, label, echo)
    return problems


def check_bytes(data: bytes, label: str, echo: bool) -> list[str]:
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        return check({name: archive.read(name) for name in archive.namelist()}, label, echo)


def _zip(files: dict[str, bytes]) -> bytes:
    """A zip of `files`, in memory, for the selftest's defective copies."""
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", compression=zipfile.ZIP_DEFLATED) as archive:
        for name, data in files.items():
            archive.writestr(name, data)
    return buffer.getvalue()


def selftest(package: bytes, files: dict[str, bytes], problems: list[str]) -> int:
    """Put each defect back in memory; the same check must reject it."""
    print("== selftest: the defects must be caught ==")
    if problems:
        print("  (the real check already failed, as it must; the selftest shapes follow)")
    checked = 0
    for crop in CROPS:
        shapes = {}
        loot = json.loads(files.get(crop.loot, b"{}"))
        try:
            loot["pools"][0]["entries"][0]["children"][0]["condition"]["state"]["age"] = "2"
            shapes[f"{crop.crop}: the ripe drop at age 2"] = dict(files, **{crop.loot: json.dumps(loot).encode()})
        except (KeyError, IndexError, TypeError):
            pass
        shapes[f"{crop.crop}: a missing model"] = {k: v for k, v in files.items() if k != crop.model(2)}
        states = json.loads(files.get(crop.blockstate, b"{}"))
        try:
            states["variants"]["age=3"]["model"] = f"{NS}:block/{crop.crop}_2"
            shapes[f"{crop.crop}: the age=3 blockstate drawing the age-2 model"] = dict(
                files, **{crop.blockstate: json.dumps(states).encode()})
        except (KeyError, TypeError):
            pass
        seeds = json.loads(files.get(crop.seed_item, b"{}"))
        if "block" in seeds:
            seeds["block"] = "minecraft:wheat"
            shapes[f"{crop.crop}: the seeds planting vanilla wheat"] = dict(
                files, **{crop.seed_item: json.dumps(seeds).encode()})
        declaration = json.loads(files.get(crop.block, b"{}"))
        try:
            short = json.loads(json.dumps(declaration))
            short["shapes"]["values"]["3"] = [[0, 0, 0, 1, 0.5, 1]]
            shapes[f"{crop.crop}: the age-3 outline too short"] = dict(
                files, **{crop.block: json.dumps(short).encode()})
            solid = json.loads(json.dumps(declaration))
            solid["collision_shapes"]["values"]["0"] = [[0, 0, 0, 1, 0.125, 1]]
            shapes[f"{crop.crop}: the crop given a collision"] = dict(
                files, **{crop.block: json.dumps(solid).encode()})
        except (KeyError, TypeError):
            pass
        for label, defective in shapes.items():
            caught = check_bytes(_zip(defective), label, echo=False)
            if not caught:
                print(f"FAIL: the check accepted a package with {label}", file=sys.stderr)
                return 1
            print(f"  caught: {caught[0]}")
            checked += 1
    print(f"  selftest: {checked} defect shape(s) rejected")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--selftest", action="store_true",
                        help="run the check on copies with the defect put back; it must fail")
    args = parser.parse_args()

    if not PACKAGE.is_file():
        print(f"FAIL: missing {PACKAGE} (the hosted workflow builds it; "
              f"gh-slice.sh mirror deploys it)", file=sys.stderr)
        return 1

    package = PACKAGE.read_bytes()
    print(f"== the crops in {PACKAGE.relative_to(ROOT)} ==")
    problems = check_bytes(package, PACKAGE.name, echo=True)

    if args.selftest:
        with zipfile.ZipFile(io.BytesIO(package)) as archive:
            files = {name: archive.read(name) for name in archive.namelist()}
        code = selftest(package, files, problems)
        if code:
            return code

    if problems:
        for problem in problems:
            print(f"FAIL: {problem}", file=sys.stderr)
        return 1
    print(f"PASS: {len(CROPS)} crops ship with their four ages, textures, loot tables and seeds")
    return 0


if __name__ == "__main__":
    sys.exit(main())
