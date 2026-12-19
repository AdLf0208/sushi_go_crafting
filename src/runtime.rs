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

// ---------------------------------------------------------------------------
// The cooler box (`CoolerBoxTile`, `CombineAmountItemRecipe`)
// ---------------------------------------------------------------------------

/// The twenty input slots (`InventoryComponent("input", 44, 20, 5 * 4)`).
pub const COOLER_SLOTS: usize = 20;

/// The tick cadence: `CoolerBoxTile.serverTick` combines only when
/// `level.getGameTime() % 10 == 0`.
pub const COOLER_TICKS: u32 = 10;

/// Every `AmountItem` and its `maxCombineAmount`, from `SushiContent.Items`'s
/// `amountItem(...)` calls: the cap a combined stack never passes.
pub const MAX_COMBINE: [(&str, u32); 9] = [
    ("sushigocrafting:avocado_slices", 1_000),
    ("sushigocrafting:cucumber_slices", 400),
    ("sushigocrafting:imitation_crab", 400),
    ("sushigocrafting:salmon_fillet", 4_000),
    ("sushigocrafting:tuna_fillet", 6_000),
    ("sushigocrafting:wasabi_paste", 100),
    ("sushigocrafting:cheese", 500),
    ("sushigocrafting:soy_sauce", 100),
    ("sushigocrafting:cooked_rice", 2_000),
];

/// The `maxCombineAmount` of `item`, or `None` when it is not an `AmountItem`.
pub fn max_combine(item: &str) -> Option<u32> {
    MAX_COMBINE
        .iter()
        .find(|(id, _)| *id == item)
        .map(|(_, max)| *max)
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
        // Nine AmountItems are declared in this slice's content; the table has one row each.
        let mut ids: Vec<&str> = MAX_COMBINE.iter().map(|(id, _)| *id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), MAX_COMBINE.len(), "no duplicate ids");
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
}
