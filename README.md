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

### The jar's global loot modifiers (0.2.29)

The jar's two NeoForge global loot modifiers now run on the drops the pin's `loot_drops` hook
covers (a block's, a mob's or a player's use drops):

- **`grass_seeds`** (`SeedsLootModifier`): breaking `short_grass`, `fern`, `tall_grass` or
  `large_fern` replaces each `minecraft:wheat_seeds` stack with one weighted pick - wheat 100 of
  210, rice 25, sesame 10, wasabi 25, soy 25, cucumber 25 - at the same count.
- **`item_amount`** (`ItemAmountLootModifier`): every `AmountItem` stack in a roll becomes
  `AmountItem.random(null, level)` - the same item with an amount in its own `min..max` range,
  capped at its `maxCombineAmount`.

The rules are `runtime::{seed_loot_applies, seed_pick, amount_item, amount_roll}` (unit tested) and
`src/loot.rs` is the hook. The `AmountItem` table is now the jar's full twelve (`sesame_seed`,
`tobiko` and `shrimp` join the cooler's nine), so the cooler box and the combine recipe cap them
too. The e2e explodes a grass field and reads the dropped item entities: wheat seeds come back as
the jar's seeds (a dead-bush field converts nothing, and `SELFTEST=seed_loot` inverts the count),
and an allay's carried cheese drop carries a `sushigocrafting:amount` in 50..249 where a carried
stick stays plain.

### The roller's block renderer (0.2.27)

The roller now draws what it holds on the block, as the jar's `RollerRenderer` does: the two spice
slots first, then the six ingredient slots, each through the ingredient's own renderer from
`FoodRenderers` - a thin flat sheet (rice, nori), a tinted box (the fish, the vegetables) whose
height and length grow with the slot's weight, or the ingredient's item turned and half-scaled on
the block (soy sauce, wasabi). The pose starts at the roller's `subfacing` (north at the origin,
south at the far corner turned 180, east `Axis.YN` 90, west +90, at the jar's 0.03 height), and each
drawn shape advances a cursor for the next one by its returned offset, exactly as upstream's
`Pair` does. The plan is the pure `runtime::roller_draw_plan` (with `roller_pose` and the shape
table, all unit tested); the glue is a `block_entity_submit` on the roller's Part that draws the
boxes with the jar's `roller_texture` and the items with `GROUND`. The client's block-entity copy
has no item slots, so the tick mirrors the eight slots into a saved `Render` compound and syncs it
once when it changes (the board's display pattern). The e2e proves it frame by frame from the same
camera: an empty roller twice is the stable baseline, one ingredient in slot 0 changes the block
face, a spice draws its item too, clearing both returns the frame to the empty one, and
`SELFTEST=1` inverts the changed-pixel assertion.

### The selector's discovered pointer (0.2.26)

The roller's weight bars now draw the jar's perfect pointer - the 2x1 sprite at `(9,223)` of
`roller.png` - on every slot whose (food type, slot) weight the player has discovered, at the row of
the discovered weight (`RollerWeightSelectorButtonComponent.drawForeground`:
`(4 - discovered) * (bar height / 4) - 1`), one pixel right and one down from the weight pointer, over
it. `runtime::discovered_weight` is the rule (unit tested: the selected type's key only, and a
discovered 0 is a discovery). The read side is the pin's read-only attachment snapshot
(`AttachmentQueries::query` on `&dyn ClientHost` + `AttachmentHolder::Player`), because the screen
draw host is shared and has no mutable attachment store; the synced
`SUSHI_WEIGHT_DISCOVERY` copy is what the jar's client reads too. The e2e proves it frame by frame:
after `maki-1=4` and `maki-2=1` are discovered, each bar differs from its pre-discovery frame by the
2x1 pointer at the discovered weight's row (slot 1's at weight 4), moving a weight pointer leaves the
discovered pointer where it was, and `SELFTEST=1` inverts the marker count.

### The weight discovery (0.2.25)

The roller now remembers the perfect weights a player has rolled, as the jar's
`SushiWeightDiscoveryCapability` player attachment does: when a finished roll lands an ingredient
slot at exactly 0 for a (food type, slot) pair the player has never discovered, the pair and the
weight are saved on the player (kept on death, synced to the client) and the jar's two lines -
*You have discovered a new perfect weight!* - are shown. The jar shows them in a
`PerfectionToast`; the pin has no mod-facing toast creation call (`Hooks::toast_add` only shapes
toasts the game already makes) and no toast readback, so the port shows them in the action bar:
the nearest surface, a stated difference. `runtime::new_discoveries` is the rule (a perfect
value on a real ingredient, once per pair; unit tested), `/sushigocrafting discovery` reads the
saved map back, and the e2e proves it in game: a non-perfect roll leaves the action bar empty
and the map empty, a perfect one shows the line and saves `maki-1=4,maki-2=1`, and a repeat
roll announces nothing.

### The food tooltip (0.2.24)

The generated foods now show the jar's `FoodItem.appendHoverText` lines when hovered: the
ingredients with their weight markers (an arrow up or down, red at one and dark red past it, a
gold dot for a perfect weight), the spices, the balance tag (Perfect / Weirdly Balanced / Almost
Hollow / Overflowing), a blank line and then the shift hint - or, with shift held, the effect list
with each effect's seconds and level (and hunger and saturation with alt). The lines are assembled
by the pure `runtime::food_tooltip` (unit tested, with the marker and tag rules) and delivered by a
tooltip appender registered for `minecraft:food` that answers only for this package's foods. The
e2e measures the tooltip's box in the inventory frame by frame: nine lines are 98 GUI pixels, a
plain stick's one line 24, and the inverted `SELFTEST=1` leg fails on the expected line count.

### The rice cooker's burn flame (0.2.23)

The cooker's screen now draws its burn: the menu carries a fifth data slot with
the remaining burn ticks, and the screen draws a flame beside the fuel slot whose
height is the burn's fraction of one coal's 1,600 ticks (`runtime::flame_rect`,
unit tested; a longer-burning fuel clamps at full). The e2e proves it frame by
frame from the menu's own screenshots: with half a coal's burn the changed
flame region is exactly half the inner column, and a coal in the fuel slot
draws the whole column; the inverted `SELFTEST=1` leg asserts the whole column
where half is expected and fails.

### The avocado leaves' bone meal (0.2.22)

The jar's `AvocadoLeavesBlock` is a `BonemealableBlock` too: any stage above 0
is a valid target, only a stage-1 leaf actually grows, and the meal sets the
leaf to stage 2 (`performBonemeal`). `src/avocado.rs`'s `LeavesBonemealPart`
answers the pin's three hooks with exactly that rule; `runtime::avocado_takes_bonemeal`,
`avocado_bonemeal_succeeds` and `avocado_bonemeal_next` are the rules, unit tested. The e2e
proves each stage in game through `ctl block`: a stage-0 leaf refuses the meal and
stays 0, a stage-1 leaf grows to 2, and a stage-2 leaf is harvested by the same
click (one avocado, back to stage 1) because the jar's `useItemOn` runs before
the item's use - so no meal can carry a leaf past ripe. The inverted
`SELFTEST=1` leg expects stage 1 after the meal and fails.

### The avocado tree's natural generation (0.2.21)

The tree generates in the world as the jar has it: the carried placed feature
`data/sushigocrafting/worldgen/placed_feature/trees_avocado.json` (the jar's placement chain - a
weighted count of one attempt on one chunk in twenty, squared, above water, on the ocean floor,
per biome) and `data/sushigocrafting/neoforge/biome_modifier/avocado.json`, which adds it to
`minecraft:plains` at the vegetal decoration step. Both files are the jar's, byte for byte: 26.3
reads the same placement modifiers and the same `neoforge:add_features` shape. The port's unit
test pins both files' exact values, and the e2e proves them in game: `/place feature
sushigocrafting:avocado_tree` places the tree (a vanilla oak beside it as the differential), and a
fresh Overworld plains generates `sushigocrafting:avocado_log` naturally (`ctl find-block`), read
where `execute if biome` says plains; the inverted `SELFTEST=1` leg expects no generated tree and
fails.

### The refused rice-seed click keeps its seed (0.2.20)

A click the rice crop refuses used to cost one seed. The client's dry-run
prediction runs the placement on a `DryLevel`, which does not dispatch a block
Part's `state_for_placement`/`may_place_on` answers, so the beetroots template
alone decided: on farmland (which the template accepts, and the jar's
`WaterCropBlock` does not) it predicted a placement and consumed a seed the
server never placed. The `rice_seeds` item now carries a Part answering
`use_on` with the jar's own two rules - a full water source over dirt - so the
refused click ends before the prediction consumes anything, on both sides.
`runtime::rice_seed_plants` is the rule, unit tested; the e2e holds exactly two
seeds, clicks farmland and asserts the count is still two with nothing placed
and no item entity, and its inverted `SELFTEST=seed` (the `SELFTEST=1` default)
asserts the dropped count and fails.

### The crops' bone meal (0.2.19)

Every crop takes bone meal by the jar's own rule: `CustomCropBlock.getBonemealAgeIncrease`
is vanilla's `Mth.nextInt(level.random, 2, 5)` draw divided by 3, so one application
raises a crop by 0 or 1 age where the beetroots template alone jumps by the raw draw.
`src/crops.rs`'s `BonemealPart` answers the pin's `is_valid_bonemeal_target` (an unripe
crop), `is_bonemeal_success` (true, as a `CropBlock`) and `perform_bonemeal` (the capped
increase, written with the jar's `setBlock(..., 2)` flags) for all five crops; the rules
are `runtime::bonemeal_age_increase`, `crop_takes_bonemeal` and `bonemeal_age`, unit
tested. The rice crop's extra water gate on the target question is `blocked(no fluid
state)`: a content block cannot carry the water its `WaterCropBlock` holds. The e2e applies
bone meal to a crop at age 0 and reads every application back through `ctl block`: each
one raises the age by at most one, and the inverted `SELFTEST=bonemeal` (the `SELFTEST=1`
default) expects the impossible age 2 and fails.

### The crops' compiled halves (0.2.18)

The rice crop's `WaterCropBlock` rules are real now: `rice_seeds` plants only into a
full water source (`getStateForPlacement` reads the fluid at the position the crop
goes in), the rice crop stands on dirt only (its ground predicate, not the other
crops' farmland), and a farmland click plants nothing and keeps the stack. The rice
crop's Part answers the pin's `state_for_placement` and `may_place_on` hooks; the
rules are `runtime::rice_plants_in` and `runtime::rice_may_stand_on`, unit tested.
Every crop also declares the jar's `SHAPE_BY_AGE` outline (a full-width box 2, 6, 12
and 16 pixels tall at age 0..3) with an empty collision, as a `CropBlock` has;
`tools/check_crop.py` proves both tables in the delivered package and the e2e probes
the outline in game at every rice age and one age of each other crop.

### The cutting board's exact pose and random tilt (0.2.17)

The board's item is drawn exactly as upstream's `CuttingBoardRenderer` draws it:
translated to the block's centre at `0.5, 0.1, 0.5`, turned by the board's facing
(north 0, south 180, east -90, west +90 degrees about Y), tilted by its own random
draw, rotated +90 about X and drawn `FIXED` at a 0.5 scale. The tilt is
`new Random(clicks + pos.asLong())` with `nextInt(15) - nextInt(15)` degrees about
`Axis.YN`, so it is a pure function of the saved stroke count and the block
position: `runtime::board_tilt` (on the port's `JavaRandom`, the roller's own),
pinned against an independent Python oracle of Java's Random
(`tools/tilt_expected.py`). `/sushigocrafting pose <x> <y> <z>` reads the seed and
the tilt back in game.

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
paste 100, cheese 500, soy sauce 100, cooked rice 2000, sesame seed 200,
tobiko 100, shrimp 100.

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
own crafting recipe, an axe tag, a loot table, a creative tab, and three commands —
`/sushigocrafting board <x> <y> <z>` (the slot, the strokes, the next output),
`/sushigocrafting pose <x> <y> <z>` (the renderer's seed and tilt) and
`/sushigocrafting clicks <x> <y> <z> <n>` (set the stroke count; a harness
control).

A knife is the **union** of `c:tools/knife` and the jar's own `c:tools/knives`, and
the content declares the cleaver under both names: upstream's code tests the
singular tag while its data ships only the plural one, so its own cleaver cannot
cut on its own board (fixed here — see `notes.md`, "Upstream defects fixed").

## What it does not (see `notes.md` §Gaps)

The guide book; and the remaining client halves (the board's knife animation,
the roller's exact per-face UVs, the tree's own renderer). The jar's two fish
(`ShrimpEntity`, `TunaEntity`) are general entity types with their own state,
swimming, drying and drops; at this pin a general row has no renderer, no
natural spawning and no player-attack route, so the harness spawns them through
the pin's own insertion path and they die of drying out of water. The crops'
`WaterCropBlock` water placement is not
expressed, and the avocado log's compiled collision shape stands on the oak template's
full cube.

The **ingredients** (cucumber, avocado, wasabi, fish, soy beans) are not growable or
catchable yet beyond the five crops, the avocado tree's ripe leaves and the two fish, so give them in creative.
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
the newest family's assertion (the converted grass-seed count);
`SELFTEST=seed_loot` the same one, `SELFTEST=fish` the dried shrimp's drop,
`SELFTEST=roller_render` the roller's block-renderer changed pixels, `SELFTEST=pointer` the weight selector's
discovered pointer count, `SELFTEST=avocado_gen`
the naturally generated avocado tree's count, `SELFTEST=seed`
the refused rice-seed click, `SELFTEST=avocado` the avocado tree's first grown block,
`SELFTEST=wasabi` the wasabi
crop's age, `SELFTEST=sesame` the sesame crop's,
`SELFTEST=soy` the soy one, `SELFTEST=effect` the Acquired Taste one). The launch is
`--offscreen`, not `--headless`: the menu legs need the client's renderer.

## Licence

MIT, read from the jar's `META-INF/neoforge.mods.toml` (licence rank 0); the
assets carried from the jar are the same MIT project's. See [`LICENSE`](LICENSE)
and [`LICENSE-NOTICE.md`](LICENSE-NOTICE.md), both inside the package.
Local-only until the maintainer approves publishing (`ARCHITECTURE.md` §8).
