//! The avocado tree's glue: the sapling's growth feature, the leaves' ripening
//! and the hand harvest.
//!
//! The jar's `AvocadoLeavesBlock` is a `LeavesBlock` with its own `stage` 0..2:
//! stage 1 ripens to 2 on a random tick, and a ripe leaf gives an avocado on a
//! right click and goes back to 1 (the jar's `useItemOn`; breaking it runs the
//! carried loot table, which has no avocado). The sapling is a vanilla
//! `SaplingBlock` whose `TreeGrower` names `sushigocrafting:avocado_tree`; the
//! pin takes a content sapling's grower from its template, so
//! [`Hooks::block_grow_feature`](mod_api::Hooks::block_grow_feature) swaps the
//! feature for this package's own.
//!
//! Every rule lives in [`crate::runtime`]; this file reads the game, calls it
//! and writes the result back.

use mod_api::{
    self, BlockGrowFeatureEvent, BlockPart, BlockState, Flow, Identifier, InteractionResult,
    ItemStack, LevelRandomHost, LevelWriteHost, RandomSource, RandomTickEvent, ServerHost,
    UseItemOnEvent, UseWithoutItemEvent,
};

use crate::runtime::{avocado_growth_feature, avocado_harvest, avocado_ripens};

/// The leaves block (`SushiContent.Blocks.AVOCADO_LEAVES`).
pub(crate) const LEAVES: &str = "sushigocrafting:avocado_leaves";
/// The avocado item a ripe leaf gives (`SushiContent.Items.AVOCADO`).
pub(crate) const AVOCADO: &str = "sushigocrafting:avocado";
/// The leaves' `stage` property (`AvocadoLeavesBlock.STAGE`).
const STAGE: &str = "stage";
/// `Level.setBlock` flags 3: neighbours and clients, as `setBlockAndUpdate`.
const UPDATE_ALL: i32 = 3;

/// The leaves' Part: ripening on a random tick and the ripe hand harvest.
pub(crate) struct LeavesPart;

#[mod_api::horizon_part]
impl BlockPart for LeavesPart {
    /// `AvocadoLeavesBlock.randomTick`'s stage half: a stage-1 leaf has one
    /// chance in three to ripen. The template's own leaf decay runs too (the
    /// engine's leaves random tick), as upstream's copied `updateDistance` does.
    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let Some(stage) = level
            .state_property(event.state, STAGE)
            .and_then(|value| value.parse().ok())
        else {
            return Flow::Continue;
        };
        // The level's own stream, stored back, as a Java mod's draw moves it.
        let roll = level
            .with_random(|random| random.next_int_bound(3).ok())
            .flatten()
            .unwrap_or(0);
        let roll = u32::try_from(roll).unwrap_or(0);
        if let Some(next) = avocado_ripens(stage, roll) {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            level.set_block_property(pos, STAGE, &next.to_string(), UPDATE_ALL);
        }
        Flow::Continue
    }

    /// `AvocadoLeavesBlock.useItemOn` with an item in hand: a ripe leaf is
    /// harvested.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        harvest(host, event.state, event.click.pos, event.click.player)
    }

    /// The same click with an empty hand (the jar's override does not read the
    /// stack).
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        harvest(host, event.state, event.click.pos, event.click.player)
    }
}

/// The jar's harvest: a ripe leaf gives one avocado and goes back to stage 1;
/// any other leaf falls through to the block's own behaviour.
fn harvest(
    host: &mut dyn ServerHost,
    state: BlockState,
    pos: [i32; 3],
    player: u128,
) -> Option<InteractionResult> {
    let stage = host
        .block_state_string(state)
        .and_then(|text| stage_from_state_string(&text))?;
    let next = avocado_harvest(stage)?;
    let item = host.item_key(&Identifier::parse(AVOCADO).ok()?)?;
    let stack = ItemStack::new(item, 1)?;
    let player = host.player(player)?;
    player.give_stack(host, stack).ok()?;
    host.set_block_property(pos, STAGE, &next.to_string());
    Some(InteractionResult::Success)
}

/// `stage=<n>` out of a serialized block state, as `block_state_string` writes
/// it.
fn stage_from_state_string(text: &str) -> Option<u8> {
    let properties = text.split_once('[')?.1.strip_suffix(']')?;
    properties.split(',').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        if key == STAGE {
            value.parse().ok()
        } else {
            None
        }
    })
}

/// The sapling's growth: the pin grows a content sapling with its template's
/// grower (oak), so this package's sapling is pointed at the jar's avocado
/// tree first.
pub(crate) fn grow_feature(
    level: &mut dyn LevelRandomHost,
    event: &mut BlockGrowFeatureEvent<'_>,
) -> Flow {
    let Some(state) = level.block_state([event.pos.x, event.pos.y, event.pos.z]) else {
        return Flow::Continue;
    };
    let Some(block) = level.state_block(state).map(str::to_owned) else {
        return Flow::Continue;
    };
    if let Some(feature) = avocado_growth_feature(&block) {
        *event.feature = Some(feature.to_owned());
    }
    Flow::Continue
}

/// The subset of reads both an open level and the growth host share.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stage_is_read_out_of_the_serialized_state() {
        assert_eq!(
            stage_from_state_string(
                "sushigocrafting:avocado_leaves[distance=6,persistent=false,stage=2,waterlogged=false]"
            ),
            Some(2)
        );
        assert_eq!(
            stage_from_state_string("sushigocrafting:avocado_leaves[stage=0]"),
            Some(0)
        );
        // No properties, no stage, or a stage that is not a number: none.
        assert_eq!(stage_from_state_string("sushigocrafting:avocado_log"), None);
        assert_eq!(
            stage_from_state_string("sushigocrafting:avocado_leaves[distance=6]"),
            None
        );
        assert_eq!(
            stage_from_state_string("sushigocrafting:avocado_leaves[stage=ripe]"),
            None
        );
    }
}
