// The Sushi Go Crafting cutting board's rules, with no game access.
//
// Ported from Sushi Go Crafting 1.21-0.6.7 (`CuttingBoardTile`,
// `CuttingBoardRecipe`, `AmountItem`, `SushiContent.Items`); every constant
// below names the file it came from. This module is the standalone crate lib
// (`cargo test`) and is injected into the game as `crate::game::sushigocrafting`.

/// Knife strokes one cut takes. Upstream: `++click; if (click > 5)`, so the
/// sixth stroke cuts (`tile/machinery/CuttingBoardTile.java`).
pub const CLICKS_PER_CUT: u32 = 6;

/// The item tags that count as a knife: upstream's code tests `c:tools/knife`
/// and its own data ships `c:tools/knives` (see `FINDINGS.md`).
pub const KNIFE_TAGS: [&str; 2] = ["c:tools/knife", "c:tools/knives"];

/// A recipe input selector, as `recipe/cutting_board/*.json` writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// `"input": {"item": "minecraft:cod"}`.
    Id(&'static str),
    /// `"input": {"tag": "c:crops/cucumber"}`.
    Tag(&'static str),
}

/// An `AmountItem`'s bounds: `amountItem(id, category, min, max, combine, …)`
/// in `proxy/SushiContent.java`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Amount {
    /// `minAmount`.
    pub min: u32,
    /// `maxAmount` (exclusive: `nextInt(max - min)`).
    pub max: u32,
    /// `maxCombineAmount`, which caps a single stack.
    pub max_combine: u32,
}

/// One cutting-board recipe: what it takes, what it gives, how much.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardRecipe {
    pub input: Input,
    pub output: &'static str,
    pub amount: Amount,
}

/// The jar's six recipes, in file order
/// (`data/sushigocrafting/recipe/cutting_board/`), with the ingredient each
/// name maps to (`api/impl/FoodIngredient.java`) and its amount bounds.
pub const BOARD_RECIPES: [BoardRecipe; 6] = [
    BoardRecipe {
        input: Input::Tag("c:fruits/avocado"),
        output: "sushigocrafting:avocado_slices",
        amount: Amount {
            min: 100,
            max: 500,
            max_combine: 1000,
        },
    },
    BoardRecipe {
        input: Input::Id("minecraft:cod"),
        output: "sushigocrafting:imitation_crab",
        amount: Amount {
            min: 50,
            max: 200,
            max_combine: 400,
        },
    },
    BoardRecipe {
        input: Input::Tag("c:crops/cucumber"),
        output: "sushigocrafting:cucumber_slices",
        amount: Amount {
            min: 50,
            max: 200,
            max_combine: 400,
        },
    },
    BoardRecipe {
        input: Input::Tag("c:raw_fishes/salmon"),
        output: "sushigocrafting:salmon_fillet",
        amount: Amount {
            min: 500,
            max: 2000,
            max_combine: 4000,
        },
    },
    BoardRecipe {
        input: Input::Tag("c:raw_fishes/tuna"),
        output: "sushigocrafting:tuna_fillet",
        amount: Amount {
            min: 1000,
            max: 3000,
            max_combine: 6000,
        },
    },
    BoardRecipe {
        input: Input::Tag("c:crops/wasabi_root"),
        output: "sushigocrafting:wasabi_paste",
        amount: Amount {
            min: 10,
            max: 50,
            max_combine: 100,
        },
    },
];

/// What one knife stroke does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stroke {
    /// The board counts the stroke; the value is the new stroke count.
    Counting(u32),
    /// The strokes are done: cut once and reset the count to zero.
    Cut,
}

/// The recipe whose input accepts `item`, given an item-tag lookup.
pub fn recipe_for(item: &str, in_tag: impl Fn(&str, &str) -> bool) -> Option<&'static BoardRecipe> {
    BOARD_RECIPES.iter().find(|recipe| match recipe.input {
        Input::Id(id) => id == item,
        Input::Tag(tag) => in_tag(item, tag),
    })
}

/// Whether the board's input filter takes `item`: some recipe's input matches.
pub fn accepts(item: &str, in_tag: impl Fn(&str, &str) -> bool) -> bool {
    recipe_for(item, in_tag).is_some()
}

/// Whether `item` may stroke the board (`CuttingBoardTile.KNIFE`).
pub fn is_knife(item: &str, in_tag: impl Fn(&str, &str) -> bool) -> bool {
    KNIFE_TAGS.iter().any(|tag| in_tag(item, tag))
}

/// One knife stroke, from the count of strokes already made.
pub fn stroke(clicks: u32) -> Stroke {
    let next = clicks.saturating_add(1);
    if next >= CLICKS_PER_CUT {
        Stroke::Cut
    } else {
        Stroke::Counting(next)
    }
}

/// The amount a cut gives: `min(max_combine, min + roll)`, where `roll` is
/// `nextInt(max - min)`; no Steady Hands.
pub fn cut_amount(amount: Amount, roll: u32) -> u32 {
    cut_amount_with_extra(amount, roll, 0)
}

/// The amount a cut gives with Steady Hands' `extra`:
/// `min(maxCombine, extra + nextInt(max - min) + min)` (`AmountItem.random`).
pub fn cut_amount_with_extra(amount: Amount, roll: u32, extra: u32) -> u32 {
    let span = amount.max.saturating_sub(amount.min).max(1);
    let roll = roll.min(span - 1);
    amount
        .min
        .saturating_add(roll)
        .saturating_add(extra)
        .min(amount.max_combine)
}

/// Steady Hands' extra on one cut (`AmountItem.random`):
/// `(amplifier + 1) * min`.
pub fn steady_hands_extra(amplifier: i32, min: u32) -> u32 {
    u32::try_from(amplifier.max(0) + 1)
        .unwrap_or(u32::MAX)
        .saturating_mul(min)
}

/// How many of `held` a single slot takes: none for another item, none when it
/// is full, otherwise what fits under `max`.
pub fn fits(slot: Option<(&str, u32)>, item: &str, held: u32, max: u32) -> u32 {
    let used = match slot {
        Some((slot_item, count)) if slot_item == item => count,
        Some(_) => return 0,
        None => 0,
    };
    max.saturating_sub(used).min(held)
}

/// The horizontal `subfacing` a placer with `yaw` (degrees, 0 south, 90 west)
/// gives the block: Titanium's `RotationType.FOUR_WAY` turns it toward its
/// placer, as `industrialforegoing` reads the same property.
pub fn facing_for_yaw(yaw: f32) -> &'static str {
    let quarter = ((f64::from(yaw) / 90.0 + 0.5).floor() as i64 & 3) as u8;
    match quarter {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

/// The `/sushigocrafting board` readout line, for players and for the harness.
pub fn summary(
    pos: [i32; 3],
    slot: Option<(&str, u32)>,
    clicks: u32,
    recipe: Option<&BoardRecipe>,
) -> String {
    let input = match slot {
        Some((item, count)) => format!("input={item} x{count}"),
        None => "input=none".to_owned(),
    };
    let next = match recipe {
        Some(recipe) => format!(
            "next={} {}..{}",
            recipe.output,
            recipe.amount.min,
            recipe.amount.max - 1
        ),
        None => "next=none".to_owned(),
    };
    format!(
        "sushigocrafting:cutting_board at {} {} {}: {input} clicks={clicks}/{CLICKS_PER_CUT} {next}",
        pos[0], pos[1], pos[2]
    )
}

/// `BlockPos.asLong`: x in the top 26 bits, z in the middle 26, y in the low
/// 12 (vanilla's packing, sign-extended through the masks).
pub fn block_pos_as_long(pos: [i32; 3]) -> i64 {
    let [x, y, z] = pos;
    (i64::from(x & 0x3FF_FFFF) << 38) | (i64::from(z & 0x3FF_FFFF) << 12) | i64::from(y & 0xFFF)
}

/// The board item's random Y tilt in degrees: upstream's
/// `new Random(clicks + pos.asLong())` with `nextInt(15) - nextInt(15)`.
pub fn board_tilt(clicks: u32, pos: [i32; 3]) -> i32 {
    let mut random = JavaRandom::new(block_pos_as_long(pos).wrapping_add(i64::from(clicks)));
    random.next_int(15) as i32 - random.next_int(15) as i32
}

/// Where and how the board draws the item in its slot
/// (`CuttingBoardRenderer.render`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemPose {
    /// The translation, in blocks from the block's corner.
    pub at: [f32; 3],
    /// The Y rotation in degrees: the facing, then the tilt's `Axis.YN`.
    pub yaw: f32,
    /// The X rotation in degrees (`Axis.XP`).
    pub pitch: f32,
    /// The uniform scale.
    pub scale: f32,
}

/// `CuttingBoardRenderer.render`: `translate(0.5, 0.1, 0.5)`, the board's
/// facing about Y (north none, south 180, east `Axis.YN` 90, west `Axis.YP`
/// 90), the tilt about `Axis.YN`, `+90` about X (`Axis.XP`) and a 0.5 scale.
pub fn item_pose(subfacing: &str, tilt: i32) -> ItemPose {
    let facing = match subfacing {
        "east" => -90.0,
        "south" => 180.0,
        "west" => 90.0,
        _ => 0.0,
    };
    ItemPose {
        at: [0.5, 0.1, 0.5],
        // Axis.YN.rotationDegrees(t) turns t degrees about -Y: -t about +Y.
        yaw: facing - tilt as f32,
        pitch: 90.0,
        scale: 0.5,
    }
}

// ---------------------------------------------------------------------------
// The fermentation barrel (`FermentationBarrelTile`, `FermentingBarrelRecipe`)
// ---------------------------------------------------------------------------

/// The barrel's tank, `FluidTankComponent("fluid", 2000, 59, 46)`.
pub const BARREL_TANK_MB: u32 = 2_000;
/// One batch's bar, `ProgressBarComponent(93, 48, 100)`.
pub const BARREL_TICKS: u32 = 100;
/// A bucket, vanilla's `FluidType.BUCKET_VOLUME`: what a bucket in hand moves
/// into or out of a tank (`FluidUtil.interactWithFluidHandler`).
pub const BUCKET_MB: u32 = 1_000;

/// `minecraft:milk`, the cheese recipe's fluid. NeoForge models it as a fluid;
/// see `notes.md` on why the port moves it itself.
pub const MILK: &str = "minecraft:milk";
/// The soy recipe's fluid.
pub const WATER: &str = "minecraft:water";

/// One `recipe/fermenting_barrel/*.json` row: an optional item input, the fluid
/// a batch drains, the item it gives and that item's amount bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarrelRecipe {
    /// `"input": {"tag": …}`, or `None` for `"input": []` — `Ingredient.EMPTY`,
    /// which `Ingredient.test` answers true only for an **empty** stack.
    pub input: Option<Input>,
    /// The fluid and the millibuckets one batch drains (`"fluid": {…}`).
    pub fluid: (&'static str, u32),
    pub output: &'static str,
    pub amount: Amount,
}

/// The jar's two recipes (`data/sushigocrafting/recipe/fermenting_barrel/`),
/// with the `amountItem(…)` bounds of the items they give
/// (`SushiContent.Items`: `cheese` 50/250/500, `soy_sauce` 10/50/100).
pub const BARREL_RECIPES: [BarrelRecipe; 2] = [
    BarrelRecipe {
        input: None,
        fluid: (MILK, 250),
        output: "sushigocrafting:cheese",
        amount: Amount {
            min: 50,
            max: 250,
            max_combine: 500,
        },
    },
    BarrelRecipe {
        input: Some(Input::Tag("c:crops/soybean")),
        fluid: (WATER, 250),
        output: "sushigocrafting:soy_sauce",
        amount: Amount {
            min: 10,
            max: 50,
            max_combine: 100,
        },
    },
];

/// Whether a recipe's item input takes the board's slot: `Ingredient.EMPTY`
/// (an `"input": []`) matches only an empty slot, an item or tag matches what
/// the item is in.
pub fn barrel_input_matches(
    recipe: &BarrelRecipe,
    input: Option<&str>,
    in_tag: impl Fn(&str, &str) -> bool,
) -> bool {
    match (recipe.input, input) {
        (None, None) => true,
        (None, Some(_)) => false,
        (Some(_), None) => false,
        (Some(Input::Id(id)), Some(item)) => id == item,
        (Some(Input::Tag(tag)), Some(item)) => in_tag(item, tag),
    }
}

/// The recipe the barrel's tank and slot satisfy, in file order, as upstream's
/// `canStart` filters them: the input matches, the tank holds the recipe's
/// fluid with at least the recipe's millibuckets, and the output slot can take
/// one more.
pub fn barrel_recipe(
    input: Option<&str>,
    tank: Option<(&str, u32)>,
    in_tag: impl Fn(&str, &str) -> bool,
) -> Option<&'static BarrelRecipe> {
    BARREL_RECIPES.iter().find(|recipe| {
        barrel_input_matches(recipe, input, &in_tag)
            && tank.is_some_and(|(fluid, mb)| fluid == recipe.fluid.0 && mb >= recipe.fluid.1)
    })
}

/// Whether the barrel may start a batch: a recipe matches **and** its output
/// slot can take one more (`canStack`: empty, or the same item under
/// `maxCombineAmount`).
pub fn barrel_startable(
    input: Option<&str>,
    tank: Option<(&str, u32)>,
    output: Option<(&str, u32)>,
    in_tag: impl Fn(&str, &str) -> bool,
) -> Option<&'static BarrelRecipe> {
    let recipe = barrel_recipe(input, tank, in_tag)?;
    output_can_take(output, recipe).then_some(recipe)
}

/// `canStack`: an empty output slot, or the same item with room under its
/// `maxCombineAmount` (`AmountItem` stacks are one item whose amount grows).
pub fn output_can_take(output: Option<(&str, u32)>, recipe: &BarrelRecipe) -> bool {
    match output {
        None => true,
        Some((item, amount)) => item == recipe.output && amount < recipe.amount.max_combine,
    }
}

/// What one server tick of the bar does: count it, finish it, or reset it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Nothing matches: the bar resets to zero (`setCanReset`).
    Reset,
    /// The bar counts up; the value is the new progress.
    Counting(u32),
    /// The bar is full: one batch, then it starts again from zero.
    Finish,
}

/// One tick of `ProgressBarComponent`: up when the barrel can start, to
/// [`BARREL_TICKS`] when it finishes, and back to zero when it cannot.
pub fn barrel_step(progress: u32, startable: bool) -> Step {
    if !startable {
        return Step::Reset;
    }
    let next = progress.saturating_add(1);
    if next >= BARREL_TICKS {
        Step::Finish
    } else {
        Step::Counting(next)
    }
}

/// What one finished batch leaves behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Batch {
    /// The input slot's count after the batch; `None` when it empties.
    pub input_left: Option<u32>,
    /// The tank after the batch; `None` when it empties.
    pub fluid_left: Option<(&'static str, u32)>,
    /// The output slot's amount after the batch (it always holds one item).
    pub output_amount: u32,
}

/// `onFinish`: one batch of `recipe`, given the slots it read. The input
/// shrinks by one when the recipe has one, the tank drains the recipe's
/// millibuckets, and the output takes the rolled amount (upstream:
/// `AmountItem.random`, then `combineStacks` into a slot already holding one).
pub fn barrel_finish(
    recipe: &BarrelRecipe,
    input: Option<(&str, u32)>,
    tank: Option<(&str, u32)>,
    output: Option<(&str, u32)>,
    roll: u32,
) -> Batch {
    let input_left = match (recipe.input, input) {
        (Some(_), Some((_, count))) => count.checked_sub(1).filter(|left| *left > 0),
        (None, Some((_, count))) => Some(count),
        (_, None) => None,
    };
    let fluid_left = tank.and_then(|(_, mb)| {
        mb.checked_sub(recipe.fluid.1)
            .filter(|left| *left > 0)
            .map(|left| (recipe.fluid.0, left))
    });
    let rolled = cut_amount(recipe.amount, roll);
    Batch {
        input_left,
        fluid_left,
        output_amount: combined_amount(output, recipe.output, rolled, recipe.amount.max_combine),
    }
}

/// The output slot's amount after a batch: the roll alone into an empty or
/// different slot, `min(maxCombine, have + roll)` into one holding the same
/// item (`AmountItem.combineStacks`).
pub fn combined_amount(
    output: Option<(&str, u32)>,
    item: &str,
    rolled: u32,
    max_combine: u32,
) -> u32 {
    match output {
        Some((have_item, have)) if have_item == item => {
            have.saturating_add(rolled).min(max_combine)
        }
        _ => rolled.min(max_combine),
    }
}

/// What a right click with a container in hand does to the barrel's tank. The
/// barrel's tank is `FluidTankComponent.Action.FILL`: a container in hand fills
/// it, and it never drains into one — the machine drains itself on a batch
/// (`drainForced`), so a player gets no fluid back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bucket {
    /// Put a bucket of this fluid in: the hand keeps the empty bucket.
    Fill { fluid: &'static str },
    /// A bucket the tank cannot take, or an empty bucket the tank never gives to.
    Refused,
    /// Not a bucket: another fluid container, or nothing.
    NotYours,
}

/// `minecraft:lava`, which no recipe needs but the tank still takes.
const LAVA: &str = "minecraft:lava";
/// The full buckets and the fluid each holds.
const FULL_BUCKETS: [(&str, &str); 3] = [
    ("minecraft:water_bucket", WATER),
    ("minecraft:lava_bucket", LAVA),
    ("minecraft:milk_bucket", MILK),
];

/// A click with `held` on a tank holding `tank` (fluid, millibuckets), for the
/// barrel's 2,000 mB tank. A full bucket fills it when the tank has room and is
/// empty or holds the same fluid; an empty bucket is refused.
pub fn bucket_click(held: &str, tank: Option<(&str, u32)>) -> Bucket {
    let Some((_, fluid)) = FULL_BUCKETS.iter().find(|(item, _)| *item == held) else {
        return if held == "minecraft:bucket" {
            Bucket::Refused
        } else {
            Bucket::NotYours
        };
    };
    let room = match tank {
        Some((have, mb)) if have == *fluid => BARREL_TANK_MB.saturating_sub(mb),
        Some(_) => 0,
        None => BARREL_TANK_MB,
    };
    if room >= BUCKET_MB {
        Bucket::Fill { fluid }
    } else {
        Bucket::Refused
    }
}

/// The `/sushigocrafting barrel` readout line, for players and for the harness.
pub fn barrel_summary(
    pos: [i32; 3],
    input: Option<(&str, u32)>,
    tank: Option<(&str, u32)>,
    progress: u32,
    next: Option<&BarrelRecipe>,
) -> String {
    let input = match input {
        Some((item, count)) => format!("input={item} x{count}"),
        None => "input=none".to_owned(),
    };
    let fluid = match tank {
        Some((fluid, mb)) => format!("fluid={fluid} {mb}/{BARREL_TANK_MB} mB"),
        None => format!("fluid=none 0/{BARREL_TANK_MB} mB"),
    };
    let next = match next {
        Some(recipe) => format!(
            "next={} {}..{}",
            recipe.output,
            recipe.amount.min,
            recipe.amount.max - 1
        ),
        None => "next=none".to_owned(),
    };
    format!(
        "sushigocrafting:fermentation_barrel at {} {} {}: {input} {fluid} progress={progress}/{BARREL_TICKS} {next}",
        pos[0], pos[1], pos[2]
    )
}

// ---------------------------------------------------------------------------
// The rice cooker (`RiceCookerTile`)
// ---------------------------------------------------------------------------

/// The rice the cooker's four input slots take (`RiceCookerTile.RICE`).
pub const RICE_TAG: &str = "c:crops/rice";
/// `FluidTankComponent("water", 8000, 68, 27)`.
pub const RICE_TANK_MB: u32 = 8_000;
/// What one batch drains (`this.water.drainForced(1000, …)`).
pub const RICE_WATER_MB: u32 = 1_000;
/// `ProgressBarComponent(99, 48, 100)`.
pub const RICE_TICKS: u32 = 100;
/// `new InventoryComponent<RiceCookerTile>("input", 20, 38, 4)`.
pub const RICE_INPUT_SLOTS: usize = 4;
/// The cooked rice every batch gives (`SushiContent.Items.COOKED_RICE`).
pub const COOKED_RICE: &str = "sushigocrafting:cooked_rice";
/// `SushiContent.Items.COOKED_RICE.withAmount(getSlotsFilled() * 50)`.
pub const RICE_PER_SLOT: u32 = 50;
/// `amountItem("cooked_rice", "ingredient", 50, 500, 2000, false)`.
pub const COOKED_RICE_AMOUNT: Amount = Amount {
    min: 50,
    max: 500,
    max_combine: 2_000,
};
/// The burn a batch costs: the fuel's burn time is added in ticks and one
/// batch takes `200` of them (`this.burnTime += … / 200D`, `--this.burnTime`).
pub const RICE_BURN_PER_BATCH: u32 = 200;

/// Whether `item` is rice the cooker takes: `stack.is(RICE)`.
pub fn is_rice(item: &str, in_tag: impl Fn(&str, &str) -> bool) -> bool {
    in_tag(item, RICE_TAG)
}

/// How many of the four input slots hold something (`getSlotsFilled`).
pub fn filled_slots(counts: impl IntoIterator<Item = Option<u32>>) -> u32 {
    counts
        .into_iter()
        .filter(Option::is_some)
        .count()
        .try_into()
        .unwrap_or(u32::MAX)
}

/// What one finished batch leaves behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RiceBatch {
    /// The cooked-rice amount in the output slot (`AmountItem.combineStacks`).
    pub amount: u32,
    /// The tank after the batch; `None` when it empties.
    pub fluid_left: Option<(&'static str, u32)>,
    /// The burn left after the batch (`--this.burnTime`, in ticks).
    pub burn_left: u32,
}

/// Whether the output slot can take a batch's cooked rice: empty, or the same
/// item under its `maxCombineAmount`.
pub fn rice_output_takes(output: Option<(&str, u32)>) -> bool {
    match output {
        None => true,
        Some((item, amount)) => item == COOKED_RICE && amount < COOKED_RICE_AMOUNT.max_combine,
    }
}

/// `canStart`: burn left, at least one filled input, room in the output, and
/// 1,000 mB of water in the tank.
pub fn rice_can_start(
    filled: u32,
    tank: Option<(&str, u32)>,
    output: Option<(&str, u32)>,
    burn_left: u32,
) -> bool {
    burn_left > 0
        && filled > 0
        && tank.is_some_and(|(fluid, mb)| fluid == WATER && mb >= RICE_WATER_MB)
        && rice_output_takes(output)
}

/// `onFinishWork`: one batch of cooked rice, 1,000 mB drained, one burn unit
/// spent.
pub fn rice_finish(
    filled: u32,
    tank: Option<(&str, u32)>,
    output: Option<(&str, u32)>,
    burn_left: u32,
) -> RiceBatch {
    let have = match output {
        Some((item, amount)) if item == COOKED_RICE => amount,
        _ => 0,
    };
    let rolled = filled.saturating_mul(RICE_PER_SLOT);
    RiceBatch {
        amount: have
            .saturating_add(rolled)
            .min(COOKED_RICE_AMOUNT.max_combine),
        fluid_left: tank.and_then(|(_, mb)| {
            mb.checked_sub(RICE_WATER_MB)
                .filter(|left| *left > 0)
                .map(|left| (WATER, left))
        }),
        burn_left: burn_left.saturating_sub(RICE_BURN_PER_BATCH),
    }
}

/// What a right click with a container in hand does to the water tank. The
/// tank's validator is water only (`fluidStack.getFluid().isSame(Fluids.WATER)`),
/// and its action is `Action.FILL`: a water bucket fills it, nothing drains it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiceBucket {
    Fill,
    Refused,
    NotYours,
}

/// A click with `held` on the cooker's water tank.
pub fn rice_bucket_click(held: &str, tank: Option<(&str, u32)>) -> RiceBucket {
    if held != "minecraft:water_bucket" {
        return if held == "minecraft:bucket" || held == "minecraft:milk_bucket" {
            RiceBucket::Refused
        } else {
            RiceBucket::NotYours
        };
    }
    let room = match tank {
        Some((fluid, mb)) if fluid == WATER => RICE_TANK_MB.saturating_sub(mb),
        Some(_) => 0,
        None => RICE_TANK_MB,
    };
    if room >= BUCKET_MB {
        RiceBucket::Fill
    } else {
        RiceBucket::Refused
    }
}

/// The `/sushigocrafting rice_cooker` readout line, for players and the harness.
pub fn rice_summary(
    pos: [i32; 3],
    inputs: &[Option<(&str, u32)>],
    tank: Option<(&str, u32)>,
    progress: u32,
    burn_left: u32,
    startable: bool,
) -> String {
    let filled = filled_slots(inputs.iter().map(|slot| slot.map(|(_, count)| count)));
    let fluid = match tank {
        Some((fluid, mb)) => format!("fluid={fluid} {mb}/{RICE_TANK_MB} mB"),
        None => format!("fluid=none 0/{RICE_TANK_MB} mB"),
    };
    let next = if startable {
        format!("next={COOKED_RICE}")
    } else {
        "next=none".to_owned()
    };
    format!(
        "sushigocrafting:rice_cooker at {} {} {}: inputs={filled}/{RICE_INPUT_SLOTS} {fluid} progress={progress}/{RICE_TICKS} burn={burn_left} {next}",
        pos[0], pos[1], pos[2]
    )
}

// ---------------------------------------------------------------------------
// The machines' screen gauges (`FluidTankComponent`, `ProgressBarComponent`)
// ---------------------------------------------------------------------------

/// The barrel's tank gauge, `FluidTankComponent("fluid", 2000, 59, 46)`: at
/// upstream's anchor, 12 x 24 as this port draws it (Titanium's gauge sprite is
/// not carried, so the size is the port's own; 24 keeps it above the panel's
/// inventory label and slot grid).
pub const BARREL_GAUGE: [f32; 4] = [59.0, 46.0, 12.0, 24.0];
/// The barrel's progress arrow, `ProgressBarComponent(93, 48, 100)`.
pub const BARREL_ARROW: [f32; 4] = [93.0, 48.0, 22.0, 16.0];
/// The rice cooker's tank gauge, `FluidTankComponent("water", 8000, 68, 27)`,
/// sized to stay above its input row.
pub const COOKER_GAUGE: [f32; 4] = [68.0, 27.0, 12.0, 10.0];
/// The rice cooker's progress arrow, `ProgressBarComponent(99, 48, 100)`.
pub const COOKER_ARROW: [f32; 4] = [99.0, 48.0, 22.0, 16.0];
/// The rice cooker's burn flame, beside its fuel slot (the port's own art: the
/// jar carries no flame sprite and Titanium's is not carried).
pub const COOKER_FLAME: [f32; 4] = [90.0, 69.0, 12.0, 14.0];
/// The burn a full flame means: eight batches of 200 ticks, one coal's burn. A
/// longer-burning fuel (a lava bucket) clamps at full.
pub const FLAME_CAPACITY_TICKS: u32 = RICE_BURN_PER_BATCH * 8;

/// The fluid ordinals a menu data slot carries: a data slot is an int, so the
/// tank gauge tints by this small code instead of the fluid's id.
pub const FLUID_NONE: i32 = 0;
pub const FLUID_WATER: i32 = 1;
pub const FLUID_MILK: i32 = 2;
pub const FLUID_LAVA: i32 = 3;
pub const FLUID_OTHER: i32 = 4;

/// The ordinal of a tank's fluid for the gauge's data slot.
pub fn fluid_ordinal(fluid: Option<&str>) -> i32 {
    match fluid {
        None => FLUID_NONE,
        Some("minecraft:water") => FLUID_WATER,
        Some("minecraft:milk") => FLUID_MILK,
        Some("minecraft:lava") => FLUID_LAVA,
        Some(_) => FLUID_OTHER,
    }
}

/// The ARGB colour a gauge fills with for an ordinal: water's blue, milk's
/// white, lava's orange, a neutral grey for any other fluid or none.
pub fn fluid_tint(ordinal: i32) -> u32 {
    match ordinal {
        FLUID_WATER => 0xFF3F76E4,
        FLUID_MILK => 0xFFF2F2F2,
        FLUID_LAVA => 0xFFFF8C00,
        _ => 0xFF8A8A8A,
    }
}

/// How many pixels of `length` a gauge holding `amount` of `capacity` fills:
/// the floor of the proportion, clamped to the capacity. Zero for no capacity
/// or an empty gauge; the full length at or over capacity.
pub fn gauge_fill(amount: u32, capacity: u32, length: u32) -> u32 {
    if capacity == 0 {
        return 0;
    }
    let filled = u64::from(amount.min(capacity)) * u64::from(length) / u64::from(capacity);
    u32::try_from(filled).unwrap_or(length)
}

/// The inner box of a framed gauge `outer` (`[x, y, width, height]`), one pixel
/// of frame on every side.
pub fn gauge_inner(outer: [f32; 4]) -> [f32; 4] {
    [
        outer[0] + 1.0,
        outer[1] + 1.0,
        (outer[2] - 2.0).max(0.0),
        (outer[3] - 2.0).max(0.0),
    ]
}

/// The filled part of a framed vertical gauge: the inner box's bottom
/// [`gauge_fill`] rows. A zero height draws nothing.
pub fn gauge_rect(outer: [f32; 4], amount: u32, capacity: u32) -> [f32; 4] {
    let inner = gauge_inner(outer);
    let filled = gauge_fill(amount, capacity, inner[3] as u32) as f32;
    let top = inner[1] + inner[3] - filled;
    [inner[0], top, inner[2], filled]
}

/// The filled part of a framed horizontal bar (the progress arrow): the inner
/// box's left [`gauge_fill`] columns. A zero width draws nothing.
pub fn arrow_rect(outer: [f32; 4], progress: u32, total: u32) -> [f32; 4] {
    let inner = gauge_inner(outer);
    let filled = gauge_fill(progress, total, inner[2] as u32) as f32;
    [inner[0], inner[1], filled, inner[3]]
}

/// The four menu data slots a machine's gauge reads: the bar and its total,
/// the tank's millibuckets and the ordinal of its fluid.
pub fn gauge_data(progress: u32, total: u32, tank: Option<(&str, u32)>) -> [i32; 4] {
    [
        i32::try_from(progress).unwrap_or(i32::MAX),
        i32::try_from(total).unwrap_or(i32::MAX),
        i32::try_from(tank.map_or(0, |(_, mb)| mb)).unwrap_or(i32::MAX),
        fluid_ordinal(tank.map(|(fluid, _)| fluid)),
    ]
}

/// The drawn part of the cooker's burn flame: the inner box's bottom
/// [`gauge_fill`] rows of the burn over [`FLAME_CAPACITY_TICKS`]. A zero burn
/// draws nothing.
pub fn flame_rect(outer: [f32; 4], burn: u32) -> [f32; 4] {
    gauge_rect(outer, burn, FLAME_CAPACITY_TICKS)
}

/// The cooker menu's five data slots: [`gauge_data`]'s four and the remaining
/// burn the flame draws, clamped to a signed 16-bit slot's maximum (a data
/// slot is 16-bit on the wire; the flame is full long before it).
pub fn cooker_data(progress: u32, total: u32, tank: Option<(&str, u32)>, burn: u32) -> [i32; 5] {
    let [bar, ticks, mb, fluid] = gauge_data(progress, total, tank);
    let burn = i32::try_from(burn.min(u32::from(i16::MAX.unsigned_abs()))).unwrap_or(i32::MAX);
    [bar, ticks, mb, fluid, burn]
}

// ---------------------------------------------------------------------------
// The cooler box (`CoolerBoxTile`, `CombineAmountItemRecipe`)
// ---------------------------------------------------------------------------

/// The twenty input slots (`InventoryComponent("input", 44, 20, 5 * 4)`).
pub const COOLER_SLOTS: usize = 20;

/// The tick cadence: `CoolerBoxTile.serverTick` combines only when
/// `level.getGameTime() % 10 == 0`.
pub const COOLER_TICKS: u32 = 10;

/// The `maxCombineAmount` of `item`, or `None` when it is not an `AmountItem`.
pub fn max_combine(item: &str) -> Option<u32> {
    amount_item(item).map(|amount| amount.max_combine)
}

/// Every `AmountItem`'s full bounds, from `SushiContent.Items`'s
/// `amountItem(id, category, min, max, combine, hurts)` calls: the range a
/// rolled stack sits in and the cap a combined stack never passes. It includes
/// the three the cooler slice could not list (the roller's `sesame_seed` and
/// `tobiko`, the fish's `shrimp`).
pub const AMOUNT_ITEMS: [(&str, Amount); 12] = [
    (
        "sushigocrafting:avocado_slices",
        Amount {
            min: 100,
            max: 500,
            max_combine: 1_000,
        },
    ),
    (
        "sushigocrafting:tuna_fillet",
        Amount {
            min: 1_000,
            max: 3_000,
            max_combine: 6_000,
        },
    ),
    (
        "sushigocrafting:salmon_fillet",
        Amount {
            min: 500,
            max: 2_000,
            max_combine: 4_000,
        },
    ),
    (
        "sushigocrafting:cooked_rice",
        Amount {
            min: 50,
            max: 500,
            max_combine: 2_000,
        },
    ),
    (
        "sushigocrafting:cucumber_slices",
        Amount {
            min: 50,
            max: 200,
            max_combine: 400,
        },
    ),
    (
        "sushigocrafting:imitation_crab",
        Amount {
            min: 50,
            max: 200,
            max_combine: 400,
        },
    ),
    (
        "sushigocrafting:sesame_seed",
        Amount {
            min: 10,
            max: 100,
            max_combine: 200,
        },
    ),
    (
        "sushigocrafting:tobiko",
        Amount {
            min: 10,
            max: 50,
            max_combine: 100,
        },
    ),
    (
        "sushigocrafting:cheese",
        Amount {
            min: 50,
            max: 250,
            max_combine: 500,
        },
    ),
    (
        "sushigocrafting:shrimp",
        Amount {
            min: 20,
            max: 50,
            max_combine: 100,
        },
    ),
    (
        "sushigocrafting:soy_sauce",
        Amount {
            min: 10,
            max: 50,
            max_combine: 100,
        },
    ),
    (
        "sushigocrafting:wasabi_paste",
        Amount {
            min: 10,
            max: 50,
            max_combine: 100,
        },
    ),
];

/// The `AmountItem` entry of `item`, or `None` when it is a plain item.
pub fn amount_item(item: &str) -> Option<Amount> {
    AMOUNT_ITEMS
        .iter()
        .find(|(id, _)| *id == item)
        .map(|(_, amount)| *amount)
}

/// One `AmountItem.random(null, level)`: the amount a rolled stack gets,
/// `min(maxCombine, nextInt(max - min) + min)`, with no Steady Hands bonus
/// (there is no player). `None` when `item` is not an `AmountItem`.
pub fn amount_roll(item: &str, roll: u32) -> Option<u32> {
    amount_item(item).map(|amount| cut_amount(amount, roll))
}

/// `CombineAmountItemRecipe.stackMatches(first, second)`: the same item, one
/// each, and the two amounts fit under its `maxCombineAmount`.
pub fn can_combine(first: (&str, u32, u32), second: (&str, u32, u32)) -> bool {
    let (item, count, amount) = first;
    let (other, other_count, other_amount) = second;
    item == other
        && count == 1
        && other_count == 1
        && max_combine(item).is_some_and(|max| amount.saturating_add(other_amount) <= max)
}

/// `CombineAmountItemRecipe.getResult`: `min(maxCombine, first + second)`.
pub fn combine_amount(first: u32, second: u32, max: u32) -> u32 {
    first.saturating_add(second).min(max)
}

/// One cooler tick: upstream's double loop over the slots, the first pair that
/// matches as `(current, other)`, with the combined amount. The earlier slot is
/// always `current`, because the outer loop reaches it first.
pub fn cooler_pair(slots: &[Option<(&str, u32, u32)>]) -> Option<(usize, usize, u32)> {
    for (current, first) in slots.iter().enumerate() {
        let Some(first) = first else { continue };
        for (other, second) in slots.iter().enumerate() {
            if current == other {
                continue;
            }
            let Some(second) = second else { continue };
            if !can_combine(*first, *second) {
                continue;
            }
            let max = max_combine(first.0)?;
            return Some((current, other, combine_amount(first.2, second.2, max)));
        }
    }
    None
}

/// The `/sushigocrafting cooler` readout line, for players and the harness.
pub fn cooler_summary(pos: [i32; 3], slots: &[Option<(&str, u32, u32)>]) -> String {
    let filled = slots.iter().filter(|slot| slot.is_some()).count();
    let listed: Vec<String> = slots
        .iter()
        .enumerate()
        .filter_map(|(index, slot)| {
            slot.map(|(item, _count, amount)| format!("{index}:{item}={amount}"))
        })
        .collect();
    let listed = if listed.is_empty() {
        "none".to_owned()
    } else {
        listed.join(",")
    };
    format!(
        "sushigocrafting:cooler_box at {} {} {}: filled={filled} slots={listed}",
        pos[0], pos[1], pos[2]
    )
}

// ---------------------------------------------------------------------------
// The `combine_amount` crafting recipe (`CombineAmountItemRecipe`)
// ---------------------------------------------------------------------------

/// `CombineAmountItemRecipe.matches` over one crafting grid: exactly two
/// non-empty cells, both single `AmountItem`s of the same item whose amounts fit
/// under its `maxCombineAmount`, and the result is `min(max, first + second)`.
///
/// The cells are row-major with empty cells as `None`, the shape
/// [`crate::runtime::cooler_pair`] already takes; the recipe does not care where
/// in the grid the two stacks sit, only how many there are (upstream collects
/// every non-empty stack into a list and asks `list.size() == 2`).
pub fn grid_combine<'a>(cells: &[Option<(&'a str, u32, u32)>]) -> Option<(&'a str, u32)> {
    let mut stacks = cells.iter().flatten().copied();
    let first = stacks.next()?;
    let second = stacks.next()?;
    if stacks.next().is_some() || !can_combine(first, second) {
        return None;
    }
    let max = max_combine(first.0)?;
    Some((first.0, combine_amount(first.2, second.2, max)))
}

// ---------------------------------------------------------------------------
// The roller (`RollerTile`, `FoodAPI`, `FoodType`, `FoodIngredient`, `FoodHelper`)
// ---------------------------------------------------------------------------

/// One effect an ingredient carries (`IIngredientEffect`): the two
/// implementations the jar registers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IngredientEffect {
    /// `AddIngredientEffect`: a mob effect for `seconds`, at `level`.
    Add {
        effect: &'static str,
        seconds: i32,
        level: i32,
    },
    /// `ModifyIngredientEffect`: scale every effect's duration by `time` and
    /// shift its level by `level`.
    Modify { time: f32, level: i32 },
}

/// One ingredient the roller knows (`FoodIngredient`): the name the food name and
/// the spice compound use, the item that supplies it, its default amount, the
/// hunger and saturation it adds to a finished food, and the effect it carries.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoodIngredient {
    pub name: &'static str,
    pub item: &'static str,
    pub default_amount: u32,
    /// `true` for `IIngredientConsumer.WEIGHT` (an `AmountItem` is drawn from by
    /// its amount), `false` for `STACK` (whole items are used).
    pub by_weight: bool,
    pub hunger: i32,
    pub saturation: i32,
    /// `IIngredientEffect` of this ingredient, `None` for no effect.
    pub effect: Option<IngredientEffect>,
}

/// The empty ingredient (`FoodIngredient.EMPTY`): it names no item and matches
/// no stack, and it is what a slot with nothing in it reads as.
pub const EMPTY_INGREDIENT: &str = "empty";

/// `FoodIngredient`'s rows (`api/impl/FoodIngredient.java`), each with its
/// `IIngredientConsumer` (WEIGHT for an `AmountItem`, STACK for a plain item),
/// the hunger/saturation `FoodItem.Info` sums and its `IIngredientEffect`.
pub const FOOD_INGREDIENTS: [FoodIngredient; 16] = [
    FoodIngredient {
        name: EMPTY_INGREDIENT,
        item: "",
        default_amount: 0,
        by_weight: true,
        hunger: 0,
        saturation: 0,
        effect: None,
    },
    FoodIngredient {
        name: "rice",
        item: "sushigocrafting:cooked_rice",
        default_amount: 30,
        by_weight: true,
        hunger: 0,
        saturation: 2,
        effect: Some(IngredientEffect::Modify {
            time: 1.75,
            level: 0,
        }),
    },
    FoodIngredient {
        name: "nori",
        item: "sushigocrafting:nori_sheets",
        default_amount: 1,
        by_weight: false,
        hunger: 1,
        saturation: 1,
        effect: None,
    },
    FoodIngredient {
        name: "tuna",
        item: "sushigocrafting:tuna_fillet",
        default_amount: 30,
        by_weight: true,
        hunger: 3,
        saturation: 1,
        effect: Some(IngredientEffect::Add {
            effect: "sushigocrafting:acquired_taste",
            seconds: 30,
            level: 0,
        }),
    },
    FoodIngredient {
        name: "salmon",
        item: "sushigocrafting:salmon_fillet",
        default_amount: 30,
        by_weight: true,
        hunger: 3,
        saturation: 1,
        effect: Some(IngredientEffect::Add {
            effect: "sushigocrafting:small_bites",
            seconds: 30,
            level: 0,
        }),
    },
    FoodIngredient {
        name: "avocado",
        item: "sushigocrafting:avocado_slices",
        default_amount: 45,
        by_weight: true,
        hunger: 2,
        saturation: 2,
        effect: Some(IngredientEffect::Modify {
            time: 1.20,
            level: 1,
        }),
    },
    FoodIngredient {
        name: "cucumber",
        item: "sushigocrafting:cucumber_slices",
        default_amount: 15,
        by_weight: true,
        hunger: 2,
        saturation: 2,
        effect: Some(IngredientEffect::Modify {
            time: 1.25,
            level: 0,
        }),
    },
    FoodIngredient {
        name: "sesame",
        item: "sushigocrafting:sesame_seed",
        default_amount: 6,
        by_weight: true,
        hunger: 1,
        saturation: 1,
        effect: Some(IngredientEffect::Modify {
            time: 2.0,
            level: 0,
        }),
    },
    FoodIngredient {
        name: "crab",
        item: "sushigocrafting:imitation_crab",
        default_amount: 30,
        by_weight: true,
        hunger: 2,
        saturation: 1,
        effect: Some(IngredientEffect::Add {
            effect: "minecraft:speed",
            seconds: 3,
            level: 0,
        }),
    },
    FoodIngredient {
        name: "wakame",
        item: "minecraft:seagrass",
        default_amount: 1,
        by_weight: false,
        hunger: 0,
        saturation: 1,
        effect: None,
    },
    FoodIngredient {
        name: "tobiko",
        item: "sushigocrafting:tobiko",
        default_amount: 12,
        by_weight: true,
        hunger: 1,
        saturation: 2,
        effect: Some(IngredientEffect::Modify {
            time: 1.50,
            level: 0,
        }),
    },
    FoodIngredient {
        name: "cheese",
        item: "sushigocrafting:cheese",
        default_amount: 12,
        by_weight: true,
        hunger: 1,
        saturation: 2,
        effect: Some(IngredientEffect::Add {
            effect: "minecraft:saturation",
            seconds: 15,
            level: 0,
        }),
    },
    FoodIngredient {
        name: "shrimp",
        item: "sushigocrafting:shrimp",
        default_amount: 30,
        by_weight: true,
        hunger: 2,
        saturation: 1,
        effect: Some(IngredientEffect::Add {
            effect: "sushigocrafting:steady_hands",
            seconds: 60,
            level: 0,
        }),
    },
    FoodIngredient {
        name: "chicken",
        item: "minecraft:cooked_chicken",
        default_amount: 30,
        by_weight: true,
        hunger: 2,
        saturation: 1,
        effect: Some(IngredientEffect::Add {
            effect: "minecraft:slow_falling",
            seconds: 10,
            level: 0,
        }),
    },
    FoodIngredient {
        name: "soy_sauce",
        item: "sushigocrafting:soy_sauce",
        default_amount: 4,
        by_weight: true,
        hunger: 0,
        saturation: 0,
        effect: Some(IngredientEffect::Modify {
            time: 1.0,
            level: 1,
        }),
    },
    FoodIngredient {
        name: "wasabi",
        item: "sushigocrafting:wasabi_paste",
        default_amount: 4,
        by_weight: true,
        hunger: 0,
        saturation: 0,
        effect: Some(IngredientEffect::Add {
            effect: "minecraft:fire_resistance",
            seconds: 10,
            level: 0,
        }),
    },
];

/// One food type (`FoodType`): its name, the slots its item name is built from,
/// and one list of ingredient options per slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FoodType {
    pub name: &'static str,
    pub name_index: &'static [usize],
    pub ingredients: &'static [&'static [&'static str]],
}

/// The six food types in `FoodType`'s static-init order (maki, gunkan,
/// california, nigiri, onigiri, temaki), each slot's options as declared.
pub const FOOD_TYPES: [FoodType; 6] = [
    FoodType {
        name: "maki",
        name_index: &[2],
        ingredients: &[
            &["nori"],
            &["rice"],
            &["salmon", "tuna", "avocado", "cucumber", "crab"],
        ],
    },
    FoodType {
        name: "gunkan",
        name_index: &[2],
        ingredients: &[&["nori"], &["rice"], &["salmon", "tuna", "wakame"]],
    },
    FoodType {
        name: "california",
        name_index: &[5, 2, 4],
        ingredients: &[
            &["nori"],
            &["rice"],
            &["tuna", "salmon", "crab"],
            &["avocado"],
            &["cucumber", EMPTY_INGREDIENT, "cheese"],
            &["tobiko", EMPTY_INGREDIENT],
        ],
    },
    FoodType {
        name: "nigiri",
        name_index: &[2],
        ingredients: &[&["nori"], &["rice"], &["salmon", "tuna", "shrimp"]],
    },
    FoodType {
        name: "onigiri",
        name_index: &[],
        ingredients: &[&["nori"], &["rice"]],
    },
    FoodType {
        name: "temaki",
        name_index: &[2],
        ingredients: &[
            &["nori"],
            &["rice"],
            &["salmon", "tuna", "shrimp", "chicken"],
            &["avocado"],
        ],
    },
];

/// The ingredient named `name`, or `None` for a name no row declares.
pub fn ingredient(name: &str) -> Option<&'static FoodIngredient> {
    FOOD_INGREDIENTS.iter().find(|row| row.name == name)
}

/// `FoodAPI.getIngredientFromItem`: the first non-empty row whose item is
/// `item`; the empty ingredient for an unknown item (`None` here, the caller
/// treats it as [`EMPTY_INGREDIENT`]).
pub fn ingredient_of(item: &str) -> Option<&'static FoodIngredient> {
    FOOD_INGREDIENTS
        .iter()
        .find(|row| !row.item.is_empty() && row.item == item)
}

/// The food type named `name` (case-insensitive, as `FoodAPI.getTypeFromName`).
pub fn food_type(name: &str) -> Option<&'static FoodType> {
    FOOD_TYPES
        .iter()
        .find(|row| row.name.eq_ignore_ascii_case(name))
}

/// The index of the food type named `name` in [`FOOD_TYPES`]; the menu's data
/// slot 0 carries it.
pub fn food_type_index(name: &str) -> Option<usize> {
    FOOD_TYPES
        .iter()
        .position(|row| row.name.eq_ignore_ascii_case(name))
}

/// The widest food type's slot count: the roller's container size
/// (`max` over every type in `RollerTile`'s constructor), six.
pub fn max_ingredients() -> usize {
    FOOD_TYPES
        .iter()
        .map(|row| row.ingredients.len())
        .max()
        .unwrap_or(0)
}

/// A slot's top-left on the roller's screen, in GUI pixels. The widest type's
/// (california's) layout is used for every type: slots 0-4 on one row at
/// y=49, slot 5 at (12, 77). Upstream moves the slots with the selected type
/// on the client; [`Screen`](crate::runtime) is asked without the block entity,
/// so the selected type is not readable there (recorded deviation).
pub fn slot_position(slot: usize) -> Option<[f32; 2]> {
    match slot {
        0..=4 => Some([138.0 - 30.0 * slot as f32, 49.0]),
        5 => Some([12.0, 77.0]),
        _ => None,
    }
}

/// `FoodHelper.getName`: the non-empty ingredients at the type's name indices,
/// then the type's name, joined with `_`.
pub fn food_name(food_type: &FoodType, chosen: &[&str]) -> String {
    let mut names: Vec<&str> = food_type
        .name_index
        .iter()
        .filter_map(|index| chosen.get(*index).copied())
        .filter(|name| *name != EMPTY_INGREDIENT)
        .collect();
    names.push(food_type.name);
    names.join("_")
}

/// The registered id of a generated food: `sushigocrafting:<food_name>`.
pub fn food_id(food_type: &FoodType, chosen: &[&str]) -> String {
    format!("sushigocrafting:{}", food_name(food_type, chosen))
}

/// `FoodHelper.generateFood`: every combination of one option per slot of every
/// type, as ids. The content declares exactly these items.
pub fn generated_foods() -> Vec<String> {
    fn walk(
        food_type: &FoodType,
        slot: usize,
        chosen: &mut Vec<&'static str>,
        out: &mut Vec<String>,
    ) {
        if slot == food_type.ingredients.len() {
            out.push(food_id(food_type, chosen));
            return;
        }
        for option in food_type.ingredients[slot] {
            chosen.push(option);
            walk(food_type, slot + 1, chosen, out);
            chosen.pop();
        }
    }
    let mut out = Vec::new();
    for food_type in &FOOD_TYPES {
        walk(food_type, 0, &mut Vec::new(), &mut out);
    }
    out
}

// ---------------------------------------------------------------------------
// The sushi foods' eating (`FoodItem.Info`)
// ---------------------------------------------------------------------------

/// One effect a finished food applies: the mob effect id, its duration in
/// ticks and its amplifier (`MobEffectInstance`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoodEffect {
    pub effect: &'static str,
    pub duration: i32,
    pub amplifier: i32,
}

/// `FoodItem.Info`: the hunger and saturation a finished food gives and the
/// effects it applies.
#[derive(Clone, Debug, PartialEq)]
pub struct FoodInfo {
    pub hunger: f32,
    pub saturation: f32,
    pub effects: Vec<FoodEffect>,
}

/// The summed weights `Info` reads: the negative and the positive ones.
pub fn weight_sums(weights: &[i32]) -> (i32, i32) {
    weights.iter().fold((0, 0), |(negative, positive), weight| {
        if *weight < 0 {
            (negative + weight, positive)
        } else if *weight > 0 {
            (negative, positive + weight)
        } else {
            (negative, positive)
        }
    })
}

/// `FoodItem.getFoodModifierValue(negative, positive)`: the hunger and
/// saturation multiplier.
pub fn food_modifier(negative: i32, positive: i32) -> f32 {
    if negative == 0 && positive == 0 {
        1.25
    } else if negative.abs() == positive {
        0.9
    } else {
        0.8
    }
}

/// `FoodItem.getModifierFrom(negative, positive)`: the weights' effect on the
/// finished food's effect instances.
pub fn weight_modifier(negative: i32, positive: i32) -> IngredientEffect {
    if negative == 0 && positive == 0 {
        IngredientEffect::Modify {
            time: 2.0,
            level: 1,
        }
    } else if negative.abs() == positive {
        IngredientEffect::Modify {
            time: 1.2,
            level: 0,
        }
    } else {
        // |negative| < positive and |negative| > positive are the same 0.8 in
        // the jar; the two branches are kept as one here.
        IngredientEffect::Modify {
            time: 0.8,
            level: 0,
        }
    }
}

/// `FoodItem.Info` for one generated food: the ingredient rows of `chosen`,
/// the rolled `weights` and the consumed spice names.
pub fn food_info(chosen: &[&str], weights: &[i32], spices: &[&str]) -> FoodInfo {
    let (negative, positive) = weight_sums(weights);
    let modifier = food_modifier(negative, positive);
    let row = |name: &&str| ingredient(name);
    let hunger: i32 = chosen.iter().filter_map(row).map(|row| row.hunger).sum();
    let saturation: i32 = chosen
        .iter()
        .filter_map(row)
        .map(|row| row.saturation)
        .sum();
    // The jar streams every ingredient (the spices appended after the food's
    // own), stable-sorts by priority and applies: every `Add` first, then every
    // `Modify`, then the weights' own modifier.
    let mut effects: Vec<FoodEffect> = Vec::new();
    for name in chosen.iter().chain(spices.iter()) {
        if let Some(IngredientEffect::Add {
            effect,
            seconds,
            level,
        }) = ingredient(name).and_then(|row| row.effect)
        {
            effects.push(FoodEffect {
                effect,
                duration: seconds * 20,
                amplifier: level,
            });
        }
    }
    let modifies = chosen
        .iter()
        .chain(spices.iter())
        .filter_map(|name| ingredient(name).and_then(|row| row.effect))
        .chain(std::iter::once(weight_modifier(negative, positive)));
    for modify in modifies {
        if let IngredientEffect::Modify { time, level } = modify {
            for effect in &mut effects {
                // Java's `(int) (duration * timeModifier)` truncates each step.
                effect.duration = (effect.duration as f32 * time) as i32;
                effect.amplifier += level;
            }
        }
    }
    FoodInfo {
        hunger: hunger as f32 * modifier,
        saturation: saturation as f32 * modifier / (chosen.len() as f32 + 2.0),
        effects,
    }
}

/// Acquired Taste's extra nutrition and saturation for one finished food
/// (`AcquiredTasteEffect`): Java's `(amplifier + 1) / 10` integer division
/// scales both; below level X the bonus is zero.
pub fn acquired_taste(hunger: i32, saturation: f32, amplifier: i32) -> (i32, f32) {
    let scale = (amplifier.max(0) + 1) / 10;
    (hunger * scale, saturation * scale as f32)
}

/// Whether Small Bites gives one of the finished item back
/// (`SmallBitesEffect`): `nextInt(9) <= amplifier + 1`, with `roll` in 0..9.
pub fn small_bites_gives(amplifier: i32, roll: u32) -> bool {
    roll <= u32::try_from(amplifier.max(0) + 1).unwrap_or(u32::MAX)
}

/// The food type and chosen ingredient names a generated food id names
/// (`FoodHelper.getName`'s inverse), `None` for an id no combination makes.
pub fn food_from_id(id: &str) -> Option<(&'static FoodType, Vec<&'static str>)> {
    fn walk(
        food_type: &'static FoodType,
        slot: usize,
        chosen: &mut Vec<&'static str>,
        id: &str,
    ) -> Option<Vec<&'static str>> {
        if slot == food_type.ingredients.len() {
            return (food_id(food_type, chosen) == id).then(|| chosen.clone());
        }
        food_type.ingredients[slot].iter().find_map(|option| {
            chosen.push(option);
            let found = walk(food_type, slot + 1, chosen, id);
            chosen.pop();
            found
        })
    }
    FOOD_TYPES.iter().find_map(|food_type| {
        walk(food_type, 0, &mut Vec::new(), id).map(|chosen| (food_type, chosen))
    })
}

// ---------------------------------------------------------------------------
// The food tooltip (`FoodItem.appendHoverText`)
// ---------------------------------------------------------------------------

/// The font this package ships for the weight markers (`assets/sushigocrafting/font/markers.json`):
/// the jar's `▴`/`▾`/`･` are not in the engine's default font as drawable
/// narrow glyphs, so the marker segment names this one.
pub const MARKER_FONT: &str = "sushigocrafting:markers";

/// One piece of a tooltip line: its text (a literal, or a translation key
/// when `translate` is set), the chat colour name the jar gives it, whether
/// it is italic and the font it is drawn in (`None` is the default font).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TooltipSegment {
    pub text: String,
    pub translate: bool,
    pub color: &'static str,
    pub italic: bool,
    pub font: Option<&'static str>,
}

impl TooltipSegment {
    /// A literal segment in `color`.
    pub fn literal(text: impl Into<String>, color: &'static str) -> Self {
        Self {
            text: text.into(),
            translate: false,
            color,
            italic: false,
            font: None,
        }
    }

    /// A weight marker in `color`, drawn in [`MARKER_FONT`].
    pub fn marker(text: impl Into<String>, color: &'static str) -> Self {
        Self {
            text: text.into(),
            translate: false,
            color,
            italic: false,
            font: Some(MARKER_FONT),
        }
    }

    /// A translation key in `color`, resolved when the game draws it.
    pub fn translated(key: &str, color: &'static str) -> Self {
        Self {
            text: key.to_owned(),
            translate: true,
            color,
            italic: false,
            font: None,
        }
    }

    /// The same segment, italic.
    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }
}

/// One line of a generated food's tooltip: its segments, drawn in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TooltipLine {
    pub segments: Vec<TooltipSegment>,
}

impl TooltipLine {
    /// A line made of `segments`.
    pub fn new(segments: Vec<TooltipSegment>) -> Self {
        Self { segments }
    }
}

/// `FoodItem.getWeightText`'s glyph for one rolled weight: the down arrow of a
/// negative weight, the perfect dot at zero and the up arrow of a positive one.
pub fn weight_marker(weight: i32) -> &'static str {
    if weight < 0 {
        "▾"
    } else if weight > 0 {
        "▴"
    } else {
        "･"
    }
}

/// The chat colour of [`weight_marker`]: red at one, dark red past it, gold at
/// zero.
pub fn weight_marker_color(weight: i32) -> &'static str {
    match weight {
        0 => "gold",
        1 | -1 => "red",
        _ => "dark_red",
    }
}

/// `FoodItem.getTagsFrom`: the balance words of the summed weights, each as
/// its translation key and chat colour.
pub fn food_tags(negative: i32, positive: i32) -> Vec<(&'static str, &'static str)> {
    let mut tags = Vec::new();
    if negative == 0 && positive == 0 {
        tags.push(("text.sushigocrafting.perfect", "gold"));
    } else if negative.abs() == positive {
        tags.push(("text.sushigocrafting.weirdly_balanced", "dark_green"));
    }
    if negative.abs() < positive {
        tags.push(("text.sushigocrafting.almost_hollow", "red"));
    }
    if negative.abs() > positive {
        tags.push(("text.sushigocrafting.overflowing", "red"));
    }
    tags
}

/// `FoodItem.appendHoverText`'s added lines for a generated food: the
/// ingredients with their weight markers, the spices, the balance tags, a
/// blank line and then - with `shift` held - the effect list (and, with
/// `alt`, hunger and saturation), or the hint that names the key.
///
/// `name_of` resolves an ingredient's item id to its display name (the glue's
/// client name read; tests pass a stub).
pub fn food_tooltip(
    chosen: &[&str],
    weights: &[i32],
    spices: &[&str],
    shift: bool,
    alt: bool,
    name_of: &dyn Fn(&str) -> String,
) -> Vec<TooltipLine> {
    let mut lines = vec![TooltipLine::new(vec![
        TooltipSegment::translated("itemGroup.ingredients", "gray"),
        TooltipSegment::literal(": ", "gray"),
    ])];
    for (slot, name) in chosen.iter().enumerate() {
        let Some(row) = ingredient(name) else {
            continue;
        };
        if row.item.is_empty() {
            continue;
        }
        let mut segments = vec![
            TooltipSegment::literal(" - ", "gray"),
            TooltipSegment::literal(name_of(row.item), "gray"),
        ];
        if let Some(weight) = weights.get(slot) {
            segments.push(TooltipSegment::literal(" ", "gray"));
            let glyph = weight_marker(*weight);
            let marker = TooltipSegment::marker(glyph, weight_marker_color(*weight));
            segments.push(marker);
        }
        lines.push(TooltipLine::new(segments));
    }
    for name in spices {
        let Some(row) = ingredient(name) else {
            continue;
        };
        if row.item.is_empty() {
            continue;
        }
        lines.push(TooltipLine::new(vec![
            TooltipSegment::literal(" - ", "gray"),
            TooltipSegment::literal(name_of(row.item), "gray"),
        ]));
    }
    let (negative, positive) = weight_sums(weights);
    for (key, color) in food_tags(negative, positive) {
        lines.push(TooltipLine::new(vec![TooltipSegment::translated(
            key, color,
        )]));
    }
    lines.push(TooltipLine::new(Vec::new()));
    let info = food_info(chosen, weights, spices);
    if shift {
        if !info.effects.is_empty() {
            let header = TooltipSegment::translated("text.sushigocrafting.effects", "dark_aqua");
            lines.push(TooltipLine::new(vec![header]));
            if alt {
                lines.push(TooltipLine::new(vec![
                    TooltipSegment::literal(" - ", "yellow"),
                    TooltipSegment::translated("text.sushigocrafting.hunger", "gold"),
                    TooltipSegment::literal(": ", "gold"),
                    TooltipSegment::literal(format!("{}", info.hunger as i32), "white"),
                ]));
                lines.push(TooltipLine::new(vec![
                    TooltipSegment::literal(" - ", "yellow"),
                    TooltipSegment::translated("text.sushigocrafting.saturation", "gold"),
                    TooltipSegment::literal(": ", "gold"),
                    TooltipSegment::literal(format!("{}", info.saturation), "white"),
                ]));
            }
            for effect in &info.effects {
                lines.push(effect_line(effect));
            }
        }
    } else {
        lines.push(TooltipLine::new(vec![
            TooltipSegment::translated("text.sushigocrafting.hold", "yellow"),
            TooltipSegment::literal(" ", "gold"),
            TooltipSegment::literal("<", "gold").italic(),
            TooltipSegment::translated("key.keyboard.left.shift", "gold").italic(),
            TooltipSegment::literal(">", "gold").italic(),
            TooltipSegment::translated("text.sushigocrafting.sushi_effect", "yellow"),
        ]));
    }
    lines
}

/// One effect of the tooltip: ` - <effect name> (<seconds>s, Level <n>)`, the
/// jar's colours segment by segment.
fn effect_line(effect: &FoodEffect) -> TooltipLine {
    let key = format!("effect.{}", effect.effect.replace(':', "."));
    TooltipLine::new(vec![
        TooltipSegment::literal(" - ", "yellow"),
        TooltipSegment::translated(&key, "gold"),
        TooltipSegment::literal(" (", "dark_aqua"),
        TooltipSegment::literal(format!("{}", effect.duration / 20), "white"),
        TooltipSegment::literal("s", "yellow"),
        TooltipSegment::literal(", ", "dark_aqua"),
        TooltipSegment::literal("Level ", "yellow"),
        TooltipSegment::literal(format!("{}", effect.amplifier + 1), "white"),
        TooltipSegment::literal(")", "dark_aqua"),
    ])
}

/// `String.hashCode`: the seed offset of the roller's weight roll.
pub fn java_hash(text: &str) -> i32 {
    text.chars()
        .fold(0i32, |hash, c| hash.wrapping_mul(31).wrapping_add(c as i32))
}

/// `java.util.Random`: the 48-bit LCG the jar's weight roll uses.
#[derive(Clone, Debug)]
pub struct JavaRandom {
    seed: u64,
}

impl JavaRandom {
    /// A generator with Java's seed scrambling.
    pub fn new(seed: i64) -> Self {
        Self {
            seed: (seed as u64 ^ 0x0005_DEEC_E66D) & ((1 << 48) - 1),
        }
    }

    fn next(&mut self, bits: u32) -> u32 {
        self.seed = (self.seed.wrapping_mul(0x0005_DEEC_E66D).wrapping_add(0xB)) & ((1 << 48) - 1);
        (self.seed >> (48 - bits)) as u32
    }

    /// `nextInt(bound)` for a positive bound, rejection loop included.
    pub fn next_int(&mut self, bound: u32) -> u32 {
        if bound.is_power_of_two() {
            return ((u64::from(bound) * u64::from(self.next(31))) >> 31) as u32;
        }
        loop {
            let bits = self.next(31);
            let value = bits % bound;
            if bits - value + (bound - 1) < (1 << 31) {
                return value;
            }
        }
    }
}

/// `IIngredientConsumer.canConsume` for a stack of `count` items carrying
/// `amount`, at weight `weight` (0..4): a stack consumer needs `weight + 1`
/// items; a weight consumer needs the stack's amount to cover
/// `defaultAmount * (weight + 1) / 5` (integer arithmetic, as the jar).
pub fn can_consume(ingredient: &FoodIngredient, count: u32, amount: u32, weight: u32) -> bool {
    if count == 0 {
        return false;
    }
    if ingredient.by_weight {
        let need = ingredient.default_amount * (weight + 1) / 5;
        amount >= need
    } else {
        count > weight
    }
}

/// `IIngredientConsumer.consume`: the `(count, amount)` a slot holds after one
/// ingredient is taken at `weight`. A stack consumer loses `weight + 1` items;
/// a weight consumer loses `defaultAmount * (weight + 1) / 5` from its amount,
/// and one item when the amount reaches zero or below (an `AmountItem` does).
/// The subtraction is done in `f64` and truncated afterwards, exactly as
/// `AmountItem.consume`'s `(int) (amount - default * (weight + 1) / 5D)`.
pub fn consume(ingredient: &FoodIngredient, count: u32, amount: u32, weight: u32) -> (u32, u32) {
    if count == 0 {
        return (count, amount);
    }
    if ingredient.by_weight {
        let spent = f64::from(ingredient.default_amount * (weight + 1)) / 5.0;
        let left = f64::from(amount) - spent;
        if left <= 0.0 {
            (count.saturating_sub(1), 0)
        } else {
            (count, left as u32)
        }
    } else {
        (count.saturating_sub(weight + 1), amount)
    }
}

/// `RollerTile.onClick`'s "allFull": every slot below the type's ingredient
/// count is either empty or holds a stack the ingredient can consume at that
/// slot's weight.
pub fn all_full(food_type: &FoodType, slots: &[Option<(&str, u32, u32)>], weights: &[u32]) -> bool {
    for (index, options) in food_type.ingredients.iter().enumerate() {
        let Some((item, count, amount)) = slots.get(index).copied().flatten() else {
            continue;
        };
        let Some(chosen) = options
            .iter()
            .find(|name| ingredient(name).is_some_and(|row| row.item == item))
        else {
            return false;
        };
        let Some(row) = ingredient(chosen) else {
            return false;
        };
        if !can_consume(row, count, amount, weights.get(index).copied().unwrap_or(0)) {
            return false;
        }
    }
    true
}

/// A finished food: its id, the rolled weight values and the consumed slots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Roll {
    /// The food item id.
    pub food: String,
    /// `FoodItem.WEIGHTS_TAG`: `nextInt(5) - weight` per slot.
    pub weights: Vec<i32>,
    /// The slots after the craft: `(item, count, amount)`, `None` for empty.
    pub slots: Vec<Option<(String, u32, u32)>>,
    /// The spices consumed, by ingredient name.
    pub spices: Vec<Option<&'static str>>,
}

/// One finished craft (`RollerTile.onClick` at `craftProgress` 4): the food the
/// chosen ingredients make, its rolled weights, the slots and spices consumed,
/// all from `seed` (`level.getSeed() + selected.hashCode()`) and the per-slot
/// weights. `None` when no generated food matches the chosen ingredients.
pub fn roller_craft(
    selected: &str,
    slots: &[Option<(&str, u32, u32)>],
    weights: &[u32],
    spices: &[Option<(&str, u32, u32)>],
    seed: i64,
) -> Option<Roll> {
    let food_type = food_type(selected)?;
    let mut random = JavaRandom::new(seed.wrapping_add(i64::from(java_hash(selected))));
    let chosen: Vec<&str> = food_type
        .ingredients
        .iter()
        .enumerate()
        .map(|(index, _)| {
            slots
                .get(index)
                .copied()
                .flatten()
                .and_then(|(item, _, _)| ingredient_of(item))
                .map_or(EMPTY_INGREDIENT, |row| row.name)
        })
        .collect();
    let food = food_id(food_type, &chosen);
    if !generated_foods().contains(&food) {
        return None;
    }
    let mut after: Vec<Option<(String, u32, u32)>> = slots
        .iter()
        .map(|slot| slot.map(|(item, count, amount)| (item.to_owned(), count, amount)))
        .collect();
    let mut rolled = Vec::new();
    for (index, name) in chosen.iter().enumerate() {
        let row = ingredient(name)?;
        let weight = weights.get(index).copied().unwrap_or(0);
        let (count, amount) = slots
            .get(index)
            .copied()
            .flatten()
            .map_or((0, 0), |(_, count, amount)| (count, amount));
        let (count, amount) = consume(row, count, amount, weight);
        after[index] = if count == 0 {
            None
        } else {
            after[index]
                .clone()
                .map(|(item, _, _)| (item, count, amount))
        };
        rolled.push(random.next_int(5) as i32 - i32::try_from(weight).unwrap_or(0));
    }
    let mut spice_out = vec![None; spices.len()];
    for (index, spice) in spices.iter().enumerate() {
        let Some((item, count, amount)) = spice else {
            continue;
        };
        let Some(row) = ingredient_of(item) else {
            continue;
        };
        if !can_consume(row, *count, *amount, 0) {
            continue;
        }
        spice_out[index] = Some(row.name);
    }
    Some(Roll {
        food,
        weights: rolled,
        slots: after,
        spices: spice_out,
    })
}

/// The `/sushigocrafting roller` readout line, for players and the harness.
pub fn roller_summary(
    pos: [i32; 3],
    selected: &str,
    slots: &[Option<(&str, u32, u32)>],
    weights: &[u32],
    progress: u32,
    spices: &[Option<(&str, u32)>],
    next: Option<&str>,
) -> String {
    let listed: Vec<String> = slots
        .iter()
        .enumerate()
        .filter_map(|(index, slot)| {
            slot.map(|(item, count, amount)| format!("{index}:{item} x{count}={amount}"))
        })
        .collect();
    let listed = if listed.is_empty() {
        "none".to_owned()
    } else {
        listed.join(",")
    };
    let weights: Vec<String> = weights.iter().map(u32::to_string).collect();
    let spices: Vec<String> = spices
        .iter()
        .enumerate()
        .map(|(index, spice)| match spice {
            Some((item, amount)) => format!("{index}:{item}={amount}"),
            None => format!("{index}:none"),
        })
        .collect();
    format!(
        "sushigocrafting:roller at {} {} {}: type={selected} progress={progress} weights={} slots={listed} spices={} next={}",
        pos[0],
        pos[1],
        pos[2],
        weights.join(","),
        spices.join(","),
        next.unwrap_or("none"),
    )
}

// ---------------------------------------------------------------------------
// The weight discovery (`SushiWeightDiscoveryCapability`, `RollerTile.onClick`)
// ---------------------------------------------------------------------------

/// The discovery key upstream builds: `selected + "-" + slot`, one entry per
/// (food type, ingredient slot) (`RollerTile.onClick`, `RollerWeightSelectorButtonComponent`).
pub fn discovery_key(food_type: &str, slot: usize) -> String {
    format!("{food_type}-{slot}")
}

/// The discoveries one finished craft records (`RollerTile.onClick`): for every
/// ingredient slot whose rolled value is 0, which held a real ingredient and
/// whose key was not discovered yet, the key and the weight it was rolled at.
/// `rolled` is a finished craft's per-slot values ([`Roll`]'s weights, in
/// slot order), `slots` the ingredients at craft time, `weights` the per-slot
/// weights and `known` the player's saved map.
pub fn new_discoveries(
    selected: &str,
    slots: &[Option<(&str, u32, u32)>],
    weights: &[u32],
    rolled: &[i32],
    known: &std::collections::BTreeMap<String, u32>,
) -> Vec<(String, u32)> {
    let mut found = Vec::new();
    for (index, value) in rolled.iter().enumerate() {
        if *value != 0 {
            continue;
        }
        let Some((item, _, _)) = slots.get(index).copied().flatten() else {
            continue;
        };
        if ingredient_of(item).is_none() {
            continue;
        }
        let key = discovery_key(selected, index);
        if known.contains_key(&key) {
            continue;
        }
        found.push((key, weights.get(index).copied().unwrap_or(0)));
    }
    found
}

/// The weight the roller selector shows as discovered for one ingredient slot
/// of the selected food type, if the player has discovered it:
/// `RollerWeightSelectorButtonComponent.drawForeground` reads
/// `hasDiscovery(type + "-" + slot)` from the synced map and draws its perfect
/// pointer at that weight's row.
pub fn discovered_weight(
    known: &std::collections::BTreeMap<String, u32>,
    food_type: &str,
    slot: usize,
) -> Option<u32> {
    known.get(&discovery_key(food_type, slot)).copied()
}

// ---------------------------------------------------------------------------
// The roller's block renderer (`RollerRenderer`, `FoodRenderers`)
// ---------------------------------------------------------------------------

/// Where the roller's renderer starts its pose (`RollerRenderer.render`): the
/// facing's translation and Y turn. South and east move to the far corner so
/// the turn lands on the same side; north and west stay at the origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RollerPose {
    /// The translation, in blocks from the block's corner: the facing's corner
    /// plus the renderer's 0.03 height.
    pub at: [f32; 3],
    /// The Y rotation in degrees (`Axis.YP` is positive; east is `Axis.YN` 90).
    pub yaw: f32,
}

/// `RollerRenderer.render`'s facing switch with its `height = 0.03`: south
/// `(1, h, 1)` turned 180, north `(0, h, 0)`, east `(1, h, 0)` turned
/// `Axis.YN` 90 (-90 about +Y), west `(0, h, 1)` turned +90.
pub fn roller_pose(subfacing: &str) -> RollerPose {
    let height = ROLLER_RENDER_HEIGHT;
    match subfacing {
        "south" => RollerPose {
            at: [1.0, height, 1.0],
            yaw: 180.0,
        },
        "east" => RollerPose {
            at: [1.0, height, 0.0],
            yaw: -90.0,
        },
        "west" => RollerPose {
            at: [0.0, height, 1.0],
            yaw: 90.0,
        },
        // North, and any new value: the blockstate always names one.
        _ => RollerPose {
            at: [0.0, height, 0.0],
            yaw: 0.0,
        },
    }
}

/// The renderer's height above the block (`RollerRenderer.render`'s `height`).
const ROLLER_RENDER_HEIGHT: f32 = 0.03;

/// The texture the drawn shapes sample (`IFoodIngredientRenderer.ROLLER_RENDERER`
/// is built from `textures/block/roller_texture.png`).
pub const ROLLER_RENDER_TEXTURE: &str = "block/roller_texture";

/// One ingredient's renderer (`IFoodIngredientRenderer` in `FoodRenderers`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RollerShape {
    /// `FlatSheetFoodIngredientRenderer`: a thin slab, taller by its weight.
    Flat { height: f32, color: u32 },
    /// `CubeFoodIngredientRenderer`: a box, thicker and longer by its weight.
    Cube { thickness: f32, color: u32 },
    /// `StackFoodIngredientRenderer`: the ingredient's item, turned and
    /// half-scaled on the block.
    Stack {
        at: [f32; 3],
        rotation_y: f32,
        rotation_z: f32,
    },
}

/// `FoodRenderers`' rows (`client/FoodRenderers.java`): each ingredient and the
/// renderer its row passes to `FoodIngredient`. A name no row declares draws
/// nothing, and so does a null renderer (the empty row and sesame).
#[rustfmt::skip]
const ROLLER_SHAPES: &[(&str, RollerShape)] = &[
    ("rice", RollerShape::Flat { height: 0.01, color: 0xE6EDE8 }),
    ("nori", RollerShape::Flat { height: 0.005, color: 0x131C0D }),
    ("tuna", RollerShape::Cube { thickness: 0.01, color: 0xA8272F }),
    ("salmon", RollerShape::Cube { thickness: 0.01, color: 0xFF753B }),
    ("avocado", RollerShape::Cube { thickness: 0.01, color: 0xA0B34F }),
    ("cucumber", RollerShape::Cube { thickness: 0.01, color: 0xE3F1C7 }),
    ("crab", RollerShape::Cube { thickness: 0.01, color: 0xD6222B }),
    ("wakame", RollerShape::Cube { thickness: 0.01, color: 0x527F1D }),
    ("tobiko", RollerShape::Cube { thickness: 0.01, color: 0xB3121A }),
    ("cheese", RollerShape::Cube { thickness: 0.01, color: 0xEDD07D }),
    ("shrimp", RollerShape::Cube { thickness: 0.01, color: 0xC85B59 }),
    ("chicken", RollerShape::Cube { thickness: 0.01, color: 0xFF9501 }),
    ("soy_sauce", RollerShape::Stack { at: [0.92, 0.0, 0.15], rotation_y: -20.0, rotation_z: 0.0 }),
    ("wasabi", RollerShape::Stack { at: [0.035, -0.02, 0.2], rotation_y: 20.0, rotation_z: -90.0 }),
];

/// `FoodRenderers` keyed by ingredient name; `None` for an ingredient whose
/// renderer is null (the empty row and sesame).
pub fn roller_shape(ingredient: &str) -> Option<RollerShape> {
    ROLLER_SHAPES
        .iter()
        .find(|(name, _)| *name == ingredient)
        .map(|(_, shape)| *shape)
}

/// One thing the roller draws, at the cursor its slot order accumulated.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RollerOp {
    /// A tinted box, in texels (16 per block) from the block's corner.
    Box {
        from: [f32; 3],
        to: [f32; 3],
        tint: u32,
    },
    /// The ingredient's item under a turned, half-scaled pose.
    Item {
        item: &'static str,
        at: [f32; 3],
        rotation_y: f32,
        rotation_z: f32,
    },
}

/// One block in the draw's units: `cube` takes texels of 16 per block.
const TEXELS: f32 = 16.0;
/// The drawn shapes' x span: `paddingX = 0.15` in from each side.
const SHAPE_X: [f32; 2] = [2.4, 13.6];
/// A flat sheet's z span: `paddingY = 0.08` in from each side.
const SHEET_Z: [f32; 2] = [1.28, 14.72];
/// A cube's near z: the block's middle.
const CUBE_Z: f32 = 8.0;

/// The roller's draw plan (`RollerRenderer.render`): the spice slots first,
/// then the ingredient slots, each non-empty slot whose ingredient has a
/// renderer, in slot order. Each shape advances the cursor by its returned
/// offset (`Pair.first` -> z, `Pair.second` -> y) for the next slot.
pub fn roller_draw_plan(
    spices: &[Option<&str>],
    slots: &[Option<&str>],
    weights: &[u32],
) -> Vec<RollerOp> {
    let mut entries: Vec<(Option<&str>, u32)> = spices.iter().map(|slot| (*slot, 0)).collect();
    for (index, slot) in slots.iter().enumerate() {
        entries.push((*slot, weights.get(index).copied().unwrap_or(0)));
    }
    let [x0, x1] = SHAPE_X;
    let mut ops = Vec::new();
    let mut cursor = [0.0f32; 3];
    for (name, weight) in entries {
        let Some(name) = name else { continue };
        let Some(shape) = roller_shape(name) else {
            continue;
        };
        // The cursor is the pose translation in blocks; a box is in texels.
        let at = [cursor[0] * TEXELS, cursor[1] * TEXELS, cursor[2] * TEXELS];
        match shape {
            // `customHeight = height + (weight / 2f) * height`.
            RollerShape::Flat { height, color } => {
                let tall = height * (1.0 + weight as f32 / 2.0);
                let [z0, z1] = SHEET_Z;
                ops.push(RollerOp::Box {
                    from: [at[0] + x0, at[1], at[2] + z0],
                    to: [at[0] + x1, at[1] + tall * TEXELS, at[2] + z1],
                    tint: color,
                });
                cursor[1] += tall;
            }
            // `customHeight = thickness + (weight / 2f) * thickness`.
            RollerShape::Cube { thickness, color } => {
                let tall = thickness * (1.0 + weight as f32 / 2.0);
                let z1 = at[2] + CUBE_Z + 2.0 * tall * TEXELS;
                ops.push(RollerOp::Box {
                    from: [at[0] + x0, at[1], at[2] + CUBE_Z],
                    to: [at[0] + x1, at[1] + tall * TEXELS, z1],
                    tint: color,
                });
                cursor[2] += 2.0 * tall;
            }
            RollerShape::Stack {
                at: local,
                rotation_y,
                rotation_z,
            } => {
                let Some(row) = ingredient(name) else {
                    continue;
                };
                ops.push(RollerOp::Item {
                    item: row.item,
                    at: [
                        cursor[0] + local[0],
                        cursor[1] + local[1],
                        cursor[2] + local[2],
                    ],
                    rotation_y,
                    rotation_z,
                });
            }
        }
    }
    ops
}

/// The avocado sapling (`SushiContent.Blocks.AVOCADO_SAPLING`).
pub const AVOCADO_SAPLING: &str = "sushigocrafting:avocado_sapling";
/// The avocado tree's configured feature: the sapling's
/// `TreeGrower("avocado", …, ResourceKey.create(CONFIGURED_FEATURE, sushigocrafting:avocado_tree), …)`.
pub const AVOCADO_TREE: &str = "sushigocrafting:avocado_tree";
/// The leaves' ripe stage (`AvocadoLeavesBlock.STAGE`, 0..2; stage 2 draws the
/// ripe texture).
pub const AVOCADO_RIPE: u8 = 2;
/// The stage a harvested leaf goes back to (`AvocadoLeavesBlock.useItemOn`:
/// `setValue(STAGE, 1)`).
pub const AVOCADO_HARVESTED: u8 = 1;

/// `AvocadoLeavesBlock.useItemOn`: a ripe leaf gives one avocado and goes back
/// to stage 1; returns the stage to write, `None` for a leaf that gives nothing.
pub fn avocado_harvest(stage: u8) -> Option<u8> {
    (stage == AVOCADO_RIPE).then_some(AVOCADO_HARVESTED)
}

/// `AvocadoLeavesBlock.randomTick`: only stage 1 ripens, on one random tick in
/// three (`random.nextInt(3) == 0`); returns the stage to write.
pub fn avocado_ripens(stage: u8, roll: u32) -> Option<u8> {
    (stage == 1 && roll.is_multiple_of(3)).then_some(AVOCADO_RIPE)
}

/// The configured feature a sapling grows into: the pin takes a content
/// sapling's grower from its template (oak), so the port's
/// `block_grow_feature` replaces it for its own sapling with the jar's tree.
pub fn avocado_growth_feature(block: &str) -> Option<&'static str> {
    (block == AVOCADO_SAPLING).then_some(AVOCADO_TREE)
}

/// `AvocadoLeavesBlock.isValidBonemealTarget`:
/// `blockState.getValue(STAGE) > 0`, so a stage-0 leaf refuses the meal and
/// stages 1 and 2 are targets.
pub fn avocado_takes_bonemeal(stage: u8) -> bool {
    stage > 0
}

/// `AvocadoLeavesBlock.isBonemealSuccess`: only a stage-1 leaf grows
/// (`state.getValue(STAGE) == 1`); a stage-2 target rolls false.
pub fn avocado_bonemeal_succeeds(stage: u8) -> bool {
    stage == AVOCADO_HARVESTED
}

/// `AvocadoLeavesBlock.performBonemeal`: a successful meal makes the leaf ripe
/// (`setValue(STAGE, 2)`); returns the stage to write, `None` when the meal
/// does not succeed.
pub fn avocado_bonemeal_next(stage: u8) -> Option<u8> {
    avocado_bonemeal_succeeds(stage).then_some(AVOCADO_RIPE)
}

// ---------------------------------------------------------------------------
// The crops' compiled halves
// ---------------------------------------------------------------------------

/// The ground the jar's rice crop accepts: `SushiContent.Blocks.RICE_CROP` is
/// a `WaterCropBlock` whose `CustomCropBlock` predicate is
/// `state -> state.is(Blocks.DIRT)`.
pub const RICE_GROUND: &str = "minecraft:dirt";

/// `WaterCropBlock.getStateForPlacement`: the rice crop is placed only where
/// the fluid is water at full amount (`fluidstate.is(FluidTags.WATER) &&
/// fluidstate.getAmount() == 8`); anywhere else vanilla gets `null` and the
/// stack is kept. `is_water` is the fluid identity the glue resolves (a
/// `LevelHost` cannot read a fluid key's id).
pub fn rice_plants_in(is_water: bool, amount: u8) -> bool {
    is_water && amount == 8
}

/// `CustomCropBlock.mayPlaceOn` for the rice crop: dirt only.
pub fn rice_may_stand_on(ground: &str) -> bool {
    ground == RICE_GROUND
}

/// Whether the rice seeds' click plants: the jar's two placement rules together,
/// a full water source ([`rice_plants_in`]) over dirt ([`rice_may_stand_on`]).
/// The seed item answers this where a client's dry-run prediction cannot see a
/// block Part's answer (the pin's `DryLevel`), so a refused click keeps the seed
/// on both sides instead of consuming it in the prediction.
pub fn rice_seed_plants(is_water: bool, amount: u8, ground: &str) -> bool {
    rice_plants_in(is_water, amount) && rice_may_stand_on(ground)
}

/// The most age a crop has: `CustomCropBlock.AGE` is
/// `IntegerProperty.create("age", 0, 3)` and `getMaxAge` reads the property's
/// values, so the ripe state is age 3.
pub const CROP_MAX_AGE: u32 = 3;

/// `CustomCropBlock.getBonemealAgeIncrease`: vanilla's
/// `Mth.nextInt(level.random, 2, 5)` draw divided by 3. One bone meal therefore
/// raises a crop by 0 or 1 age, where the beetroots template alone jumps by the
/// raw 2..5.
pub fn bonemeal_age_increase(vanilla_draw: u32) -> u32 {
    vanilla_draw / 3
}

/// `CropBlock.isValidBonemealTarget`: an unripe crop takes the meal, a ripe one
/// refuses it. (The jar's rice crop also requires water at its position; the
/// port's block carries no fluid state, so that gate is recorded as blocked.)
pub fn crop_takes_bonemeal(age: u32) -> bool {
    age < CROP_MAX_AGE
}

/// `CropBlock.performBonemeal`'s new age: the jar's increase, capped at
/// [`CROP_MAX_AGE`].
pub fn bonemeal_age(age: u32, vanilla_draw: u32) -> u32 {
    (age + bonemeal_age_increase(vanilla_draw)).min(CROP_MAX_AGE)
}

// ---------------------------------------------------------------------------
// The fish: the jar's two entities
// ---------------------------------------------------------------------------

/// The two fish the jar declares (`entity/ShrimpEntity.java`,
/// `entity/TunaEntity.java`), named by `proxy/SushiContent.EntityTypes`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fish {
    /// `ShrimpEntity extends AbstractSchoolingFish`, rideable and saddleable.
    Shrimp,
    /// `TunaEntity extends Cod`.
    Tuna,
}

impl Fish {
    /// The entity id, as `SushiContent.EntityTypes` names it.
    pub const fn id(self) -> &'static str {
        match self {
            Fish::Shrimp => "sushigocrafting:shrimp",
            Fish::Tuna => "sushigocrafting:tuna",
        }
    }
    /// The fish an id names, for a saved state or a readout; `None` for any
    /// other entity.
    pub fn of(id: &str) -> Option<Self> {
        match id {
            "sushigocrafting:shrimp" => Some(Fish::Shrimp),
            "sushigocrafting:tuna" => Some(Fish::Tuna),
            _ => None,
        }
    }
}

/// A fish's max air: 300, vanilla's `LivingEntity.getMaxAirSupply` for
/// anything that is not a dolphin (the pin's own breathing rule).
pub const FISH_MAX_AIR: i32 = 300;

/// A fish's max health: `AbstractFish`'s attribute default is 3, and the jar
/// sets no attribute of its own on either entity.
pub const FISH_MAX_HEALTH: f32 = 3.0;

/// The damage one drying tick deals: `WaterAnimal.handleAirSupply` hurts by 2
/// (`LivingEntity.hurt(DamageSources.drown, 2)`).
pub const FISH_DROWN_DAMAGE: f32 = 2.0;

/// One tick of a fish's air (`WaterAnimal.handleAirSupply`): where it breathes
/// (in water) the air is full at once (`setAirSupply(getMaxAirSupply())`);
/// elsewhere it loses one, and at -20 or less it is set to 0 and the fish
/// takes [`FISH_DROWN_DAMAGE`] (`shouldTakeDrowningDamage`). The second value
/// says whether this tick hurts.
pub fn fish_air(air: i32, in_water: bool) -> (i32, bool) {
    if in_water {
        return (FISH_MAX_AIR, false);
    }
    let air = air.saturating_sub(1);
    if air <= -20 { (0, true) } else { (air, false) }
}

/// The jar's tuna loot table's bone meal pool: `random_chance` 0.05
/// (`loot_table/entities/tuna.json`).
pub const TUNA_BONE_MEAL_CHANCE: f64 = 0.05;

/// What a shrimp drops (`loot_table/entities/shrimp.json`): one shrimp.
pub const SHRIMP_DROP: &str = "sushigocrafting:shrimp";

/// What a tuna drops (`loot_table/entities/tuna.json`): one raw tuna.
pub const TUNA_DROP: &str = "sushigocrafting:raw_tuna";

/// The tuna's lucky extra: one bone meal.
pub const TUNA_BONUS_DROP: &str = "minecraft:bone_meal";

/// One death's drops: the jar's entity loot tables, rolled with `chance` in
/// 0..1 (the level random's next draw). A shrimp always gives one shrimp; a
/// tuna one raw tuna, and one bone meal under the 5 % chance.
pub fn fish_drops(fish: Fish, chance: f64) -> Vec<(&'static str, u32)> {
    match fish {
        Fish::Shrimp => vec![(SHRIMP_DROP, 1)],
        Fish::Tuna => {
            let mut drops = vec![(TUNA_DROP, 1)];
            if chance < TUNA_BONE_MEAL_CHANCE {
                drops.push((TUNA_BONUS_DROP, 1));
            }
            drops
        }
    }
}

/// The swim step toward `target`: a velocity of `speed` along the way, or the
/// whole remaining distance when it is shorter, so the fish lands on its
/// target instead of overshooting it.
pub fn swim_velocity(from: [f64; 3], target: [f64; 3], speed: f64) -> [f64; 3] {
    let delta = [
        target[0] - from[0],
        target[1] - from[1],
        target[2] - from[2],
    ];
    let distance = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
    if distance == 0.0 || distance <= speed {
        return delta;
    }
    [
        delta[0] / distance * speed,
        delta[1] / distance * speed,
        delta[2] / distance * speed,
    ]
}

/// A wander target: `home` moved by up to `radius` horizontally and a quarter
/// of that vertically, from three rolls of -1..1. A general entity has no goal
/// AI, so the port's swim is its own bounded wander around where the fish was
/// put - which also keeps it inside the water it was put in.
pub fn wander_target(home: [f64; 3], rolls: [f64; 3], radius: f64) -> [f64; 3] {
    [
        home[0] + rolls[0] * radius,
        home[1] + rolls[1] * radius * 0.25,
        home[2] + rolls[2] * radius,
    ]
}

/// The flop offset of a fish on land, from two rolls of -1..1: a small
/// horizontal jitter. A general entity row has no gravity or collision of its
/// own, so the port's flop does not fall; it stays where it was put and
/// shakes, and the drying is what kills it.
pub fn flop_offset(rolls: [f64; 2], reach: f64) -> [f64; 3] {
    [rolls[0] * reach, 0.0, rolls[1] * reach]
}

// --- the fish's items: the buckets and the spawn eggs ------------------------

/// The shrimp's bucket (`SushiContent.Items.SHRIMP_BUCKET`, a `MobBucketItem`).
pub const SHRIMP_BUCKET: &str = "sushigocrafting:shrimp_bucket";
/// The tuna's bucket (`SushiContent.Items.TUNA_BUCKET`).
pub const TUNA_BUCKET: &str = "sushigocrafting:tuna_bucket";
/// The shrimp's spawn egg: NeoForge registers one per modded entity type and
/// the jar ships no egg asset, so this package declares its own.
pub const SHRIMP_SPAWN_EGG: &str = "sushigocrafting:shrimp_spawn_egg";
/// The tuna's spawn egg.
pub const TUNA_SPAWN_EGG: &str = "sushigocrafting:tuna_spawn_egg";

impl Fish {
    /// The bucket that holds it (`AbstractFish.getBucketItemStack`).
    pub const fn bucket(self) -> &'static str {
        match self {
            Fish::Shrimp => SHRIMP_BUCKET,
            Fish::Tuna => TUNA_BUCKET,
        }
    }

    /// The spawn egg that places it.
    pub const fn spawn_egg(self) -> &'static str {
        match self {
            Fish::Shrimp => SHRIMP_SPAWN_EGG,
            Fish::Tuna => TUNA_SPAWN_EGG,
        }
    }
}

/// The fish a bucket item holds, `None` for any other item.
pub fn bucket_fish(item: &str) -> Option<Fish> {
    [Fish::Shrimp, Fish::Tuna]
        .into_iter()
        .find(|fish| fish.bucket() == item)
}

/// The fish a spawn egg places, `None` for any other item.
pub fn spawn_egg_fish(item: &str) -> Option<Fish> {
    [Fish::Shrimp, Fish::Tuna]
        .into_iter()
        .find(|fish| fish.spawn_egg() == item)
}

/// Whether a fish bucket can be poured where the click found `fluid`: the mob
/// bucket holds water, so `BucketItem.emptyContents` needs a block that takes
/// it. The port pours only into an existing water source and places no fluid
/// of its own: the id and the amount in eighths (a source is 8).
pub fn bucket_pours_into(fluid: Option<(&str, u32)>) -> bool {
    matches!(fluid, Some(("minecraft:water", 8)))
}

/// Where a spawn egg's fish goes: the block beside the clicked face
/// (`SpawnEggItem` spawns at `pos.relative(direction)`).
pub fn egg_spawn_pos(clicked: [i32; 3], face: [i32; 3]) -> [i32; 3] {
    [
        clicked[0] + face[0],
        clicked[1] + face[1],
        clicked[2] + face[2],
    ]
}

/// Whether a spawn egg may put its fish at `block`: an empty block the row can
/// take (air, or water for a fish); `None` when the block could not be read.
pub fn egg_may_spawn(block: Option<&str>) -> bool {
    matches!(
        block,
        Some("minecraft:air")
            | Some("minecraft:cave_air")
            | Some("minecraft:void_air")
            | Some("minecraft:water")
    )
}

// ---------------------------------------------------------------------------
// The jar's global loot modifiers (`SeedsLootModifier`, `ItemAmountLootModifier`)
// ---------------------------------------------------------------------------

/// `Items.WHEAT_SEEDS`: the only stack `SeedsLootModifier.doApply` replaces.
pub const WHEAT_SEEDS: &str = "minecraft:wheat_seeds";

/// The blocks `data/sushigocrafting/loot_modifiers/grass_seeds.json` watches:
/// short_grass, fern, tall_grass and large_fern.
pub const GRASS_SEED_BLOCKS: [&str; 4] = [
    "minecraft:short_grass",
    "minecraft:fern",
    "minecraft:tall_grass",
    "minecraft:large_fern",
];

/// Whether the seed modifier applies to a break of `block`.
pub fn seed_loot_applies(block: &str) -> bool {
    GRASS_SEED_BLOCKS.contains(&block)
}

/// The weighted seed list of `SeedsLootModifier`, in its order: vanilla's wheat
/// seeds and every sushi seed.
pub const SEED_LOOT: [(&str, u32); 6] = [
    ("minecraft:wheat_seeds", 100),
    ("sushigocrafting:rice_seeds", 25),
    ("sushigocrafting:sesame_seeds", 10),
    ("sushigocrafting:wasabi_seeds", 25),
    ("sushigocrafting:soy_seeds", 25),
    ("sushigocrafting:cucumber_seeds", 25),
];

/// The seed list's total weight (`WeightedRandom` draws `nextInt(total)`).
pub const SEED_LOOT_TOTAL: u32 = 210;

/// `WeightedRandom.getRandomItem(random, seeds)` for a roll in
/// `0..SEED_LOOT_TOTAL`: the first entry whose cumulative weight passes it.
pub fn seed_pick(roll: u32) -> &'static str {
    let mut roll = roll % SEED_LOOT_TOTAL;
    for (id, weight) in SEED_LOOT {
        if roll < weight {
            return id;
        }
        roll -= weight;
    }
    SEED_LOOT[0].0
}

/// The seed of one container fill's own amount stream: the fill's context and
/// its ordinal hashed together. The pin's `container_loot_filled` hands a
/// read-only level host with no random stream to advance, so the modifier
/// brings its own (`JavaRandom`); this makes the stream follow the fill (its
/// table, dimension, origin, opener and how many fills came before) instead of
/// repeating one draw for every container.
pub fn container_loot_seed(
    table: &str,
    dimension: &str,
    origin: [f64; 3],
    opener: Option<u128>,
    fill: u64,
) -> i64 {
    // FNV-1a over the context, then SplitMix64's finalizer so two neighbouring
    // chests (one block apart) give unrelated seeds.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    hash = fnv1a(hash, table.as_bytes());
    hash = fnv1a(hash, &[0]);
    hash = fnv1a(hash, dimension.as_bytes());
    for value in origin {
        hash = fnv1a(hash, &value.to_bits().to_le_bytes());
    }
    hash = fnv1a(hash, &opener.unwrap_or(0).to_le_bytes());
    hash = fnv1a(hash, &[u8::from(opener.is_some())]);
    hash = fnv1a(hash, &fill.to_le_bytes());
    let mixed = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    (mixed ^ (mixed >> 31)) as i64
}

/// One FNV-1a step: `hash` extended by `bytes`.
fn fnv1a(mut hash: u64, bytes: &[u8]) -> u64 {
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The amount each stack of one container fill gets: `AmountItem.random(null,
/// level)` for every `AmountItem` stack, in roll order from the fill's own
/// stream, and nothing for another item. `stacks` gives each rolled stack's
/// bounds (`None` for an item that is not an `AmountItem`); `seed` is
/// [`container_loot_seed`].
pub fn container_amounts(stacks: &[Option<Amount>], seed: i64) -> Vec<Option<u32>> {
    let mut random = JavaRandom::new(seed);
    let mut rolled = Vec::with_capacity(stacks.len());
    for bounds in stacks {
        let Some(amount) = *bounds else {
            rolled.push(None);
            continue;
        };
        let span = amount.max.saturating_sub(amount.min).max(1);
        rolled.push(Some(cut_amount(amount, random.next_int(span))));
    }
    rolled
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The jar's tags, as `data/c/tags/item/**` writes them.
    fn tags(item: &str, tag: &str) -> bool {
        match tag {
            "c:crops/cucumber" => item == "sushigocrafting:cucumber",
            "c:fruits/avocado" => item == "sushigocrafting:avocado",
            "c:crops/wasabi_root" => item == "sushigocrafting:wasabi_root",
            "c:raw_fishes/tuna" => item == "sushigocrafting:raw_tuna",
            "c:crops/soybean" => item == "sushigocrafting:soy_bean",
            "c:tools/knives" => item == "sushigocrafting:cleaver_knife",
            _ => false,
        }
    }

    #[test]
    fn the_six_recipes_are_the_jars() {
        let want = [
            (
                Input::Tag("c:fruits/avocado"),
                "sushigocrafting:avocado_slices",
                (100, 500, 1000),
            ),
            (
                Input::Id("minecraft:cod"),
                "sushigocrafting:imitation_crab",
                (50, 200, 400),
            ),
            (
                Input::Tag("c:crops/cucumber"),
                "sushigocrafting:cucumber_slices",
                (50, 200, 400),
            ),
            (
                Input::Tag("c:raw_fishes/salmon"),
                "sushigocrafting:salmon_fillet",
                (500, 2000, 4000),
            ),
            (
                Input::Tag("c:raw_fishes/tuna"),
                "sushigocrafting:tuna_fillet",
                (1000, 3000, 6000),
            ),
            (
                Input::Tag("c:crops/wasabi_root"),
                "sushigocrafting:wasabi_paste",
                (10, 50, 100),
            ),
        ];
        assert_eq!(BOARD_RECIPES.len(), want.len(), "the jar has six recipes");
        for (recipe, (input, output, (min, max, combine))) in BOARD_RECIPES.iter().zip(want) {
            assert_eq!(recipe.input, input, "{output} input");
            assert_eq!(recipe.output, output, "{input:?} output");
            assert_eq!(
                recipe.amount,
                Amount {
                    min,
                    max,
                    max_combine: combine
                },
                "{output} amount"
            );
        }
    }

    #[test]
    fn an_item_and_a_tag_both_find_their_recipe() {
        let cod = recipe_for("minecraft:cod", tags).expect("cod is a recipe input");
        assert_eq!(cod.output, "sushigocrafting:imitation_crab");
        let tuna =
            recipe_for("sushigocrafting:raw_tuna", tags).expect("the tuna tag is a recipe input");
        assert_eq!(tuna.output, "sushigocrafting:tuna_fillet");
    }

    #[test]
    fn a_non_ingredient_is_not_a_recipe_input() {
        assert!(recipe_for("minecraft:dirt", tags).is_none());
        assert!(!accepts("minecraft:stick", tags));
        assert!(accepts("sushigocrafting:cucumber", tags));
    }

    #[test]
    fn the_jars_cleaver_is_a_knife_and_a_stick_is_not() {
        assert!(is_knife("sushigocrafting:cleaver_knife", tags));
        assert!(is_knife("farmersdelight:iron_knife", |item, tag| {
            tag == "c:tools/knife" && item == "farmersdelight:iron_knife"
        }));
        assert!(!is_knife("minecraft:stick", tags));
    }

    #[test]
    fn five_strokes_count_and_the_sixth_cuts() {
        assert_eq!(stroke(0), Stroke::Counting(1));
        assert_eq!(stroke(1), Stroke::Counting(2));
        assert_eq!(stroke(4), Stroke::Counting(5));
        assert_eq!(stroke(5), Stroke::Cut);
    }

    #[test]
    fn a_cut_gives_the_jar_amount_for_the_roll() {
        let cucumber = BOARD_RECIPES[2].amount;
        assert_eq!(cut_amount(cucumber, 0), 50);
        assert_eq!(cut_amount(cucumber, 149), 199);
        assert_eq!(cut_amount(cucumber, 99_999), 199);
        let tuna = BOARD_RECIPES[4].amount;
        assert_eq!(cut_amount(tuna, 0), 1000);
        assert_eq!(cut_amount(tuna, 1999), 2999);
    }

    #[test]
    fn a_single_stack_stops_at_max_combine() {
        let capped = Amount {
            min: 100,
            max: 200,
            max_combine: 150,
        };
        assert_eq!(cut_amount(capped, 60), 150);
    }

    /// Steady Hands adds `(amplifier + 1) * min` before the maxCombine clamp.
    #[test]
    fn steady_hands_raises_a_cut_by_its_amplifier() {
        let cucumber = BOARD_RECIPES[2].amount;
        assert_eq!(steady_hands_extra(0, cucumber.min), 50);
        assert_eq!(steady_hands_extra(2, cucumber.min), 150);
        assert_eq!(steady_hands_extra(9, cucumber.min), 500);
        assert_eq!(cut_amount_with_extra(cucumber, 0, 0), 50);
        assert_eq!(cut_amount_with_extra(cucumber, 0, 50), 100);
        // 500 extra is past the 400 maxCombine: the clamp is the jar's.
        assert_eq!(cut_amount_with_extra(cucumber, 0, 500), 400);
        assert_eq!(cut_amount_with_extra(cucumber, 149, 500), 400);
    }

    #[test]
    fn a_slot_takes_only_its_own_item_and_only_what_fits() {
        assert_eq!(fits(None, "sushigocrafting:cucumber", 5, 64), 5);
        assert_eq!(
            fits(
                Some(("sushigocrafting:cucumber", 60)),
                "sushigocrafting:cucumber",
                64,
                64
            ),
            4
        );
        assert_eq!(
            fits(
                Some(("sushigocrafting:cucumber", 10)),
                "minecraft:cod",
                1,
                64
            ),
            0
        );
        assert_eq!(
            fits(
                Some(("sushigocrafting:cucumber", 64)),
                "sushigocrafting:cucumber",
                3,
                64
            ),
            0
        );
    }

    #[test]
    fn the_board_turns_toward_its_placer() {
        assert_eq!(facing_for_yaw(0.0), "north");
        assert_eq!(facing_for_yaw(90.0), "east");
        assert_eq!(facing_for_yaw(180.0), "south");
        assert_eq!(facing_for_yaw(-90.0), "west");
        assert_eq!(facing_for_yaw(350.0), "north");
    }

    #[test]
    fn the_readout_names_the_input_the_strokes_and_the_next_output() {
        let line = summary(
            [202, 101, 0],
            Some(("sushigocrafting:cucumber", 1)),
            3,
            Some(&BOARD_RECIPES[2]),
        );
        assert!(line.contains("at 202 101 0"), "{line}");
        assert!(line.contains("input=sushigocrafting:cucumber x1"), "{line}");
        assert!(line.contains("clicks=3/6"), "{line}");
        assert!(
            line.contains("next=sushigocrafting:cucumber_slices 50..199"),
            "{line}"
        );
        let empty = summary([1, 2, 3], None, 0, None);
        assert!(empty.contains("input=none"), "{empty}");
        assert!(empty.contains("clicks=0/6"), "{empty}");
        assert!(empty.contains("next=none"), "{empty}");
    }

    // -----------------------------------------------------------------------
    // The fermentation barrel
    // -----------------------------------------------------------------------

    #[test]
    fn the_two_barrel_recipes_are_the_jars() {
        // `data/sushigocrafting/recipe/fermenting_barrel/cheese.json` has
        // `"input": []` and milk 250; `soy.json` takes `#c:crops/soybean` and
        // water 250. The amounts are `amountItem("cheese", …, 50, 250, 500)` and
        // `amountItem("soy_sauce", …, 10, 50, 100)` in `SushiContent.Items`.
        assert_eq!(BARREL_RECIPES.len(), 2, "the jar has two barrel recipes");
        assert_eq!(
            BARREL_RECIPES[0],
            BarrelRecipe {
                input: None,
                fluid: (MILK, 250),
                output: "sushigocrafting:cheese",
                amount: Amount {
                    min: 50,
                    max: 250,
                    max_combine: 500,
                },
            },
            "cheese"
        );
        assert_eq!(
            BARREL_RECIPES[1],
            BarrelRecipe {
                input: Some(Input::Tag("c:crops/soybean")),
                fluid: (WATER, 250),
                output: "sushigocrafting:soy_sauce",
                amount: Amount {
                    min: 10,
                    max: 50,
                    max_combine: 100,
                },
            },
            "soy sauce"
        );
        assert_eq!(BARREL_TANK_MB, 2_000, "the jar's tank");
        assert_eq!(BARREL_TICKS, 100, "the jar's bar");
    }

    #[test]
    fn an_empty_slot_is_the_cheese_recipe_and_a_soy_bean_is_the_soy_one() {
        // `Ingredient.EMPTY.test(empty)` is true, so cheese runs with nothing in
        // the input slot; anything in it rules cheese out.
        assert_eq!(
            barrel_recipe(None, Some((MILK, 250)), tags).map(|r| r.output),
            Some("sushigocrafting:cheese")
        );
        assert!(
            barrel_recipe(Some("sushigocrafting:soy_bean"), Some((MILK, 250)), tags).is_none(),
            "a filled slot is not the cheese recipe"
        );
        assert_eq!(
            barrel_recipe(Some("sushigocrafting:soy_bean"), Some((WATER, 250)), tags)
                .map(|r| r.output),
            Some("sushigocrafting:soy_sauce")
        );
        assert!(
            barrel_recipe(None, Some((WATER, 250)), tags).is_none(),
            "soy sauce needs its bean"
        );
        assert!(
            barrel_recipe(Some("sushigocrafting:cucumber"), Some((WATER, 2_000)), tags).is_none(),
            "a cucumber is not the soy recipe's input"
        );
    }

    #[test]
    fn the_tank_must_hold_the_recipes_own_fluid_and_enough_of_it() {
        let bean = Some("sushigocrafting:soy_bean");
        assert!(
            barrel_recipe(bean, Some((WATER, 249)), tags).is_none(),
            "249 mB is short of the 250 a batch drains"
        );
        assert!(barrel_recipe(bean, Some((WATER, 250)), tags).is_some());
        assert!(
            barrel_recipe(bean, None, tags).is_none(),
            "an empty tank starts nothing"
        );
        assert!(
            barrel_recipe(bean, Some((MILK, 2_000)), tags).is_none(),
            "milk is not the soy recipe's fluid"
        );
    }

    #[test]
    fn a_full_or_foreign_output_slot_starts_nothing() {
        let cheese = |slot| barrel_startable(None, Some((MILK, 1_000)), slot, tags);
        assert!(cheese(None).is_some(), "an empty output slot takes one");
        assert!(
            cheese(Some(("sushigocrafting:cheese", 499))).is_some(),
            "one under maxCombineAmount is room"
        );
        assert!(
            cheese(Some(("sushigocrafting:cheese", 500))).is_none(),
            "500 is the cap"
        );
        assert!(
            cheese(Some(("minecraft:dirt", 1))).is_none(),
            "another item is not the recipe's output"
        );
    }

    #[test]
    fn ninety_nine_ticks_count_and_the_hundredth_finishes() {
        assert_eq!(barrel_step(0, true), Step::Counting(1));
        assert_eq!(barrel_step(98, true), Step::Counting(99));
        assert_eq!(barrel_step(99, true), Step::Finish);
        // A barrel that cannot start resets, as `setCanReset` does.
        assert_eq!(barrel_step(37, false), Step::Reset);
        assert_eq!(barrel_step(0, false), Step::Reset);
    }

    #[test]
    fn finishing_takes_one_input_drains_a_batch_and_rolls_the_output() {
        let soy = &BARREL_RECIPES[1];
        let batch = barrel_finish(
            soy,
            Some(("sushigocrafting:soy_bean", 3)),
            Some((WATER, 2_000)),
            None,
            17,
        );
        assert_eq!(batch.input_left, Some(2), "one bean per batch");
        assert_eq!(batch.fluid_left, Some((WATER, 1_750)), "250 mB a batch");
        assert_eq!(batch.output_amount, 27, "10 + 17, inside 10..49");
        // The last bean empties the slot; the last bucket empties the tank.
        let last = barrel_finish(
            soy,
            Some(("sushigocrafting:soy_bean", 1)),
            Some((WATER, 250)),
            None,
            0,
        );
        assert_eq!(last.input_left, None);
        assert_eq!(last.fluid_left, None);
        // Cheese runs with an empty input slot, which stays empty.
        let cheese = barrel_finish(&BARREL_RECIPES[0], None, Some((MILK, 2_000)), None, 0);
        assert_eq!(cheese.input_left, None);
        assert_eq!(cheese.fluid_left, Some((MILK, 1_750)));
        assert_eq!(cheese.output_amount, 50);
    }

    #[test]
    fn an_output_already_holding_the_item_adds_the_roll_up_to_its_cap() {
        let soy = &BARREL_RECIPES[1];
        // `AmountItem.combineStacks`: min(maxCombine, have + rolled).
        assert_eq!(
            combined_amount(Some(("sushigocrafting:soy_sauce", 90)), soy.output, 30, 100),
            100
        );
        assert_eq!(
            combined_amount(Some(("sushigocrafting:soy_sauce", 40)), soy.output, 30, 100),
            70
        );
        assert_eq!(
            combined_amount(Some(("minecraft:dirt", 40)), soy.output, 30, 100),
            30,
            "another item's slot is replaced, not added to"
        );
    }

    #[test]
    fn a_bucket_fills_the_tank_and_an_empty_bucket_is_refused() {
        assert_eq!(
            bucket_click("minecraft:milk_bucket", None),
            Bucket::Fill { fluid: MILK }
        );
        assert_eq!(
            bucket_click("minecraft:water_bucket", Some((WATER, 1_000))),
            Bucket::Fill { fluid: WATER }
        );
        assert_eq!(
            bucket_click("minecraft:water_bucket", Some((MILK, 1_000))),
            Bucket::Refused,
            "a tank holding milk takes no water"
        );
        assert_eq!(
            bucket_click("minecraft:milk_bucket", Some((MILK, 1_500))),
            Bucket::Refused,
            "500 mB of room is not a bucket"
        );
        // `Action.FILL`: the tank never gives a player its fluid back.
        assert_eq!(
            bucket_click("minecraft:bucket", Some((WATER, 1_000))),
            Bucket::Refused
        );
        assert_eq!(bucket_click("minecraft:bucket", None), Bucket::Refused);
        assert_eq!(
            bucket_click("minecraft:stick", Some((WATER, 1_000))),
            Bucket::NotYours
        );
    }

    #[test]
    fn the_barrel_readout_names_the_input_the_tank_the_bar_and_the_next_output() {
        let line = barrel_summary(
            [203, 101, 0],
            Some(("sushigocrafting:soy_bean", 2)),
            Some((WATER, 1_000)),
            41,
            Some(&BARREL_RECIPES[1]),
        );
        assert!(line.contains("at 203 101 0"), "{line}");
        assert!(line.contains("input=sushigocrafting:soy_bean x2"), "{line}");
        assert!(
            line.contains("fluid=minecraft:water 1000/2000 mB"),
            "{line}"
        );
        assert!(line.contains("progress=41/100"), "{line}");
        assert!(
            line.contains("next=sushigocrafting:soy_sauce 10..49"),
            "{line}"
        );
        let empty = barrel_summary([0, 0, 0], None, None, 0, None);
        assert!(empty.contains("input=none"), "{empty}");
        assert!(empty.contains("fluid=none 0/2000 mB"), "{empty}");
        assert!(empty.contains("progress=0/100"), "{empty}");
        assert!(empty.contains("next=none"), "{empty}");
    }

    // -----------------------------------------------------------------------
    // The rice cooker
    // -----------------------------------------------------------------------

    fn rice_tags(item: &str, tag: &str) -> bool {
        tag == RICE_TAG && item == "sushigocrafting:rice"
    }

    #[test]
    fn the_rice_cooker_is_the_jars_tank_bar_and_cooked_rice_bounds() {
        assert_eq!(RICE_TAG, "c:crops/rice");
        assert_eq!(
            RICE_TANK_MB, 8_000,
            "FluidTankComponent(\"water\", 8000, …)"
        );
        assert_eq!(RICE_WATER_MB, 1_000, "drainForced(1000, …)");
        assert_eq!(RICE_TICKS, 100, "ProgressBarComponent(99, 48, 100)");
        assert_eq!(
            RICE_INPUT_SLOTS, 4,
            "InventoryComponent(\"input\", 20, 38, 4)"
        );
        assert_eq!(RICE_PER_SLOT, 50, "getSlotsFilled() * 50");
        assert_eq!(
            COOKED_RICE_AMOUNT,
            Amount {
                min: 50,
                max: 500,
                max_combine: 2_000
            },
            "amountItem(\"cooked_rice\", …, 50, 500, 2000)"
        );
        assert_eq!(COOKED_RICE, "sushigocrafting:cooked_rice");
    }

    #[test]
    fn only_rice_is_the_cookers_input() {
        assert!(is_rice("sushigocrafting:rice", rice_tags));
        assert!(!is_rice("sushigocrafting:cucumber", rice_tags));
        assert!(
            !is_rice("minecraft:wheat", |_, _| false),
            "an absent tag matches nothing"
        );
    }

    #[test]
    fn the_filled_slots_count_the_non_empty_inputs() {
        assert_eq!(filled_slots([None, None, None, None]), 0);
        assert_eq!(filled_slots([Some(1), None, Some(1), None]), 2);
        assert_eq!(filled_slots([Some(1), Some(1), Some(1), Some(1)]), 4);
    }

    #[test]
    fn a_batch_needs_room_in_the_output_slot() {
        assert!(rice_output_takes(None), "an empty output takes one");
        assert!(
            rice_output_takes(Some((COOKED_RICE, 1_999))),
            "one under maxCombineAmount is room"
        );
        assert!(
            !rice_output_takes(Some((COOKED_RICE, 2_000))),
            "2000 is the cap"
        );
        assert!(
            !rice_output_takes(Some(("minecraft:dirt", 1))),
            "another item is not the batch's output"
        );
    }

    #[test]
    fn a_batch_starts_with_burn_rice_water_and_room() {
        let water = Some((WATER, 1_000));
        assert!(rice_can_start(1, water, None, 1));
        assert!(!rice_can_start(0, water, None, 1), "no rice, no batch");
        assert!(
            !rice_can_start(1, Some((WATER, 999)), None, 1),
            "999 mB is short of the 1,000 a batch drains"
        );
        assert!(
            !rice_can_start(1, None, None, 1),
            "an empty tank starts nothing"
        );
        assert!(!rice_can_start(1, water, None, 0), "no burn, no batch");
        assert!(
            !rice_can_start(1, water, Some((COOKED_RICE, 2_000)), 1),
            "a full output starts nothing"
        );
        assert!(
            !rice_can_start(1, Some(("minecraft:milk", 8_000)), None, 1),
            "the tank's validator is water"
        );
    }

    #[test]
    fn finishing_cooks_fifty_per_slot_drains_a_thousand_and_spends_a_burn() {
        let batch = rice_finish(3, Some((WATER, 2_500)), None, 250);
        assert_eq!(batch.amount, 150, "3 slots * 50");
        assert_eq!(batch.fluid_left, Some((WATER, 1_500)));
        assert_eq!(batch.burn_left, 50, "one 200-tick batch of the burn");
        let combining = rice_finish(2, Some((WATER, 1_000)), Some((COOKED_RICE, 1_990)), 100);
        assert_eq!(combining.amount, 2_000, "min(2000, 1990 + 100)");
        assert_eq!(
            combining.fluid_left, None,
            "the last water empties the tank"
        );
        assert_eq!(combining.burn_left, 0, "the burn cannot go below zero");
    }

    #[test]
    fn the_water_tank_takes_a_water_bucket_and_refuses_the_rest() {
        assert_eq!(
            rice_bucket_click("minecraft:water_bucket", None),
            RiceBucket::Fill
        );
        assert_eq!(
            rice_bucket_click("minecraft:water_bucket", Some((WATER, 7_000))),
            RiceBucket::Fill
        );
        assert_eq!(
            rice_bucket_click("minecraft:water_bucket", Some((WATER, 7_500))),
            RiceBucket::Refused,
            "500 mB of room is not a bucket"
        );
        assert_eq!(
            rice_bucket_click("minecraft:milk_bucket", None),
            RiceBucket::Refused,
            "the validator is water only"
        );
        assert_eq!(
            rice_bucket_click("minecraft:bucket", Some((WATER, 1_000))),
            RiceBucket::Refused,
            "Action.FILL never drains the tank"
        );
        assert_eq!(
            rice_bucket_click("minecraft:stick", None),
            RiceBucket::NotYours
        );
    }

    #[test]
    fn the_rice_cooker_readout_names_the_slots_the_tank_the_bar_and_the_burn() {
        let inputs = [Some(("sushigocrafting:rice", 1)), None, None, None];
        let line = rice_summary([204, 101, 0], &inputs, Some((WATER, 1_000)), 41, 8, true);
        assert!(line.contains("at 204 101 0"), "{line}");
        assert!(line.contains("inputs=1/4"), "{line}");
        assert!(
            line.contains("fluid=minecraft:water 1000/8000 mB"),
            "{line}"
        );
        assert!(line.contains("progress=41/100"), "{line}");
        assert!(line.contains("burn=8"), "{line}");
        assert!(line.contains("next=sushigocrafting:cooked_rice"), "{line}");
        let idle = rice_summary([0, 0, 0], &[], None, 0, 0, false);
        assert!(idle.contains("inputs=0/4"), "{idle}");
        assert!(idle.contains("fluid=none 0/8000 mB"), "{idle}");
        assert!(idle.contains("next=none"), "{idle}");
    }

    #[test]
    fn the_max_combine_table_is_the_jars_amount_items() {
        assert_eq!(max_combine("sushigocrafting:cheese"), Some(500));
        assert_eq!(max_combine("sushigocrafting:cucumber_slices"), Some(400));
        assert_eq!(max_combine("sushigocrafting:tuna_fillet"), Some(6_000));
        assert_eq!(
            max_combine("sushigocrafting:rice"),
            None,
            "rice is a plain item, not an AmountItem"
        );
        assert_eq!(max_combine("minecraft:stick"), None);
        // Every AmountItem the jar declares has one row; no id repeats.
        let mut ids: Vec<&str> = AMOUNT_ITEMS.iter().map(|(id, _)| *id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), AMOUNT_ITEMS.len(), "no duplicate ids");
        for (id, amount) in AMOUNT_ITEMS {
            assert_eq!(max_combine(id), Some(amount.max_combine), "{id}");
        }
    }

    #[test]
    fn two_amount_stacks_combine_only_when_they_match_and_fit() {
        assert!(can_combine(
            ("sushigocrafting:cheese", 1, 150),
            ("sushigocrafting:cheese", 1, 200)
        ));
        assert!(
            can_combine(
                ("sushigocrafting:cheese", 1, 500),
                ("sushigocrafting:cheese", 1, 0)
            ),
            "exactly at the cap"
        );
        assert!(
            !can_combine(
                ("sushigocrafting:cheese", 1, 400),
                ("sushigocrafting:cheese", 1, 200)
            ),
            "600 > 500"
        );
        assert!(
            !can_combine(
                ("sushigocrafting:cheese", 1, 100),
                ("sushigocrafting:soy_sauce", 1, 100)
            ),
            "different items"
        );
        assert!(
            !can_combine(
                ("sushigocrafting:cheese", 2, 100),
                ("sushigocrafting:cheese", 1, 100)
            ),
            "a stack of two is not a single amount item"
        );
        assert!(
            !can_combine(
                ("sushigocrafting:rice", 1, 100),
                ("sushigocrafting:rice", 1, 100)
            ),
            "not an AmountItem"
        );
    }

    #[test]
    fn a_combined_amount_is_the_sum_capped_at_the_maximum() {
        assert_eq!(combine_amount(150, 200, 500), 350);
        assert_eq!(combine_amount(400, 300, 500), 500, "capped");
        assert_eq!(combine_amount(0, 0, 500), 0);
    }

    #[test]
    fn the_cooler_takes_the_first_matching_pair_in_slot_order() {
        let none = [None; 4];
        assert_eq!(cooler_pair(&none), None, "an empty cooler combines nothing");
        let slots = [
            Some(("sushigocrafting:cheese", 1, 100)),
            Some(("sushigocrafting:soy_sauce", 1, 50)),
            Some(("sushigocrafting:cheese", 1, 200)),
            Some(("sushigocrafting:cheese", 1, 400)),
        ];
        assert_eq!(
            cooler_pair(&slots),
            Some((0, 2, 300)),
            "0+2 first; 0+3 would be 500"
        );
        let capped = [
            Some(("sushigocrafting:cheese", 1, 400)),
            Some(("sushigocrafting:cheese", 1, 200)),
            Some(("sushigocrafting:cheese", 1, 300)),
        ];
        assert_eq!(
            cooler_pair(&capped),
            Some((1, 2, 500)),
            "0+1 is over the cap, so the scan moves on to 1+2"
        );
    }

    #[test]
    fn the_cooler_readout_names_the_slots_and_their_amounts() {
        let slots = [
            Some(("sushigocrafting:cheese", 1, 150)),
            None,
            Some(("sushigocrafting:soy_sauce", 1, 40)),
        ];
        let line = cooler_summary([204, 101, 12], &slots);
        assert!(
            line.starts_with("sushigocrafting:cooler_box at 204 101 12:"),
            "{line}"
        );
        assert!(line.contains("filled=2"), "{line}");
        assert!(line.contains("0:sushigocrafting:cheese=150"), "{line}");
        assert!(line.contains("2:sushigocrafting:soy_sauce=40"), "{line}");
        let empty = cooler_summary([0, 0, 0], &[]);
        assert!(empty.contains("filled=0"), "{empty}");
        assert!(empty.contains("slots=none"), "{empty}");
    }

    // --- the combine_amount crafting recipe --------------------------------

    #[test]
    fn the_combine_recipe_merges_exactly_two_matching_amount_stacks() {
        let grid = [
            Some(("sushigocrafting:cheese", 1, 150)),
            None,
            Some(("sushigocrafting:cheese", 1, 200)),
            None,
        ];
        assert_eq!(
            grid_combine(&grid),
            Some(("sushigocrafting:cheese", 350)),
            "150 + 200 in two cells of a 2x2"
        );
        // The shape does not matter: a 1x2 and a 3x3 are the same list of cells.
        let one_by_two = [
            Some(("sushigocrafting:cheese", 1, 150)),
            Some(("sushigocrafting:cheese", 1, 200)),
        ];
        assert_eq!(
            grid_combine(&one_by_two),
            Some(("sushigocrafting:cheese", 350))
        );
        let mut three_by_three = [None; 9];
        three_by_three[0] = Some(("sushigocrafting:cheese", 1, 150));
        three_by_three[8] = Some(("sushigocrafting:cheese", 1, 200));
        assert_eq!(
            grid_combine(&three_by_three),
            Some(("sushigocrafting:cheese", 350)),
            "the corners of a 3x3"
        );
    }

    #[test]
    fn the_combine_recipe_refuses_anything_but_one_matching_pair() {
        let cheese = |amount| Some(("sushigocrafting:cheese", 1, amount));
        assert_eq!(
            grid_combine(&[cheese(150), Some(("sushigocrafting:soy_sauce", 1, 100))]),
            None,
            "different AmountItems"
        );
        assert_eq!(
            grid_combine(&[cheese(400), cheese(200)]),
            None,
            "600 > the cheese's 500 cap"
        );
        assert_eq!(
            grid_combine(&[cheese(150), cheese(200), cheese(100)]),
            None,
            "three stacks"
        );
        assert_eq!(grid_combine(&[cheese(150)]), None, "one stack");
        assert_eq!(
            grid_combine(&[Some(("sushigocrafting:cheese", 2, 150)), cheese(200)]),
            None,
            "a stack of two is not a single amount item"
        );
        let rice = Some(("sushigocrafting:rice", 1, 100));
        assert_eq!(
            grid_combine(&[rice, rice]),
            None,
            "rice is not an AmountItem"
        );
        assert_eq!(grid_combine(&[None, None]), None, "an empty grid");
    }

    // --- the roller -------------------------------------------------------

    #[test]
    fn the_food_ingredients_are_the_jars() {
        // api/impl/FoodIngredient.java: name, item, default amount, consumer.
        let want = [
            ("rice", "sushigocrafting:cooked_rice", 30, true),
            ("nori", "sushigocrafting:nori_sheets", 1, false),
            ("tuna", "sushigocrafting:tuna_fillet", 30, true),
            ("salmon", "sushigocrafting:salmon_fillet", 30, true),
            ("avocado", "sushigocrafting:avocado_slices", 45, true),
            ("cucumber", "sushigocrafting:cucumber_slices", 15, true),
            ("sesame", "sushigocrafting:sesame_seed", 6, true),
            ("crab", "sushigocrafting:imitation_crab", 30, true),
            ("wakame", "minecraft:seagrass", 1, false),
            ("tobiko", "sushigocrafting:tobiko", 12, true),
            ("cheese", "sushigocrafting:cheese", 12, true),
            ("shrimp", "sushigocrafting:shrimp", 30, true),
            ("chicken", "minecraft:cooked_chicken", 30, true),
            ("soy_sauce", "sushigocrafting:soy_sauce", 4, true),
            ("wasabi", "sushigocrafting:wasabi_paste", 4, true),
        ];
        for (name, item, amount, by_weight) in want {
            let row = ingredient(name).unwrap_or_else(|| panic!("{name} missing"));
            assert_eq!(row.item, item, "{name} item");
            assert_eq!(row.default_amount, amount, "{name} amount");
            assert_eq!(row.by_weight, by_weight, "{name} consumer");
        }
        assert_eq!(ingredient_of("minecraft:dirt"), None, "an unknown item");
        assert_eq!(ingredient(EMPTY_INGREDIENT).map(|row| row.item), Some(""));
    }

    #[test]
    fn the_six_food_types_are_the_jars() {
        let names: Vec<&str> = FOOD_TYPES.iter().map(|row| row.name).collect();
        assert_eq!(
            names,
            [
                "maki",
                "gunkan",
                "california",
                "nigiri",
                "onigiri",
                "temaki"
            ]
        );
        assert_eq!(max_ingredients(), 6, "california is the widest");
        let onigiri = food_type("onigiri").expect("onigiri");
        assert_eq!(onigiri.ingredients.len(), 2);
        assert_eq!(onigiri.name_index, &[] as &[usize]);
        assert_eq!(
            food_type("MAKI").map(|row| row.name),
            Some("maki"),
            "case-insensitive"
        );
        assert_eq!(food_type("sashimi"), None);
        assert_eq!(food_type_index("california"), Some(2));
        assert_eq!(slot_position(0), Some([138.0, 49.0]));
        assert_eq!(slot_position(2), Some([78.0, 49.0]));
        assert_eq!(slot_position(5), Some([12.0, 77.0]));
        assert_eq!(slot_position(6), None);
    }

    #[test]
    fn the_generated_foods_are_the_jars_thirty_four() {
        let want = [
            "salmon_maki",
            "tuna_maki",
            "avocado_maki",
            "cucumber_maki",
            "crab_maki",
            "salmon_gunkan",
            "tuna_gunkan",
            "wakame_gunkan",
            "tobiko_tuna_cucumber_california",
            "tuna_cucumber_california",
            "tobiko_tuna_california",
            "tuna_california",
            "tobiko_tuna_cheese_california",
            "tuna_cheese_california",
            "tobiko_salmon_cucumber_california",
            "salmon_cucumber_california",
            "tobiko_salmon_california",
            "salmon_california",
            "tobiko_salmon_cheese_california",
            "salmon_cheese_california",
            "tobiko_crab_cucumber_california",
            "crab_cucumber_california",
            "tobiko_crab_california",
            "crab_california",
            "tobiko_crab_cheese_california",
            "crab_cheese_california",
            "salmon_nigiri",
            "tuna_nigiri",
            "shrimp_nigiri",
            "onigiri",
            "salmon_temaki",
            "tuna_temaki",
            "shrimp_temaki",
            "chicken_temaki",
        ];
        let got = generated_foods();
        assert_eq!(
            got.len(),
            want.len(),
            "the jar generates {} foods",
            want.len()
        );
        for (index, name) in want.iter().enumerate() {
            assert_eq!(
                got[index],
                format!("sushigocrafting:{name}"),
                "food {index}"
            );
        }
    }

    #[test]
    fn a_food_name_is_its_name_index_ingredients_then_the_type() {
        let maki = food_type("maki").expect("maki");
        assert_eq!(food_name(maki, &["nori", "rice", "salmon"]), "salmon_maki");
        let california = food_type("california").expect("california");
        // name_index [5, 2, 4]: tobiko, crab, cucumber.
        assert_eq!(
            food_name(
                california,
                &["nori", "rice", "crab", "avocado", "cucumber", "tobiko"]
            ),
            "tobiko_crab_cucumber_california"
        );
        // An empty option drops out of the name.
        assert_eq!(
            food_name(
                california,
                &["nori", "rice", "tuna", "avocado", "empty", "empty"]
            ),
            "tuna_california"
        );
    }

    #[test]
    fn the_java_random_matches_java_util_random() {
        // java.util.Random(12345): the first six nextInt(5) are 1,0,1,3,0,4
        // (computed with the JDK's algorithm, the same one the jar uses).
        let mut random = JavaRandom::new(12345);
        let drawn: Vec<u32> = (0..6).map(|_| random.next_int(5)).collect();
        assert_eq!(drawn, [1, 0, 1, 3, 0, 4]);
        // A power-of-two bound takes the shift branch.
        let mut random = JavaRandom::new(0);
        let drawn: Vec<u32> = (0..4).map(|_| random.next_int(4)).collect();
        assert_eq!(drawn, [2, 3, 0, 2]);
        assert_eq!(java_hash("maki"), 3_343_858);
        assert_eq!(java_hash("california"), -534_640_968);
        assert_eq!(java_hash(""), 0);
    }

    #[test]
    fn the_block_pos_packs_like_javas_as_long() {
        // BlockPos.asLong: (x & 0x3FFFFFF) << 38 | (z & 0x3FFFFFF) << 12 | (y & 0xFFF).
        assert_eq!(block_pos_as_long([0, 0, 0]), 0);
        assert_eq!(block_pos_as_long([0, 1, 0]), 1);
        assert_eq!(block_pos_as_long([0, 0, 1]), 4096);
        assert_eq!(block_pos_as_long([1, 0, 0]), 274_877_906_944);
        // A negative coordinate wraps through the mask, as Java's long does.
        assert_eq!(block_pos_as_long([-1, 0, 0]), -274_877_906_944);
        assert_eq!(block_pos_as_long([0, 0, -1]), 274_877_902_848);
        assert_eq!(block_pos_as_long([0, -1, 0]), 4095);
        // Two boards one block apart in z differ by exactly 4096, which is what
        // the harness uses to make two seeds equal with the clicks command.
        assert_eq!(
            block_pos_as_long([200, 101, -3]) - block_pos_as_long([200, 101, -4]),
            4096
        );
    }

    #[test]
    fn the_board_tilt_is_javas_random_of_clicks_plus_pos() {
        // The exact values come from an independent Python oracle of
        // java.util.Random and BlockPos.asLong (tools/tilt_expected.py), not from
        // this code:
        //   tilt(0, [202, 101, 0]) = 10    tilt(0, [202, 101, 1]) = -4
        //   tilt(4096, [202, 101, 0]) = -4 (the same seed as the board above)
        //   tilt(23, [200, 101, -4]) = -12 tilt(26, [200, 101, -3]) = 12
        assert_eq!(board_tilt(0, [202, 101, 0]), 10);
        assert_eq!(board_tilt(0, [202, 101, 1]), -4);
        assert_eq!(
            board_tilt(4096, [202, 101, 0]),
            board_tilt(0, [202, 101, 1]),
            "one block of z is 4096 in asLong, so 4096 clicks make the seeds equal"
        );
        assert_eq!(board_tilt(23, [200, 101, -4]), -12);
        assert_eq!(board_tilt(26, [200, 101, -3]), 12);
        // The tilt is the plain triangular draw: in -(15-1)..15-1, and 0 is a
        // possible value (the jar draws two nextInt(15) and subtracts).
        for clicks in 0..200 {
            let tilt = board_tilt(clicks, [200, 101, -4]);
            assert!((-14..=14).contains(&tilt), "tilt {tilt} out of range");
        }
    }

    #[test]
    fn the_board_pose_is_upstreams_exact_transform() {
        // CuttingBoardRenderer: translate(0.5, 0.1, 0.5); Y facing (north none,
        // south 180, east Axis.YN 90 = -90, west Axis.YP 90); Axis.YN tilt;
        // Axis.XP 90; scale 0.5.
        assert_eq!(
            item_pose("north", 0),
            ItemPose {
                at: [0.5, 0.1, 0.5],
                yaw: 0.0,
                pitch: 90.0,
                scale: 0.5,
            }
        );
        assert_eq!(item_pose("south", 0).yaw, 180.0);
        assert_eq!(item_pose("east", 0).yaw, -90.0);
        assert_eq!(item_pose("west", 0).yaw, 90.0);
        // Axis.YN.rotationDegrees(t) turns t degrees about -Y: -t about +Y.
        assert_eq!(item_pose("north", 5).yaw, -5.0);
        assert_eq!(item_pose("east", 5).yaw, -95.0);
        assert_eq!(item_pose("west", -3).yaw, 93.0);
        // An unknown state property falls back to the default variant.
        assert_eq!(item_pose("not-a-direction", 0).yaw, 0.0);
    }

    #[test]
    fn a_weight_consumer_spends_its_amount_and_a_stack_consumer_its_items() {
        let rice = *ingredient("rice").expect("rice");
        // WEIGHT: default 30, so weight 0 needs 6, weight 4 needs 30.
        assert!(can_consume(&rice, 1, 6, 0));
        assert!(!can_consume(&rice, 1, 5, 0));
        assert_eq!(consume(&rice, 1, 400, 1), (1, 388), "30 * 2 / 5 = 12");
        // An amount that reaches zero or below takes the item (`amount <= 0`
        // shrinks it, exactly as `AmountItem.consume` does).
        assert_eq!(consume(&rice, 1, 12, 1), (0, 0));
        assert_eq!(consume(&rice, 1, 6, 0), (0, 0));
        // The fractional case truncates after the subtraction, as the jar:
        // cheese is 12, so weight 0 spends 2.4 and 100 becomes 97 (not 98).
        let cheese = *ingredient("cheese").expect("cheese");
        assert_eq!(consume(&cheese, 1, 100, 0), (1, 97));
        let nori = *ingredient("nori").expect("nori");
        // STACK: weight + 1 whole items.
        assert!(can_consume(&nori, 3, 0, 2));
        assert!(!can_consume(&nori, 2, 0, 2));
        assert_eq!(consume(&nori, 3, 0, 2), (0, 0));
        assert_eq!(consume(&nori, 5, 0, 1), (3, 0));
        assert!(
            !can_consume(&nori, 0, 0, 0),
            "an empty slot consumes nothing"
        );
    }

    #[test]
    fn the_roller_only_runs_when_every_slot_can_be_consumed() {
        let maki = food_type("maki").expect("maki");
        let nori = "sushigocrafting:nori_sheets";
        let rice = "sushigocrafting:cooked_rice";
        let salmon = "sushigocrafting:salmon_fillet";
        let weights = [0, 0, 0, 0, 0, 0];
        let full = [Some((nori, 1, 0)), Some((rice, 1, 6)), Some((salmon, 1, 6))];
        assert!(all_full(maki, &full, &weights));
        // An empty slot is allowed (upstream: a slot's ingredient is empty).
        assert!(all_full(maki, &[Some((nori, 1, 0)), None], &weights));
        // A stack too small for its weight is not.
        assert!(!all_full(
            maki,
            &[Some((nori, 1, 0)), Some((rice, 1, 5)), Some((salmon, 1, 6))],
            &weights
        ));
        // ... nor is an item no option of the slot names.
        assert!(!all_full(
            maki,
            &[Some((nori, 1, 0)), Some(("minecraft:dirt", 1, 0))],
            &weights
        ));
        // A higher weight needs more.
        assert!(!all_full(
            maki,
            &[Some((rice, 1, 6)), Some((nori, 2, 0))],
            &[1, 1, 0, 0, 0, 0]
        ));
    }

    #[test]
    fn one_roller_craft_makes_the_food_and_consumes_the_slots() {
        let slots = [
            Some(("sushigocrafting:nori_sheets", 1, 0)),
            Some(("sushigocrafting:cooked_rice", 1, 400)),
            Some(("sushigocrafting:salmon_fillet", 1, 500)),
        ];
        let weights = [0, 1, 2, 0, 0, 0];
        let spices = [Some(("sushigocrafting:soy_sauce", 1, 50)), None];
        let roll = roller_craft("maki", &slots, &weights, &spices, 20_261_105)
            .expect("a maki with salmon");
        assert_eq!(roll.food, "sushigocrafting:salmon_maki");
        // Random seeded with 20261105 + "maki".hashCode(): 1, 4, 1, then minus
        // the weights 0, 1, 2.
        assert_eq!(roll.weights, [1, 3, -1]);
        assert_eq!(roll.slots[0], None, "the nori item is gone");
        assert_eq!(
            roll.slots[1],
            Some(("sushigocrafting:cooked_rice".to_owned(), 1, 388))
        );
        assert_eq!(
            roll.slots[2],
            Some(("sushigocrafting:salmon_fillet".to_owned(), 1, 482))
        );
        assert_eq!(roll.spices, [Some("soy_sauce"), None]);
        // No salmon in the maki's third slot and nothing there: no food.
        assert_eq!(roller_craft("maki", &slots[..1], &weights, &[], 0), None);
        // The same seed rolls the same weights again (upstream makes a fresh
        // Random per craft).
        let again = roller_craft("maki", &slots, &weights, &[], 20_261_105).expect("again");
        assert_eq!(again.weights, [1, 3, -1]);
    }

    #[test]
    fn the_roller_readout_names_the_type_the_weights_and_the_next_food() {
        let slots = [
            Some(("sushigocrafting:nori_sheets", 1, 0)),
            Some(("sushigocrafting:cooked_rice", 1, 400)),
        ];
        let line = roller_summary(
            [205, 101, 16],
            "maki",
            &slots,
            &[2, 0, 0, 0, 0, 0],
            3,
            &[None, Some(("sushigocrafting:wasabi_paste", 20))],
            Some("sushigocrafting:salmon_maki"),
        );
        assert!(
            line.starts_with("sushigocrafting:roller at 205 101 16:"),
            "{line}"
        );
        assert!(line.contains("type=maki"), "{line}");
        assert!(line.contains("progress=3"), "{line}");
        assert!(line.contains("weights=2,0,0,0,0,0"), "{line}");
        assert!(
            line.contains("0:sushigocrafting:nori_sheets x1=0"),
            "{line}"
        );
        assert!(
            line.contains("1:sushigocrafting:cooked_rice x1=400"),
            "{line}"
        );
        assert!(line.contains("1:sushigocrafting:wasabi_paste=20"), "{line}");
        assert!(line.ends_with("next=sushigocrafting:salmon_maki"), "{line}");
        let empty = roller_summary([0, 0, 0], "maki", &[], &[], 0, &[], None);
        assert!(empty.contains("slots=none"), "{empty}");
        assert!(empty.ends_with("next=none"), "{empty}");
    }

    /// `RollerTile.onClick` and `RollerWeightSelectorButtonComponent`: the
    /// discovery map is keyed by the selected type and the slot index.
    #[test]
    fn the_discovery_key_is_the_type_and_the_slot() {
        assert_eq!(discovery_key("maki", 0), "maki-0");
        assert_eq!(discovery_key("nigiri", 3), "nigiri-3");
    }

    /// `RollerTile.onClick`: a rolled value of 0 on a non-empty ingredient is a
    /// perfect weight, discovered once per (type, slot) and only the first time.
    #[test]
    fn a_perfect_roll_is_discovered_once_per_type_and_slot() {
        use std::collections::BTreeMap;
        let slots = [
            Some(("sushigocrafting:nori_sheets", 1, 0)),
            Some(("sushigocrafting:cooked_rice", 1, 400)),
            Some(("sushigocrafting:salmon_fillet", 1, 500)),
        ];
        let weights = [1, 4, 1, 0, 0, 0];
        let perfect = [0, 0, 0];
        assert_eq!(
            new_discoveries("maki", &slots, &weights, &perfect, &BTreeMap::new()),
            [
                ("maki-0".to_owned(), 1),
                ("maki-1".to_owned(), 4),
                ("maki-2".to_owned(), 1)
            ]
        );
        // One key already known: only the others are new.
        let mut known = BTreeMap::new();
        known.insert("maki-1".to_owned(), 4);
        assert_eq!(
            new_discoveries("maki", &slots, &weights, &perfect, &known),
            [("maki-0".to_owned(), 1), ("maki-2".to_owned(), 1)]
        );
        // A non-perfect value discovers nothing.
        let non_perfect = new_discoveries("maki", &slots, &weights, &[1, 4, 1], &BTreeMap::new());
        assert!(non_perfect.is_empty(), "{non_perfect:?}");
        // An empty slot discovers nothing even at a perfect value; the filled
        // slot beside it still does.
        let holes = [Some(("sushigocrafting:nori_sheets", 1, 0)), None];
        let in_holes = new_discoveries("maki", &holes, &weights, &[0, 0], &BTreeMap::new());
        assert_eq!(in_holes, [("maki-0".to_owned(), 1)]);
        // A slot holding something that is no ingredient discovers nothing.
        let junk = [Some(("minecraft:dirt", 1, 0))];
        let in_junk = new_discoveries("maki", &junk, &weights, &[0], &BTreeMap::new());
        assert!(in_junk.is_empty(), "{in_junk:?}");
    }

    /// `RollerWeightSelectorButtonComponent.drawForeground`: the perfect
    /// pointer is drawn per slot from the synced discovery map, keyed by the
    /// selected type and the slot; a weight 0 discovery is still a discovery.
    #[test]
    fn the_selector_reads_the_discovered_weight_of_the_selected_type() {
        use std::collections::BTreeMap;
        let mut known = BTreeMap::new();
        known.insert("maki-1".to_owned(), 4);
        known.insert("maki-2".to_owned(), 1);
        known.insert("maki-0".to_owned(), 0);
        assert_eq!(discovered_weight(&known, "maki", 0), Some(0));
        assert_eq!(discovered_weight(&known, "maki", 1), Some(4));
        assert_eq!(discovered_weight(&known, "maki", 2), Some(1));
        // A slot never discovered draws nothing.
        assert_eq!(discovered_weight(&known, "maki", 3), None);
        // Another type's discoveries are not drawn on this type's selector.
        assert_eq!(discovered_weight(&known, "nigiri", 1), None);
        assert_eq!(discovered_weight(&BTreeMap::new(), "maki", 1), None);
    }

    /// The pose `RollerRenderer.render` starts from: each facing's corner and
    /// turn, at the renderer's 0.03 height.
    #[test]
    fn the_roller_pose_is_upstreams_facing_translate_and_turn() {
        let north = roller_pose("north");
        assert_eq!(north.at, [0.0, 0.03, 0.0]);
        assert_eq!(north.yaw, 0.0);
        // South moves to the far corner and turns 180.
        let south = roller_pose("south");
        assert_eq!(south.at, [1.0, 0.03, 1.0]);
        assert_eq!(south.yaw, 180.0);
        // East is Axis.YN 90: -90 about +Y.
        let east = roller_pose("east");
        assert_eq!(east.at, [1.0, 0.03, 0.0]);
        assert_eq!(east.yaw, -90.0);
        let west = roller_pose("west");
        assert_eq!(west.at, [0.0, 0.03, 1.0]);
        assert_eq!(west.yaw, 90.0);
        // A block without the property (or a new value) renders as north.
        assert_eq!(roller_pose("up"), north);
    }

    /// The renderer of each ingredient, from `client/FoodRenderers.java`: its
    /// shape, thickness/height and colour (0xRRGGBB).
    #[test]
    fn the_roller_shapes_are_the_jars_food_renderers() {
        use RollerShape::{Cube, Flat, Stack};
        assert_eq!(
            roller_shape("rice"),
            Some(Flat {
                height: 0.01,
                color: 0xE6EDE8
            })
        );
        assert_eq!(
            roller_shape("nori"),
            Some(Flat {
                height: 0.005,
                color: 0x131C0D
            })
        );
        let cubes = [
            ("tuna", 0xA8272F),
            ("salmon", 0xFF753B),
            ("avocado", 0xA0B34F),
            ("cucumber", 0xE3F1C7),
            ("crab", 0xD6222B),
            ("wakame", 0x527F1D),
            ("tobiko", 0xB3121A),
            ("cheese", 0xEDD07D),
            ("shrimp", 0xC85B59),
            ("chicken", 0xFF9501),
        ];
        for (name, color) in cubes {
            let want = Some(Cube {
                thickness: 0.01,
                color,
            });
            assert_eq!(roller_shape(name), want, "{name}");
        }
        match roller_shape("soy_sauce") {
            Some(Stack {
                at,
                rotation_y,
                rotation_z,
            }) => {
                assert_eq!(at, [0.92, 0.0, 0.15]);
                assert_eq!(rotation_y, -20.0);
                assert_eq!(rotation_z, 0.0);
            }
            other => panic!("soy sauce is not a stack: {other:?}"),
        }
        match roller_shape("wasabi") {
            Some(Stack {
                at,
                rotation_y,
                rotation_z,
            }) => {
                assert_eq!(at, [0.035, -0.02, 0.2]);
                assert_eq!(rotation_y, 20.0);
                assert_eq!(rotation_z, -90.0);
            }
            other => panic!("wasabi is not a stack: {other:?}"),
        }
        // No renderer: the empty row, sesame, and a name no row declares.
        assert_eq!(roller_shape("sesame"), None);
        assert_eq!(roller_shape(EMPTY_INGREDIENT), None);
        assert_eq!(roller_shape("nope"), None);
    }

    /// The draw plan: spice slots first, then the ingredient slots, each shape
    /// drawn at the cursor and advancing it by its offset.
    #[test]
    fn the_roller_draw_plan_orders_the_slots_and_advances_the_cursor() {
        fn near(actual: f32, expected: f32) {
            assert!(
                (actual - expected).abs() < 1e-4,
                "{actual} is not {expected}"
            );
        }
        let none: [Option<&str>; 2] = [None, None];
        let empty: [Option<&str>; 6] = [None; 6];

        // Rice in slot 0 at weight 0: the jar's flat sheet, 0.01 of a block.
        let slots = [Some("rice"), None, None, None, None, None];
        let plan = roller_draw_plan(&none, &slots, &[0; 6]);
        assert_eq!(plan.len(), 1);
        match plan[0] {
            RollerOp::Box { from, to, tint } => {
                near(from[0], 2.4);
                near(from[1], 0.0);
                near(from[2], 1.28);
                near(to[0], 13.6);
                near(to[1], 0.16);
                near(to[2], 14.72);
                assert_eq!(tint, 0xE6EDE8);
            }
            other => panic!("expected the flat sheet, got {other:?}"),
        }

        // Weight 4 triples a flat sheet's height ((4 / 2) * h + h).
        let plan = roller_draw_plan(&none, &slots, &[4, 0, 0, 0, 0, 0]);
        match plan[0] {
            RollerOp::Box { to, .. } => near(to[1], 0.48),
            other => panic!("expected the flat sheet, got {other:?}"),
        }

        // Rice then tuna: the cube starts where the sheet left the cursor
        // (y 0.16) and its own box is 0.16 tall, 0.32 long in z.
        let slots = [Some("rice"), Some("tuna"), None, None, None, None];
        let plan = roller_draw_plan(&none, &slots, &[0; 6]);
        assert_eq!(plan.len(), 2);
        match plan[1] {
            RollerOp::Box { from, to, tint } => {
                near(from[1], 0.16);
                near(from[2], 8.0);
                near(to[1], 0.32);
                near(to[2], 8.32);
                assert_eq!(tint, 0xA8272F);
            }
            other => panic!("expected the cube, got {other:?}"),
        }

        // Sesame has no renderer: nothing is drawn and the cursor stays.
        let slots = [Some("sesame"), Some("rice"), None, None, None, None];
        let plan = roller_draw_plan(&none, &slots, &[0; 6]);
        assert_eq!(plan.len(), 1);
        match plan[0] {
            RollerOp::Box { from, .. } => near(from[1], 0.0),
            other => panic!("expected the flat sheet, got {other:?}"),
        }

        // The spices come first and draw their items.
        let spices = [Some("soy_sauce"), Some("wasabi")];
        let plan = roller_draw_plan(&spices, &empty, &[0; 6]);
        assert_eq!(plan.len(), 2);
        match plan[0] {
            RollerOp::Item {
                item,
                at,
                rotation_y,
                rotation_z,
            } => {
                assert_eq!(item, "sushigocrafting:soy_sauce");
                assert_eq!(at, [0.92, 0.0, 0.15]);
                assert_eq!(rotation_y, -20.0);
                assert_eq!(rotation_z, 0.0);
            }
            other => panic!("expected the soy sauce item, got {other:?}"),
        }
        match plan[1] {
            RollerOp::Item {
                item,
                at,
                rotation_y,
                rotation_z,
            } => {
                assert_eq!(item, "sushigocrafting:wasabi_paste");
                assert_eq!(at, [0.035, -0.02, 0.2]);
                assert_eq!(rotation_y, 20.0);
                assert_eq!(rotation_z, -90.0);
            }
            other => panic!("expected the wasabi item, got {other:?}"),
        }

        // Nothing in, nothing drawn.
        assert_eq!(roller_draw_plan(&none, &empty, &[0; 6]), Vec::new());
    }

    /// The jar's `FoodIngredient` rows: name, hunger, saturation and effect,
    /// transcribed from `api/impl/FoodIngredient.java`.
    #[test]
    fn the_eating_table_is_the_jars_ingredient_rows() {
        use IngredientEffect::{Add, Modify};
        let rows: [(&str, i32, i32, Option<IngredientEffect>); 16] = [
            ("empty", 0, 0, None),
            (
                "rice",
                0,
                2,
                Some(Modify {
                    time: 1.75,
                    level: 0,
                }),
            ),
            ("nori", 1, 1, None),
            (
                "tuna",
                3,
                1,
                Some(Add {
                    effect: "sushigocrafting:acquired_taste",
                    seconds: 30,
                    level: 0,
                }),
            ),
            (
                "salmon",
                3,
                1,
                Some(Add {
                    effect: "sushigocrafting:small_bites",
                    seconds: 30,
                    level: 0,
                }),
            ),
            (
                "avocado",
                2,
                2,
                Some(Modify {
                    time: 1.20,
                    level: 1,
                }),
            ),
            (
                "cucumber",
                2,
                2,
                Some(Modify {
                    time: 1.25,
                    level: 0,
                }),
            ),
            (
                "sesame",
                1,
                1,
                Some(Modify {
                    time: 2.0,
                    level: 0,
                }),
            ),
            (
                "crab",
                2,
                1,
                Some(Add {
                    effect: "minecraft:speed",
                    seconds: 3,
                    level: 0,
                }),
            ),
            ("wakame", 0, 1, None),
            (
                "tobiko",
                1,
                2,
                Some(Modify {
                    time: 1.50,
                    level: 0,
                }),
            ),
            (
                "cheese",
                1,
                2,
                Some(Add {
                    effect: "minecraft:saturation",
                    seconds: 15,
                    level: 0,
                }),
            ),
            (
                "shrimp",
                2,
                1,
                Some(Add {
                    effect: "sushigocrafting:steady_hands",
                    seconds: 60,
                    level: 0,
                }),
            ),
            (
                "chicken",
                2,
                1,
                Some(Add {
                    effect: "minecraft:slow_falling",
                    seconds: 10,
                    level: 0,
                }),
            ),
            (
                "soy_sauce",
                0,
                0,
                Some(Modify {
                    time: 1.0,
                    level: 1,
                }),
            ),
            (
                "wasabi",
                0,
                0,
                Some(Add {
                    effect: "minecraft:fire_resistance",
                    seconds: 10,
                    level: 0,
                }),
            ),
        ];
        for (name, hunger, saturation, effect) in rows {
            let row = ingredient(name).unwrap_or_else(|| panic!("no row {name}"));
            assert_eq!(row.hunger, hunger, "{name} hunger");
            assert_eq!(row.saturation, saturation, "{name} saturation");
            assert_eq!(row.effect, effect, "{name} effect");
        }
    }

    /// `FoodItem.getModifierFrom`: the four measured cases, each from the jar's
    /// if-chain over the summed weights.
    #[test]
    fn the_weights_modifier_is_the_jars_four_cases() {
        use IngredientEffect::Modify;
        assert_eq!(
            weight_modifier(0, 0),
            Modify {
                time: 2.0,
                level: 1
            }
        );
        assert_eq!(
            weight_modifier(2, 2),
            Modify {
                time: 1.2,
                level: 0
            }
        );
        assert_eq!(
            weight_modifier(-1, 1),
            Modify {
                time: 1.2,
                level: 0
            }
        );
        // |negative| < positive
        assert_eq!(
            weight_modifier(-1, 4),
            Modify {
                time: 0.8,
                level: 0
            }
        );
        // |negative| > positive
        assert_eq!(
            weight_modifier(-3, 1),
            Modify {
                time: 0.8,
                level: 0
            }
        );
        assert_eq!(weight_sums(&[1, 3, -1]), (-1, 4));
        assert_eq!(weight_sums(&[]), (0, 0));
    }

    /// `FoodItem.getFoodModifierValue`: 1.25 balanced to zero, 0.9 evenly
    /// balanced, 0.8 otherwise.
    #[test]
    fn the_food_modifier_is_the_jars_value() {
        assert_eq!(food_modifier(0, 0), 1.25);
        assert_eq!(food_modifier(2, 2), 0.9);
        assert_eq!(food_modifier(-2, 2), 0.9);
        assert_eq!(food_modifier(-1, 4), 0.8);
        assert_eq!(food_modifier(-3, 1), 0.8);
    }

    /// A salmon maki at weights 1,3,-1 and no spice: hunger (1+0+3)*0.8 = 3.2,
    /// saturation (1+2+1)*0.8/(3+2) = 0.64, and the salmon's 30 s effect scaled
    /// by rice (x1.75) then the weights (x0.8) = 840 ticks.
    #[test]
    fn a_salmon_maki_computes_the_jars_hunger_saturation_and_effects() {
        let info = food_info(&["nori", "rice", "salmon"], &[1, 3, -1], &[]);
        assert!((info.hunger - 3.2).abs() < 1e-6, "{}", info.hunger);
        assert!((info.saturation - 0.64).abs() < 1e-6, "{}", info.saturation);
        assert_eq!(
            info.effects,
            [FoodEffect {
                effect: "sushigocrafting:small_bites",
                duration: 840,
                amplifier: 0,
            }]
        );
        // Java's `(int) hunger` truncates: what `FoodData.eat` receives.
        assert_eq!(info.hunger as i32, 3);
    }

    /// Every add runs before every modify (the jar sorts the stream by
    /// priority), the modifies scale the adds, and the weights' modifier runs
    /// last: a crab maki with wasabi and soy sauce at weights 0,0,0.
    #[test]
    fn the_effects_are_added_then_modified_then_weighted() {
        let info = food_info(
            &["nori", "rice", "crab"],
            &[0, 0, 0],
            &["soy_sauce", "wasabi"],
        );
        // (1+0+2)*1.25 and (1+2+1)*1.25/(3+2)
        assert!((info.hunger - 3.75).abs() < 1e-6, "{}", info.hunger);
        assert!((info.saturation - 1.0).abs() < 1e-6, "{}", info.saturation);
        // speed 60 -> rice x1.75 = 105 -> soy +1 = 105 -> weights x2, +1 = 210, amp 2.
        // fire resistance 200 -> 350 -> 350 -> 700, amp 2 (the spices add too).
        assert_eq!(
            info.effects,
            [
                FoodEffect {
                    effect: "minecraft:speed",
                    duration: 210,
                    amplifier: 2,
                },
                FoodEffect {
                    effect: "minecraft:fire_resistance",
                    duration: 700,
                    amplifier: 2,
                },
            ]
        );
    }

    /// A modify with nothing to modify leaves the list empty.
    #[test]
    fn a_modifier_without_effects_makes_none() {
        let info = food_info(&["nori", "avocado"], &[0, 0], &[]);
        assert!(info.effects.is_empty(), "{:?}", info.effects);
    }

    /// Acquired Taste scales the eaten food by Java's `(amplifier + 1) / 10`
    /// integer division: nothing below level X, the whole value at X.
    #[test]
    fn acquired_taste_scales_by_java_integer_division() {
        assert_eq!(acquired_taste(2, 0.5, 0), (0, 0.0));
        assert_eq!(acquired_taste(2, 0.5, 4), (0, 0.0));
        assert_eq!(acquired_taste(2, 0.5, 9), (2, 0.5));
        assert_eq!(acquired_taste(2, 0.5, 19), (4, 1.0));
        // A negative amplifier (never in game) has no bonus, not a negative one.
        assert_eq!(acquired_taste(2, 0.5, -3), (0, 0.0));
    }

    /// Small Bites rolls `nextInt(9) <= amplifier + 1`: the chance grows with
    /// the level and is certain at amplifier 8.
    #[test]
    fn small_bites_rolls_against_the_amplifier() {
        assert!(small_bites_gives(0, 0));
        assert!(small_bites_gives(0, 1));
        assert!(!small_bites_gives(0, 2));
        assert!(small_bites_gives(2, 3));
        assert!(!small_bites_gives(2, 4));
        assert!(small_bites_gives(8, 8));
    }

    /// Every generated food id names its type and ingredients back.
    #[test]
    fn every_generated_food_maps_back_to_its_ingredients() {
        assert_eq!(generated_foods().len(), 34);
        let (food_type, chosen) = food_from_id("sushigocrafting:salmon_maki").expect("salmon maki");
        assert_eq!(food_type.name, "maki");
        assert_eq!(chosen, ["nori", "rice", "salmon"]);
        let (food_type, chosen) = food_from_id("sushigocrafting:onigiri").expect("onigiri");
        assert_eq!(food_type.name, "onigiri");
        assert_eq!(chosen, ["nori", "rice"]);
        for id in generated_foods() {
            let (food_type, chosen) = food_from_id(&id).unwrap_or_else(|| panic!("{id}"));
            assert_eq!(food_id(food_type, &chosen), id);
        }
        assert_eq!(food_from_id("sushigocrafting:not_a_food"), None);
    }

    /// `FoodItem.getWeightText`: the arrow of a weight's sign, red at one and
    /// dark red past it, and the perfect dot at zero.
    #[test]
    fn the_weight_marker_is_the_jars_arrow_or_perfect_glyph() {
        assert_eq!(weight_marker(-3), "▾");
        assert_eq!(weight_marker_color(-3), "dark_red");
        assert_eq!(weight_marker(-1), "▾");
        assert_eq!(weight_marker_color(-1), "red");
        assert_eq!(weight_marker(0), "･");
        assert_eq!(weight_marker_color(0), "gold");
        assert_eq!(weight_marker(1), "▴");
        assert_eq!(weight_marker_color(1), "red");
        assert_eq!(weight_marker(3), "▴");
        assert_eq!(weight_marker_color(3), "dark_red");
    }

    /// The weight markers are drawn in the font this package ships: every
    /// marker segment names it, and no other segment does.
    #[test]
    fn the_weight_marker_lines_name_the_shipped_font() {
        let name = |id: &str| id.to_owned();
        let lines = food_tooltip(
            &["nori", "rice", "salmon"],
            &[1, 0, -1],
            &[],
            false,
            false,
            &name,
        );
        let is_marker =
            |segment: &&TooltipSegment| ["▴", "▾", "･"].contains(&segment.text.as_str());
        let markers: Vec<&TooltipSegment> = lines
            .iter()
            .flat_map(|line| &line.segments)
            .filter(is_marker)
            .collect();
        assert_eq!(markers.len(), 3, "{lines:?}");
        for marker in markers {
            assert_eq!(marker.font, Some(MARKER_FONT), "{marker:?}");
        }
        for segment in lines
            .iter()
            .flat_map(|line| &line.segments)
            .filter(|segment| !is_marker(segment))
        {
            assert_eq!(segment.font, None, "{segment:?}");
        }
    }

    /// `FoodItem.getTagsFrom`: perfect at zero, weirdly balanced when the two
    /// sums even out, almost hollow when the positive side wins and
    /// overflowing when the negative side does.
    #[test]
    fn the_balance_tags_name_the_jars_four_states() {
        assert_eq!(food_tags(0, 0), [("text.sushigocrafting.perfect", "gold")]);
        let balanced = [("text.sushigocrafting.weirdly_balanced", "dark_green")];
        assert_eq!(food_tags(-5, 5), balanced);
        assert_eq!(
            food_tags(-2, 5),
            [("text.sushigocrafting.almost_hollow", "red")]
        );
        assert_eq!(
            food_tags(-5, 2),
            [("text.sushigocrafting.overflowing", "red")]
        );
    }

    /// `FoodItem.appendHoverText`: the header, one line per non-empty
    /// ingredient with its marker, one per spice, the balance tag, a blank,
    /// and the shift hint - or the effect list when shift is held, with
    /// hunger and saturation under alt.
    #[test]
    fn the_food_tooltip_is_the_jars_lines() {
        let name = |id: &str| id.rsplit(':').next().unwrap_or(id).to_owned();
        let chosen = ["nori", "rice", "salmon"];
        let plain = food_tooltip(&chosen, &[1, 3, -1], &[], false, false, &name);
        assert_eq!(plain.len(), 7, "{plain:?}");
        let header = TooltipLine::new(vec![
            TooltipSegment::translated("itemGroup.ingredients", "gray"),
            TooltipSegment::literal(": ", "gray"),
        ]);
        assert_eq!(plain[0], header);
        let nori = TooltipLine::new(vec![
            TooltipSegment::literal(" - ", "gray"),
            TooltipSegment::literal("nori_sheets", "gray"),
            TooltipSegment::literal(" ", "gray"),
            TooltipSegment::marker("▴", "red"),
        ]);
        assert_eq!(plain[1], nori);
        assert_eq!(
            plain[2].segments[3],
            TooltipSegment::marker("▴", "dark_red")
        );
        assert_eq!(plain[3].segments[3], TooltipSegment::marker("▾", "red"));
        let tag = TooltipSegment::translated("text.sushigocrafting.almost_hollow", "red");
        assert_eq!(plain[4], TooltipLine::new(vec![tag]));
        assert!(plain[5].segments.is_empty(), "{:?}", plain[5]);
        let hold = TooltipSegment::translated("text.sushigocrafting.hold", "yellow");
        assert_eq!(plain[6].segments[0], hold);

        let shifted = food_tooltip(&chosen, &[1, 3, -1], &[], true, true, &name);
        assert_eq!(shifted.len(), 10, "{shifted:?}");
        let effects = TooltipSegment::translated("text.sushigocrafting.effects", "dark_aqua");
        assert_eq!(shifted[6].segments[0], effects);
        assert_eq!(
            shifted[7].segments.last(),
            Some(&TooltipSegment::literal("3", "white"))
        );
        assert_eq!(
            shifted[8].segments.last(),
            Some(&TooltipSegment::literal("0.64", "white"))
        );
        let small_bites = TooltipSegment::translated("effect.sushigocrafting.small_bites", "gold");
        assert_eq!(shifted[9].segments[1], small_bites);

        // An empty slot is not listed (upstream's `!isEmpty()`), but it still
        // counts in Info's divisor: california's five listed ingredients plus
        // the tag, the blank and the hold line.
        let california = [
            "nori",
            "rice",
            "crab",
            "avocado",
            EMPTY_INGREDIENT,
            "tobiko",
        ];
        let flat = [0; 6];
        let skipped = food_tooltip(&california, &flat, &[], false, false, &name);
        assert_eq!(skipped.len(), 9, "{skipped:?}");
    }

    /// A ripe avocado leaf is harvested by hand into one avocado and goes back
    /// to stage 1; a young one gives nothing (`AvocadoLeavesBlock.useItemOn`).
    #[test]
    fn only_a_ripe_avocado_leaf_is_harvested() {
        assert_eq!(avocado_harvest(2), Some(1));
        assert_eq!(avocado_harvest(1), None);
        assert_eq!(avocado_harvest(0), None);
    }

    /// Stage 1 ripens on one random tick in three, and only stage 1 does:
    /// stage 0 never ripens upstream, stage 2 is already ripe
    /// (`AvocadoLeavesBlock.randomTick`).
    #[test]
    fn stage_one_avocado_leaves_ripen_on_a_third_of_ticks() {
        assert_eq!(avocado_ripens(1, 0), Some(2));
        assert_eq!(avocado_ripens(1, 1), None);
        assert_eq!(avocado_ripens(1, 2), None);
        assert_eq!(avocado_ripens(1, 3), Some(2));
        assert_eq!(avocado_ripens(0, 0), None);
        assert_eq!(avocado_ripens(2, 0), None);
    }

    /// The avocado sapling grows the jar's avocado tree; no other block is
    /// replaced (the sapling's `TreeGrower` names it).
    #[test]
    fn the_avocado_sapling_grows_the_avocado_tree() {
        assert_eq!(
            avocado_growth_feature("sushigocrafting:avocado_sapling"),
            Some("sushigocrafting:avocado_tree")
        );
        assert_eq!(avocado_growth_feature("minecraft:oak_sapling"), None);
        assert_eq!(
            avocado_growth_feature("sushigocrafting:avocado_leaves"),
            None
        );
    }

    /// The leaves' own bone meal (`AvocadoLeavesBlock` implements
    /// `BonemealableBlock`): a stage-0 leaf is not a target, only stage 1
    /// grows, and a successful meal makes the leaf ripe.
    #[test]
    fn the_avocado_leaves_take_the_meal_from_stage_one_and_grow_to_ripe() {
        assert!(!avocado_takes_bonemeal(0), "a stage-0 leaf is not a target");
        assert!(avocado_takes_bonemeal(1));
        assert!(avocado_takes_bonemeal(2), "a ripe leaf is still a target");
        assert!(!avocado_bonemeal_succeeds(0));
        assert!(avocado_bonemeal_succeeds(1), "only stage 1 grows");
        assert!(!avocado_bonemeal_succeeds(2), "already ripe");
        assert_eq!(avocado_bonemeal_next(0), None);
        assert_eq!(avocado_bonemeal_next(1), Some(AVOCADO_RIPE));
        assert_eq!(avocado_bonemeal_next(2), None);
    }

    /// A gauge fills in proportion and never past its length: the floor of
    /// `amount * length / capacity`, clamped to the capacity.
    #[test]
    fn a_gauge_fills_in_proportion_and_never_past_its_length() {
        assert_eq!(gauge_fill(0, 2_000, 50), 0);
        assert_eq!(gauge_fill(1_000, 2_000, 50), 25);
        assert_eq!(gauge_fill(999, 2_000, 50), 24, "the floor of 24.975");
        assert_eq!(gauge_fill(2_000, 2_000, 50), 50);
        assert_eq!(gauge_fill(9_999, 2_000, 50), 50, "clamped to the capacity");
        assert_eq!(gauge_fill(1_000, 8_000, 44), 5);
        assert_eq!(gauge_fill(500, 0, 50), 0, "no capacity, no fill");
    }

    /// The gauge's fill is the framed box's inner bottom rows, so the drawn
    /// rectangle is exactly what the amount says.
    #[test]
    fn the_gauge_rect_is_the_inner_boxes_bottom_rows() {
        let outer = [59.0, 46.0, 12.0, 24.0];
        assert_eq!(gauge_inner(outer), [60.0, 47.0, 10.0, 22.0]);
        assert_eq!(gauge_rect(outer, 0, 2_000), [60.0, 69.0, 10.0, 0.0]);
        assert_eq!(gauge_rect(outer, 1_000, 2_000), [60.0, 58.0, 10.0, 11.0]);
        assert_eq!(gauge_rect(outer, 2_000, 2_000), [60.0, 47.0, 10.0, 22.0]);
    }

    /// The progress arrow fills left to right and clamps at its width.
    #[test]
    fn the_arrow_rect_fills_left_to_right() {
        let outer = [93.0, 48.0, 22.0, 16.0];
        assert_eq!(arrow_rect(outer, 0, 100), [94.0, 49.0, 0.0, 14.0]);
        assert_eq!(arrow_rect(outer, 50, 100), [94.0, 49.0, 10.0, 14.0]);
        assert_eq!(arrow_rect(outer, 100, 100), [94.0, 49.0, 20.0, 14.0]);
        assert_eq!(
            arrow_rect(outer, 150, 100),
            [94.0, 49.0, 20.0, 14.0],
            "clamped to the width"
        );
    }

    /// The fluid ordinal is what a data slot can carry, and the tint names the
    /// fluids this package's tanks hold.
    #[test]
    fn the_fluid_ordinal_and_tint_name_the_tanks_this_package_ships() {
        assert_eq!(fluid_ordinal(None), FLUID_NONE);
        assert_eq!(fluid_ordinal(Some("minecraft:water")), FLUID_WATER);
        assert_eq!(fluid_ordinal(Some("minecraft:milk")), FLUID_MILK);
        assert_eq!(fluid_ordinal(Some("minecraft:lava")), FLUID_LAVA);
        assert_eq!(fluid_ordinal(Some("mymod:oil")), FLUID_OTHER);
        assert_eq!(fluid_tint(FLUID_WATER), 0xFF3F76E4);
        assert_ne!(fluid_tint(FLUID_NONE), fluid_tint(FLUID_WATER));
    }

    /// The gauge's data slots carry the bar, its total and the tank.
    #[test]
    fn the_gauge_data_carries_the_bar_and_the_tank() {
        assert_eq!(gauge_data(0, 100, None), [0, 100, 0, FLUID_NONE]);
        assert_eq!(
            gauge_data(40, 100, Some(("minecraft:water", 1_234))),
            [40, 100, 1_234, FLUID_WATER]
        );
        assert_eq!(
            gauge_data(100, 100, Some(("minecraft:milk", 2_000))),
            [100, 100, 2_000, FLUID_MILK]
        );
    }

    /// The flame is the inner box's bottom rows of the burn over one coal's
    /// 1,600 ticks: half a coal is half the column, and it clamps at full.
    #[test]
    fn the_flame_rect_is_the_inner_boxes_bottom_rows_of_the_burn() {
        let outer = COOKER_FLAME;
        assert_eq!(outer, [90.0, 69.0, 12.0, 14.0]);
        assert_eq!(gauge_inner(outer), [91.0, 70.0, 10.0, 12.0]);
        assert_eq!(
            flame_rect(outer, 0),
            [91.0, 82.0, 10.0, 0.0],
            "no burn, nothing drawn"
        );
        assert_eq!(
            flame_rect(outer, 800),
            [91.0, 76.0, 10.0, 6.0],
            "half a coal"
        );
        assert_eq!(
            flame_rect(outer, 100),
            [91.0, 82.0, 10.0, 0.0],
            "the floor of 0.75"
        );
        assert_eq!(
            flame_rect(outer, 1_600),
            [91.0, 70.0, 10.0, 12.0],
            "a whole coal"
        );
        assert_eq!(
            flame_rect(outer, 20_000),
            [91.0, 70.0, 10.0, 12.0],
            "clamped to full"
        );
    }

    /// The cooker's data carries the burn as its fifth slot, past the four the
    /// gauge reads.
    #[test]
    fn the_cooker_data_carries_the_burn_as_its_fifth_slot() {
        assert_eq!(cooker_data(0, 100, None, 0), [0, 100, 0, FLUID_NONE, 0]);
        assert_eq!(
            cooker_data(40, 100, Some(("minecraft:water", 1_234)), 800),
            [40, 100, 1_234, FLUID_WATER, 800]
        );
        assert_eq!(
            cooker_data(0, 100, None, 40_000),
            [0, 100, 0, FLUID_NONE, 32_767],
            "clamped to a signed 16-bit slot"
        );
    }

    // -----------------------------------------------------------------------
    // The crops' compiled halves
    // -----------------------------------------------------------------------

    /// `WaterCropBlock.getStateForPlacement` accepts one fluid: water at
    /// `getAmount() == 8` (a full source or falling column); everything else
    /// is vanilla's `null`.
    #[test]
    fn the_rice_crop_plants_only_in_full_water() {
        assert!(rice_plants_in(true, 8), "a water source");
        assert!(!rice_plants_in(true, 7), "flowing water is not amount 8");
        assert!(!rice_plants_in(false, 8), "lava is not water");
        assert!(!rice_plants_in(false, 0), "air");
    }

    /// The rice crop's ground predicate is `Blocks.DIRT`, not the other
    /// crops' farmland.
    #[test]
    fn the_rice_crop_stands_on_dirt_only() {
        assert!(rice_may_stand_on("minecraft:dirt"));
        assert!(
            !rice_may_stand_on("minecraft:farmland"),
            "the other crops' ground"
        );
        assert!(!rice_may_stand_on("minecraft:stone"));
        assert!(!rice_may_stand_on("minecraft:grass_block"));
    }

    /// The rice seeds plant only into a full water source over dirt. Farmland -
    /// which the beetroots template alone accepts - is refused, which is the
    /// refused-click seed loss: the click plants nothing and the seed is kept.
    #[test]
    fn the_rice_seeds_plant_only_into_water_over_dirt() {
        assert!(rice_seed_plants(true, 8, "minecraft:dirt"));
        assert!(
            !rice_seed_plants(true, 8, "minecraft:farmland"),
            "the template's farmland is not the jar's ground"
        );
        assert!(!rice_seed_plants(false, 0, "minecraft:dirt"), "no water");
        assert!(
            !rice_seed_plants(true, 7, "minecraft:dirt"),
            "flowing water is not a source"
        );
        assert!(!rice_seed_plants(true, 8, "minecraft:stone"));
        assert!(!rice_seed_plants(false, 8, "minecraft:farmland"));
    }

    /// `CustomCropBlock.getBonemealAgeIncrease` is vanilla's 2..5 draw divided
    /// by 3: each legal draw gives at most one age, never the template's jump.
    #[test]
    fn one_bone_meal_raises_a_crop_by_at_most_one_age() {
        assert_eq!(bonemeal_age_increase(2), 0, "2 / 3");
        assert_eq!(bonemeal_age_increase(3), 1, "3 / 3");
        assert_eq!(bonemeal_age_increase(4), 1, "4 / 3");
        assert_eq!(bonemeal_age_increase(5), 1, "5 / 3");
        for draw in 2..=5 {
            assert!(
                bonemeal_age_increase(draw) < draw,
                "the template's raw {draw} is divided"
            );
        }
    }

    /// The jar's `performBonemeal` caps at `getMaxAge`, and a ripe crop is not
    /// a valid target.
    #[test]
    fn the_bonemeal_age_saturates_at_three() {
        assert_eq!(bonemeal_age(0, 2), 0, "a 2 draw gives no age");
        assert_eq!(bonemeal_age(0, 5), 1, "a 5 draw gives one age");
        assert_eq!(bonemeal_age(2, 5), 3, "the cap");
        assert_eq!(bonemeal_age(3, 5), 3, "already ripe");
        for age in 0..=CROP_MAX_AGE {
            for draw in 2..=5 {
                assert!(bonemeal_age(age, draw) <= CROP_MAX_AGE);
            }
        }
        assert!(crop_takes_bonemeal(0) && crop_takes_bonemeal(2));
        assert!(!crop_takes_bonemeal(3), "a ripe crop refuses the meal");
    }

    // -----------------------------------------------------------------------
    // The fish
    // -----------------------------------------------------------------------

    /// `WaterAnimal.handleAirSupply`: in water the air is full at once,
    /// whatever it was; out of it one is lost each tick, and at -20 or less
    /// it is set to 0 and the tick hurts.
    #[test]
    fn fish_air_runs_down_out_of_water_and_refills_in_it() {
        assert_eq!(fish_air(300, false), (299, false));
        assert_eq!(fish_air(1, false), (0, false), "not yet");
        assert_eq!(fish_air(0, false), (-1, false));
        assert_eq!(
            fish_air(-19, false),
            (0, true),
            "at -20 it resets and hurts"
        );
        assert_eq!(fish_air(-20, false), (0, true), "and never below");
        assert_eq!(
            fish_air(5, true),
            (FISH_MAX_AIR, false),
            "a water animal fills at once"
        );
        assert_eq!(fish_air(-19, true), (FISH_MAX_AIR, false));
    }

    /// The exact drying timeline out of water: 300 air + 20 below zero to the
    /// first 2 damage, 20 more to the second, and 3 health is gone by the
    /// second hit.
    #[test]
    fn a_fish_dies_after_its_second_drying_hit_at_340_ticks() {
        let (mut air, mut health, mut ticks) = (FISH_MAX_AIR, FISH_MAX_HEALTH, 0u32);
        let mut hits = 0u32;
        while health > 0.0 {
            ticks += 1;
            let (next, hurts) = fish_air(air, false);
            air = next;
            if hurts {
                hits += 1;
                health -= FISH_DROWN_DAMAGE;
            }
            assert!(ticks < 1_000, "it never died");
        }
        assert_eq!(hits, 2, "3 health over 2 damage a hit");
        assert_eq!(ticks, 340, "320 to the first hit, 20 to the second");
        assert!(health < 0.0, "the last hit overkills: {health}");
    }

    /// The jar's entity loot tables: a shrimp always one shrimp; a tuna one raw
    /// tuna, and one bone meal under the 5 % chance (the boundary is exclusive).
    #[test]
    fn the_jar_loot_tables_are_one_shrimp_and_one_raw_tuna_with_a_bone_meal_chance() {
        assert_eq!(fish_drops(Fish::Shrimp, 0.0), vec![(SHRIMP_DROP, 1)]);
        assert_eq!(fish_drops(Fish::Shrimp, 0.99), vec![(SHRIMP_DROP, 1)]);
        assert_eq!(
            fish_drops(Fish::Tuna, 0.0),
            vec![(TUNA_DROP, 1), (TUNA_BONUS_DROP, 1)]
        );
        assert_eq!(
            fish_drops(Fish::Tuna, 0.049),
            vec![(TUNA_DROP, 1), (TUNA_BONUS_DROP, 1)]
        );
        assert_eq!(fish_drops(Fish::Tuna, 0.05), vec![(TUNA_DROP, 1)]);
        assert_eq!(fish_drops(Fish::Tuna, 1.0), vec![(TUNA_DROP, 1)]);
        assert_eq!(Fish::of("sushigocrafting:shrimp"), Some(Fish::Shrimp));
        assert_eq!(Fish::of("sushigocrafting:tuna"), Some(Fish::Tuna));
        assert_eq!(Fish::of("minecraft:cod"), None);
        assert_eq!(Fish::Shrimp.id(), SHRIMP_DROP);
    }

    /// The swim step is a unit step of the asked speed toward the target, and
    /// the whole remaining distance when that is shorter.
    #[test]
    fn the_swim_step_moves_toward_the_target_and_stops_there() {
        let from = [0.0, 0.0, 0.0];
        let step = swim_velocity(from, [3.0, 0.0, 4.0], 0.02);
        assert!((step[0] - 0.012).abs() < 1e-9, "{step:?}");
        assert!((step[2] - 0.016).abs() < 1e-9, "{step:?}");
        assert!(
            ((step[0] * step[0] + step[2] * step[2]).sqrt() - 0.02).abs() < 1e-9,
            "the step's length is the speed: {step:?}"
        );
        assert_eq!(
            swim_velocity(from, [0.0, 0.0, 0.005], 0.02),
            [0.0, 0.0, 0.005],
            "inside the step it lands on the target"
        );
        assert_eq!(swim_velocity(from, from, 0.02), [0.0; 3]);
    }

    /// The wander stays inside the radius it was given, in every direction.
    #[test]
    fn the_wander_target_stays_within_its_radius() {
        let home = [10.0, 64.0, -3.0];
        for roll in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let target = wander_target(home, [roll; 3], 2.0);
            assert!((target[0] - home[0]).abs() <= 2.0);
            assert!((target[1] - home[1]).abs() <= 0.5, "a quarter vertically");
            assert!((target[2] - home[2]).abs() <= 2.0);
        }
        assert_eq!(wander_target(home, [0.0; 3], 2.0), home);
    }

    /// The flop is a bounded horizontal jitter, never a fall.
    #[test]
    fn the_flop_stays_within_its_reach_and_never_falls() {
        for (x, z) in [(-1.0, -1.0), (1.0, 1.0), (0.0, 0.5)] {
            let offset = flop_offset([x, z], 0.05);
            assert_eq!(offset[1], 0.0, "no gravity on a general row");
            assert!(offset[0].abs() <= 0.05 && offset[2].abs() <= 0.05);
        }
        assert_eq!(flop_offset([0.0, 0.0], 0.05), [0.0; 3]);
    }

    /// The jar's two buckets and the two spawn eggs are the fish's items, and
    /// no other item carries a fish (the vanilla cod bucket included).
    #[test]
    fn the_fish_items_are_the_jars_buckets_and_the_eggs() {
        assert_eq!(Fish::Shrimp.bucket(), SHRIMP_BUCKET);
        assert_eq!(Fish::Tuna.bucket(), TUNA_BUCKET);
        assert_eq!(Fish::Shrimp.spawn_egg(), SHRIMP_SPAWN_EGG);
        assert_eq!(Fish::Tuna.spawn_egg(), TUNA_SPAWN_EGG);
        assert_eq!(bucket_fish(SHRIMP_BUCKET), Some(Fish::Shrimp));
        assert_eq!(bucket_fish(TUNA_BUCKET), Some(Fish::Tuna));
        assert_eq!(spawn_egg_fish(SHRIMP_SPAWN_EGG), Some(Fish::Shrimp));
        assert_eq!(spawn_egg_fish(TUNA_SPAWN_EGG), Some(Fish::Tuna));
        assert_eq!(bucket_fish("minecraft:cod_bucket"), None);
        assert_eq!(bucket_fish(SHRIMP_SPAWN_EGG), None);
        assert_eq!(spawn_egg_fish(SHRIMP_BUCKET), None);
        assert_eq!(spawn_egg_fish("minecraft:cod_spawn_egg"), None);
    }

    /// A bucket pours into a water source and nothing else: a flowing water
    /// block, lava or an unreadable fluid is refused.
    #[test]
    fn a_bucket_pours_only_into_a_water_source() {
        assert!(bucket_pours_into(Some(("minecraft:water", 8))));
        assert!(!bucket_pours_into(Some(("minecraft:water", 7))));
        assert!(!bucket_pours_into(Some(("minecraft:lava", 8))));
        assert!(!bucket_pours_into(Some(("minecraft:flowing_water", 8))));
        assert!(!bucket_pours_into(None));
    }

    /// The egg goes beside the clicked face and only into a block the fish row
    /// can take.
    #[test]
    fn the_egg_spawns_beside_the_clicked_face_into_an_empty_block() {
        assert_eq!(egg_spawn_pos([10, 64, -3], [0, 1, 0]), [10, 65, -3]);
        assert_eq!(egg_spawn_pos([10, 64, -3], [0, 0, -1]), [10, 64, -4]);
        assert_eq!(egg_spawn_pos([10, 64, -3], [-1, 0, 0]), [9, 64, -3]);
        assert!(egg_may_spawn(Some("minecraft:air")));
        assert!(egg_may_spawn(Some("minecraft:cave_air")));
        assert!(egg_may_spawn(Some("minecraft:water")));
        assert!(!egg_may_spawn(Some("minecraft:stone")));
        assert!(!egg_may_spawn(None));
    }

    // --- the jar's global loot modifiers -----------------------------------

    /// `SeedsLootModifier`'s weighted list: the weights sum to the total the
    /// draw is bounded by, and each boundary rolls its own entry while the
    /// one before the boundary rolls the previous one.
    #[test]
    fn the_seed_table_is_the_jars_and_its_picks_follow_the_weights() {
        assert_eq!(
            SEED_LOOT.iter().map(|(_, weight)| *weight).sum::<u32>(),
            SEED_LOOT_TOTAL
        );
        let cases = [
            (0, "minecraft:wheat_seeds"),
            (99, "minecraft:wheat_seeds"),
            (100, "sushigocrafting:rice_seeds"),
            (124, "sushigocrafting:rice_seeds"),
            (125, "sushigocrafting:sesame_seeds"),
            (134, "sushigocrafting:sesame_seeds"),
            (135, "sushigocrafting:wasabi_seeds"),
            (159, "sushigocrafting:wasabi_seeds"),
            (160, "sushigocrafting:soy_seeds"),
            (184, "sushigocrafting:soy_seeds"),
            (185, "sushigocrafting:cucumber_seeds"),
            (209, "sushigocrafting:cucumber_seeds"),
        ];
        for (roll, want) in cases {
            assert_eq!(seed_pick(roll), want, "roll {roll}");
        }
        assert_eq!(seed_pick(SEED_LOOT_TOTAL), "minecraft:wheat_seeds");
    }

    /// The four blocks of the jar's `grass_seeds` condition and nothing else.
    #[test]
    fn the_seed_modifier_targets_the_jars_four_grass_blocks() {
        for block in [
            "minecraft:short_grass",
            "minecraft:fern",
            "minecraft:tall_grass",
            "minecraft:large_fern",
        ] {
            assert!(seed_loot_applies(block), "{block}");
        }
        for block in [
            "minecraft:stone",
            "minecraft:sugar_cane",
            "minecraft:dead_bush",
            "sushigocrafting:rice_crop",
        ] {
            assert!(!seed_loot_applies(block), "{block}");
        }
    }

    /// The full `AmountItem` table and one `random(null, level)` roll: every
    /// entry's roll stays in its own range and under its cap, and a plain item
    /// rolls nothing.
    #[test]
    fn the_amount_table_is_the_jars_and_a_roll_stays_in_its_range() {
        assert_eq!(AMOUNT_ITEMS.len(), 12);
        assert_eq!(
            amount_item("sushigocrafting:cheese"),
            Some(Amount {
                min: 50,
                max: 250,
                max_combine: 500,
            })
        );
        assert_eq!(
            amount_item("sushigocrafting:shrimp"),
            Some(Amount {
                min: 20,
                max: 50,
                max_combine: 100,
            })
        );
        assert_eq!(amount_item("sushigocrafting:rice"), None);
        assert_eq!(amount_item("minecraft:stick"), None);
        assert_eq!(amount_roll("sushigocrafting:rice", 0), None);
        for (id, amount) in AMOUNT_ITEMS {
            for roll in [0, 1, 7, amount.max - amount.min - 1, 100_000] {
                let rolled = amount_roll(id, roll).expect("an amount item rolls");
                assert!(
                    rolled >= amount.min && rolled < amount.max,
                    "{id} roll {roll} -> {rolled} outside {}..{}",
                    amount.min,
                    amount.max
                );
                assert!(rolled <= amount.max_combine, "{id} over its cap");
            }
        }
    }

    /// A container fill's own stream: only the `AmountItem` stacks are rolled,
    /// each in its jar range and under its cap, the same seed repeats, and the
    /// second AmountItem stack of one fill continues the first's stream.
    #[test]
    fn the_container_fill_rolls_only_the_amount_items() {
        let cheese = amount_item("sushigocrafting:cheese").expect("cheese is an AmountItem");
        let stacks = [Some(cheese), None, Some(cheese)];
        let rolled = container_amounts(&stacks, 42);
        assert_eq!(rolled.len(), 3, "one roll per stack, in order");
        assert_eq!(rolled[1], None, "a plain stack is left alone");
        for value in [rolled[0], rolled[2]] {
            let value = value.expect("an AmountItem stack is rolled");
            assert!(
                value >= cheese.min && value < cheese.max && value <= cheese.max_combine,
                "cheese amount {value} outside {}..{}",
                cheese.min,
                cheese.max
            );
        }
        assert_eq!(
            container_amounts(&stacks, 42),
            rolled,
            "the same seed repeats the same rolls"
        );
        let mut varied = false;
        let mut advanced = false;
        for seed in 0..64 {
            let pair = container_amounts(&[Some(cheese), Some(cheese)], seed);
            if pair[0] != pair[1] {
                varied = true;
            }
            if pair != container_amounts(&[Some(cheese), Some(cheese)], seed + 1) {
                advanced = true;
            }
        }
        assert!(
            varied,
            "two AmountItem stacks of one fill must not always draw one value"
        );
        assert!(advanced, "another seed must give another stream");
    }

    /// The fill's own seed: the same fill repeats, and each part of the context
    /// (and the fill's ordinal) changes it.
    #[test]
    fn the_container_seed_follows_the_fill() {
        let table = "sushigocrafting:harness/amount";
        let dimension = "minecraft:the_end";
        let origin = [200.5, 101.0, 0.5];
        let base = container_loot_seed(table, dimension, origin, Some(7), 1);
        assert_eq!(
            base,
            container_loot_seed(table, dimension, origin, Some(7), 1),
            "the same fill gives the same seed"
        );
        let mut seen = std::collections::BTreeSet::new();
        for seed in [
            base,
            container_loot_seed(table, dimension, origin, Some(7), 2),
            container_loot_seed(table, dimension, origin, Some(8), 1),
            container_loot_seed(table, dimension, origin, None, 1),
            container_loot_seed(table, dimension, [200.5, 101.0, 1.5], Some(7), 1),
            container_loot_seed(table, "minecraft:overworld", origin, Some(7), 1),
            container_loot_seed(
                "minecraft:chests/simple_dungeon",
                dimension,
                origin,
                Some(7),
                1,
            ),
        ] {
            assert!(
                seen.insert(seed),
                "two different fills share the seed {seed}"
            );
        }
    }
}
