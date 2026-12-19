# Sushi Go Crafting for Horizon — the machines, the sushi foods, the effects, the crops and the avocado tree

A clean-room Rust port of **Sushi Go Crafting 1.21-0.6.7**
([Buuz135/SushiGoCrafting](https://github.com/Buuz135/SushiGoCrafting), **MIT**)
for [Horizon](https://github.com/horizon-rust/horizon): Minecraft Java 26.3, one
flat SDK package (mod API **0.2**) built against the campaign pin
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` / mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

**One file ships:** `sushigocrafting.hmod` carries the code (`src/`) *and* the
content (`assets/`, `data/`), so installing it gives the blocks, the items and
the behaviour together.

## What it implements

### The machines' screen gauges (0.2.16)

The fermentation barrel's and the rice cooker's screens draw what their panels only
synced before: the tank gauge (a framed column filled from the bottom in the fluid's
colour - water blue, milk white, lava orange - to `amount / capacity` of its inner
height) and the progress arrow (filled left to right with the batch's progress). The
four menu data slots carry the bar and its total, the tank's millibuckets and a small
fluid ordinal, because a data slot is an int and the fluid id travels as a code. The
geometry is pure and unit tested (`runtime::gauge_fill`, `gauge_rect`, `arrow_rect`,
`gauge_data`); `src/barrel.rs` and `src/rice_cooker.rs` draw it from their
`screen_draw`.

### The cutting board's item renderer (0.2.15)

The board draws the stack in its slot on the board's surface, turned with its
`subfacing`, through `block_entity_submit` and the pin's item draw. The client's
copy of a block entity has no item slots, so the board's tick mirrors slot 0 into
a saved display compound with the host's own item codec and asks for one
block-entity sync; a chunk send carries the same compound through
`block_entity_update_tag`. An idle board answers `Unchanged`,
so it does not dirty its chunk every tick. The empty board draws nothing.

### The combine_amount recipe (0.2.14)

The jar's code-defined `CombineAmountItemRecipe` is a real crafting recipe now, not just
the cooler box's tick: `sushigocrafting:amount_combine_recipe` (the serializer its
`recipe/combine_amount.json` names) is registered under `minecraft:crafting`, so two
matching `AmountItem` stacks anywhere in a crafting grid give one stack of their capped
sum (`150 + 200` cheese gives `350`, never past the item's `maxCombineAmount`), and a
mismatched or over-cap pair gives nothing. `src/combine.rs` is the glue; the rule is
`runtime::grid_combine`, the same `stackMatches` the cooler box's tick uses; the jar's
empty recipe object is carried by `tools/assemble_content.py`.

### The avocado tree (slice 13, 0.2.13)

The jar's one tree, as four blocks: `avocado_log` and `avocado_leaves_logged` (log-like
pillars), `avocado_leaves` (a leaves block with its own `stage` 0..2) and
`avocado_sapling`. The sapling is a vanilla `SaplingBlock` whose `TreeGrower` names
`sushigocrafting:avocado_tree`; the port's `block_grow_feature` hook points the growth at
that feature, so a planted sapling grows the jar's own tree (an `avocado_log` trunk with
`avocado_leaves` around it) rather than its oak template's. The configured feature is
carried as a 26.3 worldgen JSON. A stage-1 leaf ripens to stage 2 on a random tick (one in
three), and a ripe leaf is harvested by hand: a right click gives one `sushigocrafting:avocado`
and sets the leaf back to stage 1 (the jar's `AvocadoLeavesBlock.useItemOn`). Breaking a leaf
runs the jar's carried loot table, which gives leaves (shears/silk touch), a sapling or a
stick - no avocado.

### The wasabi crop (slice 12, 0.2.12)

The fifth and last of the mod's crops: `sushigocrafting:wasabi_crop`, the same jar
shape as the others (`CustomCropBlock`, four ages, `maxAge` 3) on vanilla's
beetroots template. The `wasabi_seeds` item plants it on farmland, the engine's
crop random tick grows it, and it stops at age 3. Its loot table ships re-spelled
for 26.3: `sushigocrafting:wasabi_root` only when ripe, `wasabi_seeds` otherwise,
plus the age-3 fortune bonus. The jar's seed tag `c:seeds/wasabi` is carried, and
the harvested root is the input of the board's wasabi rule: it cuts into
`sushigocrafting:wasabi_paste` (amount 10..49) on the cutting board.

### The sesame crop (slice 11, 0.2.11)

The fourth of the mod's five crops: `sushigocrafting:sesame_crop`, the same jar
shape as rice, cucumber and soy (`CustomCropBlock`, four ages, `maxAge` 3) on
vanilla's beetroots template. The `sesame_seeds` item plants it on farmland, the
engine's crop random tick grows it, and it stops at age 3. Its loot table ships
re-spelled for 26.3: the singular `sushigocrafting:sesame_seed` only when ripe,
`sesame_seeds` otherwise, plus the age-3 fortune bonus. The jar's own spellings
are carried: the seed tag is `c:seeds/sesame`, the crop tag `c:crops/sesame_seed`.

### The soy crop (slice 10, 0.2.10)

The third of the mod's five crops: `sushigocrafting:soy_crop`, the same jar shape
as rice and cucumber (`CustomCropBlock`, four ages, `maxAge` 3) on vanilla's
beetroots template. The `soy_seeds` item plants it on farmland, the engine's crop
random tick grows it, and it stops at age 3. Its loot table ships re-spelled for
26.3: `sushigocrafting:soy_bean` only when ripe, seeds otherwise, plus the age-3
fortune bonus. The bean is the only member of the barrel's `#c:crops/soybean`
input, so the harvested bean ferments with water into soy sauce in the
fermentation barrel.

### The cucumber crop (slice 9, 0.2.9)

The second of the mod's five crops: `sushigocrafting:cucumber_crop`, the same jar
shape as rice (`CustomCropBlock`, four ages, `maxAge` 3) on vanilla's beetroots
template. The `cucumber_seeds` item plants it on farmland, the engine's crop
random tick grows it (light and hydrated-farmland speed as vanilla), and it stops
at age 3. Its loot table ships re-spelled for 26.3: `sushigocrafting:cucumber`
only when ripe, seeds otherwise, plus the age-3 fortune bonus. The jar's crop and
seed tags are carried, and `tools/check_crop.py` proves every ported crop in the
delivered package; in game the harvested cucumber also cuts on the board.

### The rice crop (slice 8, 0.2.8)

The first of the mod's five crops: `sushigocrafting:rice_crop`, on vanilla's
beetroots template - the one vanilla `CropBlock` with four ages on farmland, so the jar's
four-age ladder (`maxAge` 3), its blockstate and its loot condition carry unchanged. The
`rice_seeds` item plants it on farmland, the engine's crop random tick grows it (light and
hydrated-farmland speed as vanilla), and it stops at age 3. The jar's loot table ships
re-spelled for 26.3: rice only when ripe, seeds otherwise, plus the age-3 fortune bonus.
The jar's crop tags and seed tags are carried, and `tools/check_crop.py` proves the whole
shape in the delivered package.

### The three mob effects (slice 7, 0.2.7)

The jar's `acquired_taste`, `small_bites` and `steady_hands` are declared by the
package's content (beneficial, with the jar's own colours and HUD icons) and act
in the hooks the port already owns:

- **Acquired Taste** (`AcquiredTasteEffect`) adds the eaten food's nutrition and
  saturation again, scaled by Java's `(amplifier + 1) / 10` integer division:
  below level X nothing, at level X the whole value again.
- **Small Bites** (`SmallBitesEffect`) rolls `nextInt(9) <= amplifier + 1` on a
  finished food and, on a hit, hands back one of what the use left (the
  remainder of a container food, or one of a stack that is not empty yet) with
  the jar's level-up sound.
- **Steady Hands** (`SteadyHandsEffect`) adds `(amplifier + 1) * minAmount` to a
  cutting-board cut before the `maxCombineAmount` clamp (`AmountItem.random`).

### The sushi foods' eating (slice 6, 0.2.6)

The 34 generated foods are edible: eating one feeds the player the jar's own
dynamic hunger and saturation computed from the food's ingredient list and its
rolled weights (`FoodItem.Info`), and applies the effect list the ingredients
and consumed spices name (the weights also scale durations and levels). The
hunger is the ingredient hunger sum times the weights' multiplier (1.25 with no
weights, 0.9 when evenly balanced, 0.8 otherwise), the saturation is the
saturation sum times the same multiplier over `ingredients + 2`, and the effects
are every ingredient's and spice's `Add` first, then every `Modify`
(multiplying durations, shifting levels), then the weights' own modifier. The
three Sushi Go Crafting effects are not registered yet, so effects the pin cannot
name are skipped; the vanilla ones (speed, saturation, slow falling, fire
resistance) land. `/sushigocrafting food` reads the held food's computed values,
and `food_set <level> <saturation>` is a harness control that stands the player
at an exact food bar.

### The roller (slice 5, 0.2.5)

The weighing/crafting machine: six ingredient slots (the widest food type's
count) and two spice slots, a selected food type, a per-slot weight 0..4 and a
four-press craft progress, all in one block entity, with a menu whose screen is
drawn by the port: the type buttons down the left, a weight picker beside every
ingredient slot and the craft button. Four presses of the craft turn the
weighed ingredients into one of the jar's 34 generated sushi foods, which
carries its rolled weights (`sushigocrafting:food_weights`) and its spices
(`sushigocrafting:food_spices`) and drops at the block. The six food types and
their ingredient options are the jar's (`maki`, `gunkan`, `california`,
`nigiri`, `onigiri`, `temaki`); the weight roll is Java's `Random` seeded with
the level seed plus the type's `hashCode`, exactly as upstream. The foods eat
with their per-stack hunger, saturation and effects (slice 6).
`/sushigocrafting roller <x> <y> <z>` reads it;
`roller_set` and `roller_weight` are harness controls.

### The cooler box (slice 4, 0.2.4)

Twenty input slots and a menu. Every ten game ticks it combines the first two
matching `AmountItem` stacks (the same item, one each, their amounts adding up
to no more than the item's `maxCombineAmount`) into one stack of
`min(maxCombine, a + b)`. A broken box keeps its contents on the dropped item
and restores them when placed again. `/sushigocrafting cooler <x> <y> <z>` reads
it and `/sushigocrafting cooler_set <x> <y> <z> <slot> <item> <amount>` writes
one slot (harness controls).

The combine caps, from `SushiContent.Items`: avocado slices 1000, cucumber
slices 400, imitation crab 400, salmon fillet 4000, tuna fillet 6000, wasabi
paste 100, cheese 500, soy sauce 100, cooked rice 2000.

### The rice cooker (slice 3, 0.2.3)

Four rice slots, a fuel slot and one output, an **8,000 mB** water tank and a
**100-tick** bar. Fuel burns through the game's own burn-time table (200 ticks
per batch; a lava bucket keeps its bucket), and a finished batch gives
`cooked_rice` with `50 × the filled slots` as its amount, combined into an
existing stack up to 2,000, clears the rice, drains 1,000 mB and spends a
batch of burn. A water bucket fills the tank, and the tank never gives water
back to a bucket. `/sushigocrafting rice_cooker|water|burn` are the harness
readout and setters.

### The fermentation barrel (slice 2)

An input slot and an output slot, a **2,000 mB tank** and a **100-tick** bar, with
the jar's two recipes:

| Input | Fluid | Output | Amount |
|---|---|---|---|
| *(empty slot)* | 250 mB `minecraft:milk` | `sushigocrafting:cheese` | 50..249 |
| `#c:crops/soybean` | 250 mB `minecraft:water` | `sushigocrafting:soy_sauce` | 10..49 |

A bucket in hand fills the tank (water, lava or milk; the tank never gives fluid
back to a bucket), a batch drains 250 mB and puts the recipe's `AmountItem` in the
output slot, combining into a stack already holding one. An empty-hand click opens
the barrel's menu — two slots and the bar. Its own recipe is all vanilla (seven
planks, a wooden pressure plate and a furnace), so it is craftable in a bare 26.3.
`/sushigocrafting barrel <x> <y> <z>` reads it and `/sushigocrafting tank <x> <y>
<z> <fluid> <mb>` sets the tank (harness controls).

### The cutting board (slice 1)

The **cutting board**: one item slot that accepts only a cutting-board
ingredient, a knife in the hand that strokes it, **six strokes per cut**, and the
jar's **six recipes** giving their `AmountItem` with the jar's amount range
(`sushigocrafting:amount`):

| Input | Output | Amount |
|---|---|---|
| `#c:fruits/avocado` | `sushigocrafting:avocado_slices` | 100..499 |
| `minecraft:cod` | `sushigocrafting:imitation_crab` | 50..199 |
| `#c:crops/cucumber` | `sushigocrafting:cucumber_slices` | 50..199 |
| `#c:raw_fishes/salmon` | `sushigocrafting:salmon_fillet` | 500..1999 |
| `#c:raw_fishes/tuna` | `sushigocrafting:tuna_fillet` | 1000..2999 |
| `#c:crops/wasabi_root` | `sushigocrafting:wasabi_paste` | 10..49 |

Plus: the block's placement rotation (`subfacing`, toward the placer), the board's
own crafting recipe, an axe tag, a loot table, a creative tab, and two commands —
`/sushigocrafting board <x> <y> <z>` (the slot, the strokes, the next output) and
`/sushigocrafting clicks <x> <y> <z> <n>` (set the stroke count; a harness
control).

A knife is the **union** of `c:tools/knife` and the jar's own `c:tools/knives`, and
the content declares the cleaver under both names: upstream's code tests the
singular tag while its data ships only the plural one, so its own cleaver cannot
cut on its own board (fixed here — see `notes.md`, "Upstream defects fixed").

## What it does not (see `notes.md` §Gaps)

The two fish; worldgen and loot modifiers;
the guide book; and the remaining client halves (the board's knife animation, the
cooker's burn flame, the roller's block renderer, the foods' tooltip and weight
discovery markers, the tree's own renderer). The crops' `WaterCropBlock` water placement is not
expressed, and the avocado log's compiled collision shape stands on the oak template's
full cube.

The **ingredients** (cucumber, avocado, wasabi, fish, soy beans) are not growable or
catchable yet beyond the five crops and the avocado tree's ripe leaves, so give them in creative.
`minecraft:milk` is not a fluid Horizon models, so a pipe cannot fill the barrel's
tank with it; a bucket in hand can.

## Building and checking

The whole slice pipeline (ladder, package, e2e, inverted SELFTEST) runs hosted on
GitHub Actions through `ports/tools/gh-slice.sh` on
`test/github-actions-<mod>`; the dev host runs no cargo step at all:

```sh
bash ports/tools/gh-slice.sh prepare sushigocrafting
bash ports/tools/gh-slice.sh dispatch sushigocrafting
bash ports/tools/gh-slice.sh watch sushigocrafting <run-id>
bash ports/tools/gh-slice.sh mirror sushigocrafting <run-id>
```

The workflow runs `cargo fmt --check`, the unit tests, `cargo clippy --all-targets -- -D warnings`,
the package twice (byte-identical), `cargo horizon-mod check` and `fits --build 7ec3f5b`, and the
in-game check. The port's own tools are plain Python and run anywhere:
`python3 tools/check_tags.py` (the knife-tag fix) and `python3 tools/check_crop.py` (the crops'
four ages and loot) read the delivered `.hmod`.

`.horizon/sdk/` is staged from the campaign's SDK store (gitignored) and never
packed. `assets/` and `data/` are regenerated from the ATM10 jar by
`python3 tools/assemble_content.py` (reproducible: the same files, byte for byte;
see `CONTENT.md`).

## The in-game check

The hosted pipeline is the in-game leg (Tier G primary):

```sh
bash ports/tools/gh-slice.sh prepare sushigocrafting
bash ports/tools/gh-slice.sh dispatch sushigocrafting
bash ports/tools/gh-slice.sh watch sushigocrafting <run-id>
bash ports/tools/gh-slice.sh mirror sushigocrafting <run-id>
```

`tools/e2e.sh` takes a launcher-built `GAME=` (a native `.hmod` cannot load on an
unmodded game and has no `--dev-mod` route), an optional `CONTROL_GAME=` (the same
Nightly without the package; its ids must be unknown), and `SELFTEST=1` inverts
the newest family's assertion (the combine_amount recipe's result amount) so the run must fail
(`SELFTEST=avocado` is the avocado tree's first grown block, `SELFTEST=wasabi` the wasabi
crop's age, `SELFTEST=sesame` the sesame crop's,
`SELFTEST=soy` the soy one, `SELFTEST=effect` the Acquired Taste one). The launch is
`--offscreen`, not `--headless`: the menu legs need the client's renderer.

## Licence

MIT, read from the jar's `META-INF/neoforge.mods.toml` (licence rank 0); the
assets carried from the jar are the same MIT project's. See [`LICENSE`](LICENSE)
and [`LICENSE-NOTICE.md`](LICENSE-NOTICE.md), both inside the package.
Local-only until the maintainer approves publishing (`ARCHITECTURE.md` §8).
