//! The cooler box's glue: the block entity type, the twenty-slot container with
//! the menu upstream opens, the 10-tick combination tick, the contents kept on
//! the dropped item, and the `/sushigocrafting cooler` readout and harness setter.
//!
//! Every rule lives in [`crate::runtime`] (the amount-combination table, the
//! match predicate, the first matching pair); this file reads the game, calls
//! them and writes the result back. Upstream is `CoolerBoxTile` over Titanium's
//! `ActiveTile`: a 5x4 input of `AmountItem`s, no output, no tank, no bar, and a
//! GUI that opens on a click.

use std::array;

use mod_api::{
    self, BlockDropsEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart,
    BlockState, CommandInvocation, Compound, Flow, Host, HostTransaction, LevelHost, ModContainer,
    Screen, ScreenEvent, ServerHost, StateForPlacementEvent, Tag,
};

use crate::board::{amount_stack, command_level, stack_amount};
use crate::runtime::{COOLER_SLOTS, COOLER_TICKS, cooler_pair, cooler_summary, facing_for_yaw};

/// The block (`SushiContent.Blocks.COOLER_BOX`).
pub(crate) const COOLER: &str = "sushigocrafting:cooler_box";
/// The block entity type's path (`block_entity_type("cooler_box")`).
pub(crate) const COOLER_TYPE: &str = "cooler_box";
/// The menu type `data/sushigocrafting/horizon/menu/cooler_box.json` declares.
pub(crate) const MENU: &str = "sushigocrafting:cooler_box";
/// `InventoryComponent("input", 44, 20, 5 * 4)`.
const SLOTS: usize = COOLER_SLOTS;

// ---------------------------------------------------------------------------
// Declarations
// ---------------------------------------------------------------------------

/// The cooler's block entity type: one entity for the block, starting from an
/// empty compound.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(COOLER_TYPE)
        .blocks(&[COOLER_TYPE])
        .build()
}

/// The cooler's container: twenty slots every face reaches, automation may
/// fill and empty them, and the menu Titanium's `openGui` shows.
pub(crate) fn container() -> ModContainer {
    let all: Vec<usize> = (0..SLOTS).collect();
    ModContainer {
        slots: SLOTS,
        faces: array::from_fn(|_| all.clone()),
        inputs: all.clone(),
        outputs: all,
        menu: Some(MENU.to_owned()),
    }
}

/// The menu's layout: upstream's 44,20 origin for the 5x4 input grid on
/// Titanium's 176x166 panel, with the player inventory below it.
pub(crate) fn screen() -> Screen {
    let slots = (0..SLOTS)
        .map(|index| {
            let column = index % 5;
            let row = index / 5;
            Some(crate::screen_slot([
                44.0 + 18.0 * column as f32,
                20.0 + 18.0 * row as f32,
            ]))
        })
        .collect();
    Screen {
        width: 176.0,
        height: 166.0,
        slots,
        inventory_y: 84.0,
        inventory_x: 8.0,
        own_labels: false,
        own_background: false,
        ..Screen::default()
    }
}

// ---------------------------------------------------------------------------
// The Part
// ---------------------------------------------------------------------------

/// The cooler's Part: the placement state and the drop on the block, the tick
/// and the screen on the block entity.
pub(crate) struct CoolerPart;

#[mod_api::horizon_part]
impl BlockPart for CoolerPart {
    /// A placed cooler faces its placer (`Titanium`'s `FOUR_WAY`), as the
    /// cutting board's does.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let faced = level.state_with_property(
            event.state,
            "subfacing",
            facing_for_yaw(crate::placement_yaw(event.context)),
        )?;
        Some(Some(faced))
    }
}

/// Upstream copies the tile into the dropped item (`CoolerBoxBlock.getDrops` →
/// `SushiDataComponent.TILE`) and restores it when placed. The pin's equivalent is
/// vanilla's `minecraft:block_entity_data` on the drop, which the placement path
/// applies to the new block entity (the rftoolsutility route). A global hook,
/// filtered to this mod's block.
pub(crate) fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
    if level.state_block(event.state) != Some(COOLER) {
        return Flow::Continue;
    }
    let Some(entity) = event.block_entity else {
        return Flow::Continue;
    };
    let Some(mut data) = level.block_entity_data(entity) else {
        return Flow::Continue;
    };
    // The saved compound has no identity; vanilla applies the component only
    // when it names the block entity type it lands on.
    data.insert("id".into(), Tag::String(COOLER.into()));
    let mut patch = Compound::new();
    patch.insert("minecraft:block_entity_data".into(), Tag::Compound(data));
    for drop in event.drops.iter_mut() {
        let _ = drop.stack.apply_components(&patch);
    }
    Flow::Continue
}

#[mod_api::horizon_part]
impl BlockEntityPart for CoolerPart {
    /// The cooler ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: count to ten, then combine the first matching pair.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick(host, event);
    }

    /// The menu's layout: the twenty slots where upstream's panel puts them.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// One tick: every tenth game tick (`level.getGameTime() % 10 == 0`), scan for a
/// pair of matching amount stacks and combine them into the earlier slot
/// (upstream's double loop stops at the first match). Reading the level's clock
/// instead of saving a counter keeps an idle tick from writing the block entity.
fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    if event.entity.items.len() < SLOTS {
        event.entity.items.resize(SLOTS, None);
    }
    let due = host
        .level(host.dimension())
        .and_then(|level| level.game_time(&*host))
        .is_none_or(|time| time % i64::from(COOLER_TICKS) == 0);
    if !due {
        return;
    }
    let slots: Vec<Option<(String, u32, u32)>> = event
        .entity
        .items
        .iter()
        .map(|slot| {
            let stack = slot.as_ref()?;
            (stack.count() > 0)
                .then(|| (stack.item().id(&*host), stack.count(), stack_amount(stack)))
        })
        .collect();
    let borrowed: Vec<Option<(&str, u32, u32)>> = slots
        .iter()
        .map(|slot| {
            slot.as_ref()
                .map(|(item, count, amount)| (item.as_str(), *count, *amount))
        })
        .collect();
    let Some((current, other, amount)) = cooler_pair(&borrowed) else {
        return;
    };
    let Some(Some((item, _, _))) = slots.get(current).cloned() else {
        return;
    };
    let combined = amount_stack(&*host, &item, amount);
    if let Some(slot) = event.entity.items.get_mut(current) {
        *slot = combined;
    }
    if let Some(slot) = event.entity.items.get_mut(other) {
        *slot = None;
    }
}

// ---------------------------------------------------------------------------
// The `/sushigocrafting cooler` and `cooler_set` commands
// ---------------------------------------------------------------------------

/// Whether the block at `pos` is this mod's cooler box, the only block this
/// command reads.
fn is_cooler(host: &mut dyn ServerHost, level: mod_api::LevelRef, pos: [i32; 3]) -> bool {
    level
        .block(&*host, pos)
        .is_some_and(|key| key.id(&*host) == COOLER)
}

/// `/sushigocrafting cooler <pos>`: the readout line, [`cooler_summary`].
pub(crate) fn readout(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
) -> String {
    let Some(level) = command_level(&*host, invocation) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    if !is_cooler(host, level, pos) {
        return format!("{pos:?} is not a mod block entity.");
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return format!(
            "{COOLER} at {} {} {}: no block entity",
            pos[0], pos[1], pos[2]
        );
    };
    let mut errors = Vec::new();
    let slots: Vec<Option<(String, u32, u32)>> = (0..SLOTS)
        .map(|index| match entity.item_slot(&*host, index as u32) {
            Ok(Some(stack)) if stack.count() > 0 => {
                Some((stack.item().id(&*host), stack.count(), stack_amount(&stack)))
            }
            Ok(_) => None,
            Err(error) => {
                errors.push(format!("{index}:{error:?}"));
                None
            }
        })
        .collect();
    if !errors.is_empty() {
        return format!(
            "{COOLER} at {} {} {}: read errors {}",
            pos[0],
            pos[1],
            pos[2],
            errors.join(",")
        );
    }
    let borrowed: Vec<Option<(&str, u32, u32)>> = slots
        .iter()
        .map(|slot| {
            slot.as_ref()
                .map(|(item, count, amount)| (item.as_str(), *count, *amount))
        })
        .collect();
    cooler_summary(pos, &borrowed)
}

/// `/sushigocrafting cooler_set <pos> <slot> <item> <amount>`: write an amount
/// stack into a slot. A harness control like `/setblock`, so a leg can stand the
/// box at exact amounts without rolling them from a machine.
pub(crate) fn set_slot(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    slot: i32,
    item: &str,
    amount: i32,
) {
    let Some(level) = command_level(&*host, invocation) else {
        return;
    };
    if !is_cooler(host, level, pos) {
        return;
    }
    let Ok(slot) = u32::try_from(slot) else {
        return;
    };
    if slot as usize >= SLOTS {
        return;
    }
    let amount = u32::try_from(amount.max(0)).unwrap_or(u32::MAX);
    // `minecraft:air` clears the slot: there is no other way to empty one.
    let stack = if item == "minecraft:air" {
        None
    } else {
        let Some(stack) = amount_stack(&*host, item, amount) else {
            return;
        };
        Some(stack)
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let _ = host.transaction(|host, tx| {
        entity
            .set_item_slot(host, tx, slot, stack.clone())
            .map_err(|_| ())?;
        Ok::<(), ()>(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_container_is_the_twenty_slot_menu_upstream_opens() {
        let container = container();
        assert_eq!(container.slots, 20);
        for face in &container.faces {
            assert_eq!(face.len(), 20, "every face reaches all twenty slots");
        }
        assert_eq!(container.inputs.len(), 20, "automation fills any slot");
        assert_eq!(container.outputs.len(), 20, "automation empties any slot");
        assert_eq!(container.menu.as_deref(), Some(MENU), "Titanium's openGui");
    }

    #[test]
    fn the_screen_puts_the_5x4_grid_where_upstreams_panel_does() {
        let screen = screen();
        assert_eq!((screen.width, screen.height), (176.0, 166.0));
        assert_eq!(screen.slots.len(), 20);
        assert_eq!(
            screen.slots[0],
            Some(crate::screen_slot([44.0, 20.0])),
            "the first input"
        );
        assert_eq!(
            screen.slots[4],
            Some(crate::screen_slot([116.0, 20.0])),
            "the fifth is the row's end"
        );
        assert_eq!(
            screen.slots[5],
            Some(crate::screen_slot([44.0, 38.0])),
            "the sixth starts row two"
        );
        assert_eq!(
            screen.slots[19],
            Some(crate::screen_slot([116.0, 74.0])),
            "the last of 5x4"
        );
        assert_eq!(screen.inventory_y, 84.0);
    }

    #[test]
    fn the_cooler_and_its_menu_are_named_after_the_mod() {
        assert_eq!(COOLER, "sushigocrafting:cooler_box");
        assert_eq!(COOLER_TYPE, "cooler_box");
        assert_eq!(MENU, "sushigocrafting:cooler_box");
        assert_eq!(
            crate::runtime::max_combine("sushigocrafting:cheese"),
            Some(500),
            "the runtime's table is reachable from the glue"
        );
    }
}
