//! The rice cooker's glue: the block entity type, the six-slot container with the menu
//! upstream opens, the 8,000 mB water tank, the 100-tick bar, the fuel burn and the
//! `/sushigocrafting rice_cooker` readout.
//!
//! Every rule lives in [`crate::runtime`] (the rice tag, the start predicate, the batch,
//! the bucket click); this file reads the game, calls it and writes the result back.
//! Upstream is `RiceCookerTile` over Titanium's `ActiveTile`: four rice slots, a fuel
//! slot, one output, a water tank, a progress bar and a GUI that opens on a click.

use std::array;

use mod_api::{
    self, BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart,
    BlockState, ClientHost, CommandInvocation, Compound, GameMode, Host, HostTransaction,
    InteractionResult, ItemPlace, ItemResource, ItemStack, LevelHost, LevelRef, ModContainer,
    ModFluidTanks, Screen, ScreenDrawEvent, ScreenEvent, ServerHost, StateForPlacementEvent, Tag,
    UseItemOnEvent,
};

use crate::board::{amount_stack, command_level};
use crate::runtime::{
    RICE_TANK_MB, RICE_TICKS, RICE_WATER_MB, RiceBucket, Step, WATER, barrel_step, facing_for_yaw,
    filled_slots, rice_bucket_click, rice_can_start, rice_finish, rice_summary,
};

/// The block (`BlockRegistry.RICE_COOKER`).
pub(crate) const COOKER: &str = "sushigocrafting:rice_cooker";
/// The block entity type's path: `.blocks(&[COOKER_TYPE])` names `<mod id>:rice_cooker`.
pub(crate) const COOKER_TYPE: &str = "rice_cooker";
/// The menu type `data/sushigocrafting/horizon/menu/rice_cooker.json` declares.
pub(crate) const MENU: &str = "sushigocrafting:rice_cooker";
/// The one tank's saved entry under `fluids`.
const TANK: usize = 0;
/// Four input slots, then the fuel, then the output:
/// `InventoryComponent("input", 20, 38, 4)`, `("fuel", 69, 67, 1)` and
/// `("output", 134, 48, 1)`.
const INPUTS: usize = 4;
const FUEL: usize = 4;
const OUTPUT: usize = 5;
const SLOTS: usize = 6;
/// The saved bar (`ProgressBarComponent`) and burn (`@Save double burnTime`, kept in
/// ticks: a batch costs 200, so a coal's 1,600 ticks are the jar's 8 batches).
const KEY_PROGRESS: &str = "progress";
const KEY_BURN: &str = "burnTime";
/// The empty bucket a filled one becomes (`BucketItem`'s craft remainder).
const BUCKET: &str = "minecraft:bucket";
/// The menu's data slots: the bar, its total, the tank, its fluid ordinal and
/// the remaining burn the flame draws.
const DATA_SLOTS: usize = 5;
/// The gauge's and arrow's frame and inner colours (Titanium's panel is not
/// carried, so the port draws its own inset).
const FRAME: u32 = 0xFF37_3737;
const GAUGE_INNER: u32 = 0xFF10_1010;
const ARROW_INNER: u32 = 0xFF10_1010;
const ARROW_FILL: u32 = 0xFFE8_E8E8;
/// The flame's fill: the port's own warm colour (the jar carries no flame art).
const FLAME_FILL: u32 = 0xFFFF_8C00;

// The bar reuses the barrel's 100-tick `ProgressBarComponent` step.
const _: () = assert!(RICE_TICKS == crate::runtime::BARREL_TICKS);

// ---------------------------------------------------------------------------
// Declarations
// ---------------------------------------------------------------------------

/// The cooker's block entity type: one entity for the block, starting from an empty
/// compound.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(COOKER_TYPE)
        .blocks(&[COOKER_TYPE])
        .build()
}

/// The cooker's container: four rice inputs, the fuel, and the output; every face
/// reaches every slot, automation may fill the inputs and the fuel and empty the output,
/// and the menu Titanium's `openGui` shows.
pub(crate) fn container() -> ModContainer {
    let all = vec![0, 1, 2, 3, FUEL, OUTPUT];
    ModContainer {
        slots: SLOTS,
        faces: array::from_fn(|_| all.clone()),
        inputs: vec![0, 1, 2, 3, FUEL],
        outputs: vec![OUTPUT],
        menu: Some(MENU.to_owned()),
    }
}

/// The cooker's tank: 8,000 mB of water, every face reaching it, `Action.FILL` (the
/// machine drains its own batch).
pub(crate) fn tanks() -> ModFluidTanks {
    let all = vec![TANK];
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![i32::try_from(RICE_TANK_MB).unwrap_or(i32::MAX)];
    tanks.faces = array::from_fn(|_| all.clone());
    tanks.inputs = vec![TANK];
    tanks.outputs = Vec::new();
    tanks
}

/// The menu's layout: upstream's 176 x 166 Titanium panel, the four inputs in a row at
/// 20,38, the fuel at 69,67 and the output at 134,48, as its `InventoryComponent`s
/// place them.
pub(crate) fn screen() -> Screen {
    Screen {
        width: 176.0,
        height: 166.0,
        slots: vec![
            Some(crate::screen_slot([20.0, 38.0])),
            Some(crate::screen_slot([38.0, 38.0])),
            Some(crate::screen_slot([56.0, 38.0])),
            Some(crate::screen_slot([74.0, 38.0])),
            Some(crate::screen_slot([69.0, 67.0])),
            Some(crate::screen_slot([134.0, 48.0])),
        ],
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

/// The cooker's Part: the bucket click on the block, and the tick and the screen on the
/// block entity.
pub(crate) struct CookerPart;

#[mod_api::horizon_part]
impl BlockPart for CookerPart {
    /// A placed cooker faces its placer (`Titanium`'s `FOUR_WAY`), as the cutting
    /// board's does.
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

    /// A right click with a water bucket in hand fills the tank; anything else falls
    /// through to the block, whose own empty-hand click opens the menu.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        bucket(host, event.click)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CookerPart {
    /// The cooker ticks on the server (`EntityBlock.getTicker`).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick of `ActiveTile`'s bar: burn fuel, count while a batch can start,
    /// reset when one cannot, and cook on the hundredth.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick(host, event);
    }

    /// The menu's layout: the six slots where upstream's panel puts them.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }

    /// Draw the tank gauge and the progress arrow over the engine's panel.
    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        draw_screen(event);
    }
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// One tick: read the slots, the tank, the bar and the burn; consume fuel when the burn
/// runs out (`canStart`'s side effect); ask the pure rules; write back what changed.
fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    if event.entity.items.len() < SLOTS {
        event.entity.items.resize(SLOTS, None);
    }
    if event.entity.data.len() < DATA_SLOTS {
        event.entity.data.resize(DATA_SLOTS, 0);
    }
    let mut burn = read_int(&event.entity.nbt, KEY_BURN);
    if burn < 1
        && let Some(fuel) = event
            .entity
            .items
            .get(FUEL)
            .and_then(Option::as_ref)
            .cloned()
    {
        // Upstream's slot filter refuses a non-fuel item; the pin cannot filter
        // a mod container's slot (gap 4), so an item that is no fuel is left
        // alone instead of being consumed for nothing.
        let added = burn_time(host, &fuel);
        if added > 0 {
            burn = burn.saturating_add(added);
            refuel(host, event, fuel);
            write_int(&mut event.entity.nbt, KEY_BURN, burn);
        }
    }
    let inputs: Vec<Option<(String, u32)>> = (0..INPUTS)
        .map(|index| item_of(&*host, &event.entity.items, index))
        .collect();
    let output = item_of(&*host, &event.entity.items, OUTPUT);
    let tank = crate::barrel::read_tank(&event.entity.nbt);
    let progress = read_int(&event.entity.nbt, KEY_PROGRESS);
    let filled = filled_slots(
        inputs
            .iter()
            .map(|slot| slot.as_ref().map(|(_, count)| *count)),
    );
    let startable = rice_can_start(
        filled,
        tank.as_ref().map(|(fluid, mb)| (fluid.as_str(), *mb)),
        output.as_ref().map(|(item, count)| (item.as_str(), *count)),
        burn,
    );
    let next = match barrel_step(progress, startable) {
        Step::Reset => {
            if progress != 0 {
                write_int(&mut event.entity.nbt, KEY_PROGRESS, 0);
            }
            0
        }
        Step::Counting(counted) => {
            write_int(&mut event.entity.nbt, KEY_PROGRESS, counted);
            counted
        }
        Step::Finish => {
            cook(host, event, filled, output, tank, burn);
            0
        }
    };
    let tank = crate::barrel::read_tank(&event.entity.nbt);
    let burn = read_int(&event.entity.nbt, KEY_BURN);
    let data = crate::runtime::cooker_data(
        next,
        RICE_TICKS,
        tank.as_ref().map(|(fluid, mb)| (fluid.as_str(), *mb)),
        burn,
    );
    event.entity.data[..DATA_SLOTS].copy_from_slice(&data);
}

/// Draw the tank gauge, the progress arrow and the burn flame over the
/// engine's panel, from the menu's data slots:
/// `[progress, ticks, tank mB, fluid ordinal, burn]`.
fn draw_screen(event: &mut ScreenDrawEvent<'_>) {
    let origin = event.origin;
    let data = event.data;
    let progress = slot_value(data, 0);
    let ticks = slot_value(data, 1);
    let tank = slot_value(data, 2);
    let fluid = data.get(3).copied().unwrap_or(0);
    let burn = slot_value(data, 4);
    let draw = &mut *event.draw;

    let gauge = at(origin, crate::runtime::COOKER_GAUGE);
    draw.fill(gauge, FRAME);
    draw.fill(crate::runtime::gauge_inner(gauge), GAUGE_INNER);
    let filled = crate::runtime::gauge_rect(gauge, tank, RICE_TANK_MB);
    if filled[3] > 0.0 {
        draw.fill(filled, crate::runtime::fluid_tint(fluid));
    }

    let arrow = at(origin, crate::runtime::COOKER_ARROW);
    draw.fill(arrow, FRAME);
    draw.fill(crate::runtime::gauge_inner(arrow), ARROW_INNER);
    let bar = crate::runtime::arrow_rect(arrow, progress, ticks.max(1));
    if bar[2] > 0.0 {
        draw.fill(bar, ARROW_FILL);
    }

    let flame = crate::runtime::flame_rect(crate::runtime::COOKER_FLAME, burn);
    let flame = at(origin, flame);
    if flame[3] > 0.0 {
        draw.fill(flame, FLAME_FILL);
    }
}

/// A panel-relative box moved to the screen's top-left.
fn at(origin: [f32; 2], rect: [f32; 4]) -> [f32; 4] {
    [origin[0] + rect[0], origin[1] + rect[1], rect[2], rect[3]]
}

/// A menu data slot as the gauge maths takes it: a data slot is 16-bit on the
/// wire, so a negative read is a wrapped value and is clamped to zero.
fn slot_value(data: &[i32], index: usize) -> u32 {
    u32::try_from(data.get(index).copied().unwrap_or(0).max(0)).unwrap_or(0)
}

/// The hundredth tick: one batch of cooked rice into the output, the four inputs
/// cleared, 1,000 mB drained and one burn unit spent (`onFinishWork`).
fn cook(
    host: &mut dyn ServerHost,
    event: &mut BlockEntityTickEvent<'_>,
    filled: u32,
    output: Option<(String, u32)>,
    tank: Option<(String, u32)>,
    burn: u32,
) {
    let batch = rice_finish(
        filled,
        tank.as_ref().map(|(fluid, mb)| (fluid.as_str(), *mb)),
        output.as_ref().map(|(item, count)| (item.as_str(), *count)),
        burn,
    );
    for index in 0..INPUTS {
        if let Some(slot) = event.entity.items.get_mut(index) {
            *slot = None;
        }
    }
    crate::barrel::write_tank_capped(
        &mut event.entity.nbt,
        RICE_TANK_MB,
        batch.fluid_left.map(|(fluid, mb)| (fluid.to_owned(), mb)),
    );
    write_int(&mut event.entity.nbt, KEY_BURN, batch.burn_left);
    if let Some(stack) = amount_stack(&*host, crate::runtime::COOKED_RICE, batch.amount)
        && let Some(slot) = event.entity.items.get_mut(OUTPUT)
    {
        *slot = Some(stack);
    }
    write_int(&mut event.entity.nbt, KEY_PROGRESS, 0);
}

/// The burn one fuel stack adds: its cooking-fuel burn time in ticks
/// (`item_burn_time`); zero for an item the host does not know as fuel.
fn burn_time(host: &dyn Host, fuel: &ItemStack) -> u32 {
    host.item_burn_time(fuel.item())
        .map_or(0, |ticks| u32::try_from(ticks.max(0)).unwrap_or(0))
}

/// Take one fuel item, leaving its crafting remainder if it has one (a lava bucket
/// leaves a bucket, as vanilla's furnace does).
fn refuel(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>, fuel: ItemStack) {
    let remainder = host.item_crafting_remainder(&fuel);
    match remainder {
        Some(rest) => {
            if let Some(slot) = event.entity.items.get_mut(FUEL) {
                *slot = Some(rest);
            }
        }
        None => {
            let left = fuel.count().saturating_sub(1);
            if let Some(slot) = event.entity.items.get_mut(FUEL) {
                if left == 0 {
                    *slot = None;
                } else if let Some(stack) = slot {
                    let _ = stack.set_count(left);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The bucket click
// ---------------------------------------------------------------------------

/// A right click with a container in hand: a water bucket fills the tank and the hand
/// keeps the empty bucket (a creative hand keeps its own), in one transaction.
fn bucket(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    let stack = click.stack.filter(|stack| stack.count() > 0)?;
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let held = stack.item().id(&*host);
    let entity = host.block_entity(level, pos)?;
    let tank = entity
        .data(&*host)
        .and_then(|data| crate::barrel::read_tank(&data));
    match rice_bucket_click(
        &held,
        tank.as_ref().map(|(fluid, mb)| (fluid.as_str(), *mb)),
    ) {
        RiceBucket::Fill => {}
        RiceBucket::Refused => return Some(InteractionResult::Fail),
        RiceBucket::NotYours => return None,
    }
    let after = tank.map_or(RICE_WATER_MB, |(_, mb)| {
        mb.saturating_add(crate::runtime::BUCKET_MB)
    });
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let creative = host
        .player(click.player)
        .and_then(|player| player.game_mode(&*host))
        == Some(GameMode::Creative);
    let swapped = if creative {
        true
    } else {
        let empty = empty_bucket(&*host)?;
        let mut done = false;
        let _ = host.transaction(|host, tx| {
            done = hand.exchange(host, tx, &ItemResource::of(&empty), 1) == 1;
            Ok::<(), ()>(())
        });
        done
    };
    if !swapped {
        return Some(InteractionResult::Fail);
    }
    write_tank_into(host, level, pos, Some((WATER.to_owned(), after)));
    Some(InteractionResult::Success)
}

/// An empty bucket, count one.
fn empty_bucket(host: &dyn Host) -> Option<ItemStack> {
    let id = mod_api::Identifier::parse(BUCKET).ok()?;
    ItemStack::new(host.item_key(&id)?, 1)
}

/// Write the tank through `merge_data`, which marks the chunk, so a client's copy agrees.
fn write_tank_into(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    tank: Option<(String, u32)>,
) {
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let mut patch = Compound::new();
    crate::barrel::write_tank_capped(&mut patch, RICE_TANK_MB, tank);
    let _ = entity.merge_data(host, patch);
}

// ---------------------------------------------------------------------------
// Saved state
// ---------------------------------------------------------------------------

fn read_int(nbt: &Compound, key: &str) -> u32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => u32::try_from(*value).unwrap_or(0),
        _ => 0,
    }
}

fn write_int(nbt: &mut Compound, key: &str, value: u32) {
    nbt.insert(
        key.into(),
        Tag::Int(i32::try_from(value).unwrap_or(i32::MAX)),
    );
}

/// Slot `index` of a block entity's items, with its count, as an owned pair.
fn item_of(host: &dyn Host, items: &[Option<ItemStack>], index: usize) -> Option<(String, u32)> {
    let stack = items.get(index)?.as_ref()?;
    (stack.count() > 0).then(|| (stack.item().id(host), stack.count()))
}

// ---------------------------------------------------------------------------
// The `/sushigocrafting rice_cooker` and `burn` commands
// ---------------------------------------------------------------------------

/// `/sushigocrafting rice_cooker <pos>`: the readout line, [`rice_summary`].
pub(crate) fn readout(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
) -> String {
    let Some(level) = command_level(&*host, invocation) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    let block = level
        .block(&*host, pos)
        .map_or_else(String::new, |key| key.id(&*host));
    if block != COOKER {
        return format!("{pos:?} is not a mod block entity.");
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return format!(
            "{block} at {} {} {}: no block entity",
            pos[0], pos[1], pos[2]
        );
    };
    let slot = |index: usize| {
        entity
            .item_slot(&*host, index as u32)
            .ok()
            .flatten()
            .filter(|stack| stack.count() > 0)
            .map(|stack| (stack.item().id(&*host), stack.count()))
    };
    let inputs: Vec<Option<(String, u32)>> = (0..INPUTS).map(slot).collect();
    let output = slot(OUTPUT);
    let data = entity.data(&*host).unwrap_or_default();
    let tank = crate::barrel::read_tank(&data);
    let progress = read_int(&data, KEY_PROGRESS);
    let burn = read_int(&data, KEY_BURN);
    let filled = filled_slots(
        inputs
            .iter()
            .map(|slot| slot.as_ref().map(|(_, count)| *count)),
    );
    let startable = rice_can_start(
        filled,
        tank.as_ref().map(|(fluid, mb)| (fluid.as_str(), *mb)),
        output.as_ref().map(|(item, count)| (item.as_str(), *count)),
        burn,
    );
    rice_summary(
        pos,
        &inputs
            .iter()
            .map(|slot| slot.as_ref().map(|(item, count)| (item.as_str(), *count)))
            .collect::<Vec<_>>(),
        tank.as_ref().map(|(fluid, mb)| (fluid.as_str(), *mb)),
        progress,
        burn,
        startable,
    )
}

/// `/sushigocrafting burn <pos> <ticks>`: set the saved burn. A harness control like
/// `/setblock`, so a leg can stand the machine at an exact burn.
pub(crate) fn set_burn(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    ticks: i32,
) {
    let Some(level) = command_level(&*host, invocation) else {
        return;
    };
    let block = level
        .block(&*host, pos)
        .map_or_else(String::new, |key| key.id(&*host));
    if block != COOKER {
        return;
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let mut patch = Compound::new();
    write_int(
        &mut patch,
        KEY_BURN,
        u32::try_from(ticks.max(0)).unwrap_or(u32::MAX),
    );
    let _ = entity.merge_data(host, patch);
}

/// `/sushigocrafting water <pos> <mb>`: set the water tank, clamped to the
/// declaration's 8,000 mB. A harness control like `/setblock`.
pub(crate) fn set_tank(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
    mb: i32,
) {
    let Some(level) = command_level(&*host, invocation) else {
        return;
    };
    let block = level
        .block(&*host, pos)
        .map_or_else(String::new, |key| key.id(&*host));
    if block != COOKER {
        return;
    }
    let mb = u32::try_from(mb.max(0))
        .unwrap_or(u32::MAX)
        .min(RICE_TANK_MB);
    write_tank_into(host, level, pos, (mb > 0).then(|| (WATER.to_owned(), mb)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_container_is_the_six_slot_menu_upstream_opens() {
        let container = container();
        assert_eq!(container.slots, SLOTS);
        for face in &container.faces {
            assert_eq!(
                *face,
                vec![0, 1, 2, 3, FUEL, OUTPUT],
                "every face reaches all"
            );
        }
        assert_eq!(
            container.inputs,
            vec![0, 1, 2, 3, FUEL],
            "automation fills the rice and the fuel"
        );
        assert_eq!(
            container.outputs,
            vec![OUTPUT],
            "automation empties the output"
        );
        assert_eq!(container.menu.as_deref(), Some(MENU), "Titanium's openGui");
    }

    #[test]
    fn the_tank_is_eight_thousand_fillable_millibuckets() {
        let tanks = tanks();
        assert_eq!(tanks.tanks, vec![8_000]);
        assert_eq!(tanks.inputs, vec![TANK], "a fill may come from any side");
        assert!(
            tanks.outputs.is_empty(),
            "Action.FILL drains nothing through the capability"
        );
        for face in &tanks.faces {
            assert_eq!(*face, vec![TANK]);
        }
    }

    #[test]
    fn the_screen_puts_the_slots_where_upstreams_panel_does() {
        let screen = screen();
        assert_eq!((screen.width, screen.height), (176.0, 166.0));
        assert_eq!(screen.slots.len(), SLOTS);
        assert_eq!(
            screen.slots[0],
            Some(crate::screen_slot([20.0, 38.0])),
            "the first rice slot"
        );
        assert_eq!(
            screen.slots[FUEL],
            Some(crate::screen_slot([69.0, 67.0])),
            "the fuel"
        );
        assert_eq!(
            screen.slots[OUTPUT],
            Some(crate::screen_slot([134.0, 48.0])),
            "the output"
        );
    }

    #[test]
    fn the_cooker_and_its_menu_are_named_after_the_mod() {
        assert_eq!(COOKER, "sushigocrafting:rice_cooker");
        assert_eq!(COOKER_TYPE, "rice_cooker");
        assert_eq!(MENU, "sushigocrafting:rice_cooker");
    }

    /// One data file of the package, read from the port tree.
    fn data_file(path: &str) -> String {
        let full = format!("{}/data/sushigocrafting/{path}", env!("CARGO_MANIFEST_DIR"));
        let Ok(text) = std::fs::read_to_string(&full) else {
            panic!("cannot read {full}");
        };
        text
    }

    /// The menu declares exactly the data slots the tick writes and the screen
    /// reads: the fifth is the remaining burn the flame draws.
    #[test]
    fn the_menu_declares_the_five_data_slots_the_flame_reads() {
        let menu = data_file("horizon/menu/rice_cooker.json");
        let compact: String = menu.chars().filter(|c| !c.is_whitespace()).collect();
        assert!(
            compact.contains("\"data_slots\":5"),
            "the menu declares five data slots: {compact}"
        );
        assert_eq!(
            DATA_SLOTS, 5,
            "the bar, its total, the tank, the fluid and the burn"
        );
    }
}
