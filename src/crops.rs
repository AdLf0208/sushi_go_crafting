//! The crops' compiled halves: the rice crop's water placement and ground, and
//! every crop's bone meal.
//!
//! The jar's `WaterCropBlock` (the rice crop, `SushiContent.Blocks.RICE_CROP`)
//! is a `CropBlock` that only places where the fluid is a full water source and
//! only stands on dirt; the other four crops are plain `CustomCropBlock`s on
//! farmland, which the beetroots template already expresses. The pin's
//! `state_for_placement` and `may_place_on` hooks are the two rules' home.
//!
//! `CustomCropBlock.getBonemealAgeIncrease` is vanilla's `Mth.nextInt(2, 5)`
//! draw divided by 3, so one bone meal raises a crop by at most one age where
//! the template alone jumps by the raw draw. The pin asks a block's own
//! `is_valid_bonemeal_target`, `is_bonemeal_success` and `perform_bonemeal`
//! (a block that answers the first is grown by its own parts, not by the
//! template's), which is [`BonemealPart`].
//!
//! Every rule lives in [`crate::runtime`]; this file reads the game and calls
//! it.

use mod_api::{
    self, BlockPart, BlockState, ClientHost, Host, HostBlockStates, HostSide, InteractionResult,
    IsBonemealSuccessEvent, IsValidBonemealTargetEvent, ItemPart, LevelHost, LevelRandomHost,
    LevelRef, LevelSide, LevelWriteHost, MayPlaceOnEvent, PerformBonemealEvent, RandomSource,
    ServerHost, StateForPlacementEvent, UseOnEvent,
};

use crate::runtime::{
    bonemeal_age, crop_takes_bonemeal, rice_may_stand_on, rice_plants_in, rice_seed_plants,
};

/// The rice crop (`SushiContent.Blocks.RICE_CROP`).
pub(crate) const RICE_CROP: &str = "sushigocrafting:rice_crop";

/// Every crop block of the jar's `CustomCropBlock` family, the rice crop's
/// `WaterCropBlock` included (it extends it).
pub(crate) const CROPS: [&str; 5] = [
    RICE_CROP,
    "sushigocrafting:cucumber_crop",
    "sushigocrafting:soy_crop",
    "sushigocrafting:sesame_crop",
    "sushigocrafting:wasabi_crop",
];

/// The age property every crop has (`CustomCropBlock.AGE`).
const AGE: &str = "age";

/// `Level.setBlock` flags 2: the clients are told, as `CropBlock.performBonemeal`
/// writes the grown state.
const UPDATE_CLIENTS: i32 = 2;

/// Whether `fluid` is water, the identity the placement rule tests.
///
/// The placement hook only gets a `LevelHost`, which cannot read a fluid key's
/// id (`FluidKey::id` needs a full `Host`), so the identity is the one water's
/// own block states resolve to (the `dimstorage`/`enderio` route).
fn is_water(level: &dyn LevelHost, fluid: mod_api::FluidState) -> bool {
    if fluid.is_empty() {
        return false;
    }
    ["minecraft:water", "minecraft:water[level=1]"]
        .iter()
        .any(|id| {
            level
                .block_state_id(id)
                .and_then(|state| level.state_fluid_state(state))
                .is_some_and(|water| water.fluid == fluid.fluid)
        })
}

/// The rice crop's Part: water-only placement and dirt-only ground.
pub(crate) struct RiceCropPart;

#[mod_api::horizon_part]
impl BlockPart for RiceCropPart {
    /// `WaterCropBlock.getStateForPlacement`: the default state where the
    /// target holds water at amount 8, vanilla's `null` (refused, the stack
    /// kept) everywhere else.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        if rice_plants_in(is_water(level, event.fluid), event.fluid.amount) {
            Some(Some(event.state))
        } else {
            Some(None)
        }
    }

    /// `CustomCropBlock.mayPlaceOn` for the rice crop: `Blocks.DIRT`, not the
    /// other crops' farmland.
    fn may_place_on(&self, level: &dyn LevelHost, event: &mut MayPlaceOnEvent) -> Option<bool> {
        let ground = level.state_block(event.ground)?;
        Some(rice_may_stand_on(ground))
    }
}

/// The rice seeds' item Part: the jar's placement rules answered where the
/// client's dry-run prediction can see them.
pub(crate) struct RiceSeedPart;

#[mod_api::horizon_part]
impl ItemPart for RiceSeedPart {
    /// `WaterCropBlock.getStateForPlacement` + `CustomCropBlock.mayPlaceOn`, as
    /// the seed's `ItemStack.useOn`: a click the jar would refuse is answered
    /// `Fail`, which ends the click before the client's dry-run prediction
    /// consumes the seed. That prediction runs on a `DryLevel`, which does not
    /// dispatch a block Part's `state_for_placement`/`may_place_on`, so the
    /// beetroots template alone decided and farmland - which the template
    /// accepts but the jar refuses - lost one seed per click (measured in slice
    /// 18). Where the jar plants, `None` leaves vanilla's placement to run.
    fn use_on(&self, side: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let refused = match side {
            HostSide::Server(host) => {
                let host: &dyn ServerHost = host;
                refuses(host, event.pos, event.face)
            }
            HostSide::Client(host) => {
                let host: &dyn ClientHost = host;
                refuses(host, event.pos, event.face)
            }
        }?;
        refused.then_some(InteractionResult::Fail)
    }
}

/// Whether the rice seeds' click at `pos` on `face` would be refused by the
/// jar's two placement rules; `None` when the level cannot be read (then no
/// answer is given and vanilla decides).
fn refuses(host: &dyn Host, pos: [i32; 3], face: [i32; 3]) -> Option<bool> {
    let level = host.level(host.dimension())?;
    let target = placement_target(host, level, pos, face)?;
    let fluid = level.fluid_state(host, target)?;
    let water = fluid.fluid.id(host) == "minecraft:water";
    let ground = level
        .block(host, [target[0], target[1] - 1, target[2]])?
        .id(host);
    Some(!rice_seed_plants(water, fluid.amount, &ground))
}

/// `BlockItem.place`'s `BlockPlaceContext` resolution: the clicked position
/// when vanilla would replace it (air, water, grass), else the block the
/// clicked face points into.
pub(crate) fn placement_target(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
    face: [i32; 3],
) -> Option<[i32; 3]> {
    let clicked = level.block_state(host, pos)?;
    let replaceable = host.block_states().replaceable(clicked)?;
    Some(if replaceable {
        pos
    } else {
        [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]]
    })
}

/// The `age` of `state`, read through whichever side's level the hook was
/// given (the target question is asked on both).
fn age_of(level: LevelSide<'_>, state: BlockState) -> Option<u32> {
    let host: &dyn LevelHost = match level {
        LevelSide::Server(host) => host,
        LevelSide::Client(host) => host,
    };
    host.state_property(state, AGE)?.parse().ok()
}

/// Every crop's bone meal Part, the rice crop's included: the jar's `/3` age
/// increase.
pub(crate) struct BonemealPart;

#[mod_api::horizon_part]
impl BlockPart for BonemealPart {
    /// `CropBlock.isValidBonemealTarget`: an unripe crop. The jar's rice crop
    /// also asks for water at its position (`WaterCropBlock`); a content block
    /// cannot carry a fluid state, so that gate is recorded as blocked instead
    /// of answered wrongly.
    fn is_valid_bonemeal_target(
        &self,
        level: LevelSide<'_>,
        event: &mut IsValidBonemealTargetEvent,
    ) -> Option<bool> {
        Some(crop_takes_bonemeal(age_of(level, event.state)?))
    }

    /// `CropBlock.isBonemealSuccess` is true: a valid crop target always grows
    /// this time.
    fn is_bonemeal_success(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut IsBonemealSuccessEvent,
    ) {
        event.success = true;
    }

    /// `CropBlock.performBonemeal`: the jar's capped increase, written as the
    /// jar's `Level.setBlock(pos, state, 2)`.
    fn perform_bonemeal(&self, level: &mut dyn LevelWriteHost, event: &mut PerformBonemealEvent) {
        let Some(age) = level
            .state_property(event.state, AGE)
            .and_then(|value| value.parse().ok())
        else {
            return;
        };
        // `Mth.nextInt(level.random, 2, 5)`, from the level's own stream in
        // vanilla's order.
        let drawn = level.with_random(|random| random.next_int_between_inclusive(2, 5).ok());
        let Some(Some(draw)) = drawn else {
            return;
        };
        let Ok(draw) = u32::try_from(draw) else {
            return;
        };
        let next = bonemeal_age(age, draw);
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        level.set_block_property(pos, AGE, &next.to_string(), UPDATE_CLIENTS);
    }
}
