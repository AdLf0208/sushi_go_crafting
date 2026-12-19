//! The roller's glue: the block entity type, the eight-slot container with the
//! menu upstream opens, the weighing/crafting screen, the craft it sends and the
//! `/sushigocrafting roller` readout and harness setters.
//!
//! Every rule lives in [`crate::runtime`] (the food-type and ingredient tables,
//! the consumer arithmetic, the generated food names, Java's random and the
//! readout); this file reads the game, calls them and writes the result back.
//! Upstream is `RollerTile` over Titanium's `ActiveTile`: six ingredient slots
//! (the widest food type's count), a per-slot weight 0..4, two spice slots, the
//! selected food type, a four-press craft progress, and a Titanium screen whose
//! buttons select the type, move the weights and roll the food.

use mod_api::{
    self, BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, ClientHost,
    CommandInvocation, Compound, Host, HostTransaction, ItemStack, LevelHost, LevelRef,
    MenuButtonEvent, ModContainer, Screen, ScreenClickEvent, ScreenDrawEvent, ScreenEvent,
    ScreenTooltipEvent, ServerHost, StateForPlacementEvent, Tag,
};

use crate::board::{command_level, item_key, stack_amount};
use crate::runtime::{
    self, FOOD_TYPES, FoodType, food_type, roller_craft, roller_summary, slot_position,
};

/// The block (`SushiContent.Blocks.ROLLER`).
pub(crate) const ROLLER: &str = "sushigocrafting:roller";
/// The block entity type's path (`block_entity_type("roller")`).
pub(crate) const ROLLER_TYPE: &str = "roller";
/// The menu type `data/sushigocrafting/horizon/menu/roller.json` declares.
pub(crate) const MENU: &str = "sushigocrafting:roller";

/// The ingredient slots: the widest food type's count (`max` in `RollerTile`).
const SLOTS: usize = 6;
/// `InventoryComponent("spices", 130, 76, 2)`.
const SPICES: usize = 2;
/// The container's slots: the ingredients then the spices.
const MENU_SLOTS: usize = SLOTS + SPICES;

/// Data slot 0: the selected food type's index (`FoodType` order).
const DATA_TYPE: usize = 0;
/// Data slot 1: the craft progress, 0..4.
const DATA_PROGRESS: usize = 1;
/// Data slots 2..8: the per-slot weight, 0..4.
const DATA_WEIGHTS: usize = 2;
/// Every data slot the menu shows.
const DATA_SLOTS: usize = DATA_WEIGHTS + SLOTS;

/// `RollerTile.onClick`: four accepted presses make one food.
const PROGRESS_PER_FOOD: u32 = 4;
/// `WeightTracker`: a weight is `max(0, min(4, …))`.
const MAX_WEIGHT: u32 = 4;

/// The saved selected type (`@Save private String selected`).
const KEY_SELECTED: &str = "Selected";
/// The saved craft progress (`@Save private int craftProgress`).
const KEY_PROGRESS: &str = "CraftProgress";
/// The saved weights (`WeightTracker`: `compoundNBT.putIntArray("Weights", …)`).
const KEY_WEIGHTS: &str = "Weights";

/// The jar's panel is 176 wide and 184 high (`textures/gui/roller.png`).
const PANEL: [f32; 2] = [176.0, 184.0];
/// Titanium's inventory and hotbar origin (`RollerAssetProvider`: 8,102 and 8,160).
const INVENTORY: [f32; 2] = [8.0, 102.0];
/// The two spice slots' top-left (`InventoryComponent("spices", 130, 76, 2)`).
const SPICE_POS: [[f32; 2]; 2] = [[130.0, 76.0], [148.0, 76.0]];
/// The food-type buttons' first top-left and step (upstream: -20, i*20+10;
/// moved inside the panel so a click can reach them).
const TYPE_POS: [f32; 2] = [8.0, 6.0];
const TYPE_STEP: f32 = 20.0;
/// The craft button (`RollerCraftButtonComponent(148, 20, 18, 18)`).
const CRAFT_POS: [f32; 2] = [148.0, 20.0];
/// A button's side.
const BUTTON: f32 = 18.0;
/// The weight picker's area beside a slot (`getXSize` 4, `getYSize` 18).
const WEIGHT_BAR: [f32; 2] = [4.0, 18.0];

/// Menu button id of the craft-one press (`RollerCraftButtonComponent`, left).
const CRAFT_ONE: i32 = 90;
/// Menu button id of the craft-64 press (the same button, right click).
const CRAFT_STACK: i32 = 91;
/// Menu button ids of the food-type buttons: `TYPE_BASE + index`.
const TYPE_BASE: i32 = 10;
/// Menu button ids of the weight pickers: `WEIGHT_BASE + slot * 2 + (right ? 1 : 0)`.
const WEIGHT_BASE: i32 = 100;

// ---------------------------------------------------------------------------
// The layout (pure, unit tested)
// ---------------------------------------------------------------------------

/// A button's top-left on the screen for food type `index`.
pub fn type_button(index: usize) -> [f32; 2] {
    [TYPE_POS[0] + TYPE_STEP * index as f32, TYPE_POS[1]]
}

/// The weight picker's top-left beside `slot`.
pub fn weight_bar(slot: usize) -> Option<[f32; 2]> {
    let slot = slot_position(slot)?;
    Some([slot[0] + 17.0, slot[1] - 1.0])
}

/// The craft button's top-left.
pub fn craft_button() -> [f32; 2] {
    CRAFT_POS
}

/// The pointer's y inside the weight bar for `weight`
/// (`RollerWeightSelectorButtonComponent`: `(4 - weight) * (ySize / 4) - 1`).
pub fn weight_pointer_y(weight: u32) -> f32 {
    (4.0 - weight.min(MAX_WEIGHT) as f32) * (WEIGHT_BAR[1] / 4.0) - 1.0
}

fn inside(top_left: [f32; 2], size: [f32; 2], at: [f32; 2]) -> bool {
    at[0] >= top_left[0]
        && at[0] <= top_left[0] + size[0]
        && at[1] >= top_left[1]
        && at[1] <= top_left[1] + size[1]
}

/// The menu button id a press at `at` (panel-relative GUI pixels) sends, `right`
/// for a right click, or `None` when it hits no control of ours.
pub fn button_at(at: [f32; 2], right: bool) -> Option<i32> {
    for index in 0..FOOD_TYPES.len() {
        if inside(type_button(index), [BUTTON, BUTTON], at) {
            return Some(TYPE_BASE + index as i32);
        }
    }
    for slot in 0..SLOTS {
        let bar = weight_bar(slot)?;
        if inside(bar, WEIGHT_BAR, at) {
            return Some(WEIGHT_BASE + slot as i32 * 2 + i32::from(right));
        }
    }
    if inside(craft_button(), [BUTTON, BUTTON], at) {
        return Some(if right { CRAFT_STACK } else { CRAFT_ONE });
    }
    None
}

// ---------------------------------------------------------------------------
// Declarations
// ---------------------------------------------------------------------------

/// The roller's block entity type: one entity for the block, starting from an
/// empty compound.
pub(crate) fn declare(registrar: &mut dyn mod_api::Registrar) -> mod_api::BlockEntityTypeKey {
    registrar
        .block_entity_type(ROLLER_TYPE)
        .blocks(&[ROLLER_TYPE])
        .build()
}

/// The roller's container: the six ingredient slots and the two spice slots,
/// every face reaching them, with the menu Titanium's `openGui` shows.
pub(crate) fn container() -> ModContainer {
    let all: Vec<usize> = (0..MENU_SLOTS).collect();
    ModContainer {
        slots: MENU_SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: all.clone(),
        outputs: all,
        menu: Some(MENU.to_owned()),
    }
}

/// The menu's layout: the ingredient row, the two spice slots, and Titanium's
/// 176x184 panel with the player inventory at 8,102.
pub(crate) fn screen() -> Screen {
    let mut slots = Vec::with_capacity(MENU_SLOTS);
    for index in 0..SLOTS {
        slots.push(slot_position(index));
    }
    for position in SPICE_POS {
        slots.push(Some(position));
    }
    Screen {
        width: PANEL[0],
        height: PANEL[1],
        slots,
        inventory_y: INVENTORY[1],
        inventory_x: INVENTORY[0],
        own_labels: false,
        own_background: false,
        ..Screen::default()
    }
}

// ---------------------------------------------------------------------------
// Saved state (the block entity's compound)
// ---------------------------------------------------------------------------

/// The selected type's name (`selected`), the first type for a fresh roller
/// (`RollerTile`'s constructor picks the first food type it sees).
pub(crate) fn selected_name(nbt: &Compound) -> String {
    match nbt.get(&KEY_SELECTED.into()) {
        Some(Tag::String(name)) => name.to_string_lossy(),
        _ => FOOD_TYPES[0].name.to_owned(),
    }
}

/// The per-slot weights (`WeightTracker`), clamped 0..4 and padded to six.
pub(crate) fn saved_weights(nbt: &Compound) -> Vec<u32> {
    let mut weights = match nbt.get(&KEY_WEIGHTS.into()) {
        Some(Tag::IntArray(values)) => values
            .iter()
            .map(|value| u32::try_from(*value).unwrap_or(0).min(MAX_WEIGHT))
            .collect(),
        _ => Vec::new(),
    };
    weights.resize(SLOTS, 0);
    weights
}

/// The craft progress, 0..4.
pub(crate) fn saved_progress(nbt: &Compound) -> u32 {
    match nbt.get(&KEY_PROGRESS.into()) {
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

fn write_weights(nbt: &mut Compound, weights: &[u32]) {
    let values = weights
        .iter()
        .map(|weight| i32::try_from(*weight).unwrap_or(0))
        .collect();
    nbt.insert(KEY_WEIGHTS.into(), Tag::IntArray(values));
}

/// The data slots the menu shows, from the saved state:
/// `[type index, progress, weight…]`.
fn derived_data(nbt: &Compound) -> Vec<i32> {
    let selected = selected_name(nbt);
    let index = runtime::food_type_index(&selected).unwrap_or(0);
    let mut data = vec![index as i32, saved_progress(nbt) as i32];
    data.extend(saved_weights(nbt).iter().map(|weight| *weight as i32));
    data
}

// ---------------------------------------------------------------------------
// The Part
// ---------------------------------------------------------------------------

/// The roller's Part: the placement state on the block, and the tick, screen,
/// buttons and craft on the block entity.
pub(crate) struct RollerPart;

#[mod_api::horizon_part]
impl BlockPart for RollerPart {
    /// A placed roller faces its placer (`Titanium`'s `FOUR_WAY`), as the
    /// other machines do.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<mod_api::BlockState>> {
        let faced = level.state_with_property(
            event.state,
            "subfacing",
            runtime::facing_for_yaw(event.context.yaw),
        )?;
        Some(Some(faced))
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for RollerPart {
    /// The roller ticks on the server (to publish its menu data).
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: keep the data slots equal to the saved state.
    fn block_entity_tick(&self, _host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        if event.entity.items.len() < MENU_SLOTS {
            event.entity.items.resize(MENU_SLOTS, None);
        }
        let data = derived_data(&event.entity.nbt);
        if event.entity.data.len() != DATA_SLOTS || event.entity.data != data {
            event.entity.data = data;
        }
    }

    /// The menu's layout.
    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }

    /// Draw the type buttons, the weight pickers and the craft button over the
    /// engine's panel.
    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        draw(host, event);
    }

    /// A press over no slot becomes a menu button id the server hears.
    fn screen_click(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        button_at(event.at, event.right)
    }

    /// The weight pickers' tooltips.
    fn screen_tooltip(&self, _host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        for slot in 0..SLOTS {
            let Some(bar) = weight_bar(slot) else {
                continue;
            };
            if !inside(bar, WEIGHT_BAR, event.at) {
                continue;
            }
            let weight = event
                .data
                .get(DATA_WEIGHTS + slot)
                .copied()
                .unwrap_or(0)
                .clamp(0, MAX_WEIGHT as i32);
            event.lines.push(format!("{}% weight", (weight + 1) * 20));
            event.lines.push("left click increase".to_owned());
            event.lines.push("right click decrease".to_owned());
        }
    }

    /// The server half of every button: select a type, move a weight, craft.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        button(host, event);
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

fn add(origin: [f32; 2], local: [f32; 2]) -> [f32; 2] {
    [origin[0] + local[0], origin[1] + local[1]]
}

/// The jar's GUI texture, as the sprite names address it.
const GUI: &str = "sushigocrafting:gui/roller";
/// The slot frame in `roller.png` (1,185,18,18) - unused: the engine draws the frames.
/// The weight picker's bar (1,223,4,18), its pointer (5,223,4,3) and the
/// discovered pointer (9,223,2,1) are drawn from the same texture.
const WEIGHT_SRC: [f32; 4] = [1.0, 223.0, 4.0, 18.0];
const POINTER_SRC: [f32; 4] = [5.0, 223.0, 4.0, 3.0];
const TYPE_SRC: [f32; 4] = [1.0, 204.0, 18.0, 18.0];
const TYPE_OVER_SRC: [f32; 4] = [20.0, 204.0, 18.0, 18.0];

/// The first generated food of a type: the button's icon
/// (`FoodTypeSelectionButtonAddon`: `REGISTERED.get(type).get(0)`).
fn first_food(name: &str) -> Option<String> {
    let food_type = food_type(name)?;
    let chosen: Vec<&str> = food_type
        .ingredients
        .iter()
        .map(|options| options[0])
        .collect();
    Some(runtime::food_id(food_type, &chosen))
}

fn draw(host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
    let origin = event.origin;
    let data = event.data;
    let selected = data.get(DATA_TYPE).copied().unwrap_or(0);
    let draw = &mut *event.draw;

    for (index, food_type) in FOOD_TYPES.iter().enumerate() {
        let at = add(origin, type_button(index));
        let source = if index as i32 == selected {
            TYPE_OVER_SRC
        } else {
            TYPE_SRC
        };
        draw.sprite(GUI, source, [at[0], at[1], BUTTON, BUTTON], None);
        if let Some(food) = first_food(food_type.name)
            && let Some(key) = item_key(host, &food)
        {
            draw.item(key, [at[0] + 1.0, at[1] + 1.0], 16.0);
        }
    }

    for slot in 0..SLOTS {
        let Some(bar) = weight_bar(slot) else {
            continue;
        };
        let at = add(origin, bar);
        draw.sprite(
            GUI,
            WEIGHT_SRC,
            [at[0], at[1], WEIGHT_BAR[0], WEIGHT_BAR[1]],
            None,
        );
        let weight = data
            .get(DATA_WEIGHTS + slot)
            .copied()
            .unwrap_or(0)
            .clamp(0, MAX_WEIGHT as i32) as u32;
        let pointer = add(at, [0.0, weight_pointer_y(weight)]);
        draw.sprite(GUI, POINTER_SRC, [pointer[0], pointer[1], 4.0, 3.0], None);
    }

    let at = add(origin, craft_button());
    draw.fill([at[0], at[1], BUTTON, BUTTON], 0xFF6E6E6E);
    draw.fill(
        [at[0] + 1.0, at[1] + 1.0, BUTTON - 2.0, BUTTON - 2.0],
        0xFF2B2B2B,
    );
    draw.text("Roll", [at[0] + 1.0, at[1] + 5.0], 0xFFFFD25A, false);

    let progress = data.get(DATA_PROGRESS).copied().unwrap_or(0);
    draw.text(
        &format!("{progress}/{}", PROGRESS_PER_FOOD),
        [at[0] + 1.0, at[1] + BUTTON + 1.0],
        0xFFFFFFFF,
        false,
    );
}

// ---------------------------------------------------------------------------
// The buttons
// ---------------------------------------------------------------------------

/// One press of a menu button, decoded to what it changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// A food-type button: the type's index.
    Type(usize),
    /// A weight picker: the slot and whether the weight goes down.
    Weight { slot: usize, down: bool },
    /// The craft button: how many crafts to attempt.
    Craft(u32),
}

impl Press {
    /// The press a menu button id names, or `None` for an id that is not ours.
    pub fn of(id: i32) -> Option<Self> {
        if (TYPE_BASE..TYPE_BASE + FOOD_TYPES.len() as i32).contains(&id) {
            return Some(Self::Type((id - TYPE_BASE) as usize));
        }
        if (WEIGHT_BASE..WEIGHT_BASE + SLOTS as i32 * 2).contains(&id) {
            let offset = id - WEIGHT_BASE;
            return Some(Self::Weight {
                slot: (offset / 2) as usize,
                down: offset % 2 == 1,
            });
        }
        match id {
            CRAFT_ONE => Some(Self::Craft(1)),
            CRAFT_STACK => Some(Self::Craft(64)),
            _ => None,
        }
    }

    /// The menu button id this press sends.
    pub fn id(self) -> i32 {
        match self {
            Self::Type(index) => TYPE_BASE + index as i32,
            Self::Weight { slot, down } => WEIGHT_BASE + slot as i32 * 2 + i32::from(down),
            Self::Craft(1) => CRAFT_ONE,
            Self::Craft(_) => CRAFT_STACK,
        }
    }
}

fn button(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
    if event.entity.items.len() < MENU_SLOTS {
        event.entity.items.resize(MENU_SLOTS, None);
    }
    let Some(press) = Press::of(event.context.id) else {
        return;
    };
    match press {
        Press::Type(index) => select_type(host, event, index),
        Press::Weight { slot, down } => set_weight(event, slot, down),
        Press::Craft(times) => {
            for _ in 0..times {
                if !craft(host, event) {
                    break;
                }
            }
        }
    }
    sync_data(event);
}

/// The data slots after a press (`Titanium`'s `syncObject`).
fn sync_data(event: &mut MenuButtonEvent<'_>) {
    let data = derived_data(&event.entity.nbt);
    event.entity.data = data;
}

/// A food-type button: give back what the new type cannot hold, then select it
/// (`RollerTile.handleButtonMessage`'s `Type` branch).
fn select_type(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>, index: usize) {
    let Some(new_type) = FOOD_TYPES.get(index) else {
        return;
    };
    let player = host.player(event.context.player);
    for slot in 0..SLOTS {
        let usable = slot < new_type.ingredients.len()
            && event.entity.items[slot]
                .as_ref()
                .is_none_or(|stack| slot_accepts(host, new_type, slot, stack));
        if usable {
            continue;
        }
        if let Some(stack) = event.entity.items[slot].take()
            && let Some(player) = player
        {
            let _ = player.give_stack(host, stack);
        }
    }
    event
        .entity
        .nbt
        .insert(KEY_SELECTED.into(), Tag::String(new_type.name.into()));
}

/// Whether `stack` is one of the slot's declared options.
fn slot_accepts(host: &dyn Host, food_type: &FoodType, slot: usize, stack: &ItemStack) -> bool {
    let item = stack.item().id(host);
    food_type.ingredients.get(slot).is_some_and(|options| {
        options
            .iter()
            .any(|name| runtime::ingredient(name).is_some_and(|row| row.item == item))
    })
}

/// A weight press: clamp to 0..4 and save.
fn set_weight(event: &mut MenuButtonEvent<'_>, slot: usize, down: bool) {
    let mut weights = saved_weights(&event.entity.nbt);
    let Some(weight) = weights.get_mut(slot) else {
        return;
    };
    *weight = if down {
        weight.saturating_sub(1)
    } else {
        (*weight + 1).min(MAX_WEIGHT)
    };
    write_weights(&mut event.entity.nbt, &weights);
}

/// One craft attempt (`RollerTile.onClick`): count a press when every slot can
/// be consumed, and on the fourth make the food, consume the slots and the
/// spices, and drop the food at the block. `false` when the press was refused.
fn craft(host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) -> bool {
    let selected = selected_name(&event.entity.nbt);
    let Some(food_type) = food_type(&selected) else {
        return false;
    };
    let weights = saved_weights(&event.entity.nbt);
    let slots: Vec<Option<(String, u32, u32)>> = event
        .entity
        .items
        .iter()
        .take(SLOTS)
        .map(|slot| {
            slot.as_ref()
                .filter(|stack| stack.count() > 0)
                .map(|stack| (stack.item().id(&*host), stack.count(), stack_amount(stack)))
        })
        .collect();
    let borrowed: Vec<Option<(&str, u32, u32)>> = slots
        .iter()
        .map(|slot| {
            slot.as_ref()
                .map(|(item, count, amount)| (item.as_str(), *count, *amount))
        })
        .collect();
    if !runtime::all_full(food_type, &borrowed, &weights) {
        return false;
    }
    let progress = saved_progress(&event.entity.nbt) + 1;
    if progress < PROGRESS_PER_FOOD {
        write_int(&mut event.entity.nbt, KEY_PROGRESS, progress);
        return true;
    }
    write_int(&mut event.entity.nbt, KEY_PROGRESS, 0);
    let spices: Vec<Option<(String, u32, u32)>> = event
        .entity
        .items
        .iter()
        .skip(SLOTS)
        .take(SPICES)
        .map(|slot| {
            slot.as_ref()
                .filter(|stack| stack.count() > 0)
                .map(|stack| (stack.item().id(&*host), stack.count(), stack_amount(stack)))
        })
        .collect();
    let borrowed_spices: Vec<Option<(&str, u32, u32)>> = spices
        .iter()
        .map(|slot| {
            slot.as_ref()
                .map(|(item, count, amount)| (item.as_str(), *count, *amount))
        })
        .collect();
    let seed = host
        .level(host.dimension())
        .and_then(|level| level.seed(&*host))
        .unwrap_or(0);
    let Some(roll) = roller_craft(&selected, &borrowed, &weights, &borrowed_spices, seed) else {
        return true;
    };
    for (index, after) in roll.slots.iter().enumerate() {
        event.entity.items[index] = after
            .as_ref()
            .and_then(|(item, count, amount)| stack_with_amount(host, item, *count, *amount));
    }
    for (index, name) in roll.spices.iter().enumerate() {
        if name.is_none() {
            continue;
        }
        let slot = &mut event.entity.items[SLOTS + index];
        let Some(stack) = slot.clone() else { continue };
        let item = stack.item().id(&*host);
        let Some(row) = runtime::ingredient_of(&item) else {
            continue;
        };
        let (count, amount) = runtime::consume(row, stack.count(), stack_amount(&stack), 0);
        *slot = stack_with_amount(host, &item, count, amount);
    }
    if let Some(food) = food_stack(host, &roll.food, &roll.weights, &roll.spices) {
        drop_food(host, event.context.pos, food);
    }
    true
}

/// A stack of `item`, `count` items carrying `amount` as the registered
/// `sushigocrafting:amount` component; `None` for a count of zero.
fn stack_with_amount(host: &dyn Host, item: &str, count: u32, amount: u32) -> Option<ItemStack> {
    if count == 0 {
        return None;
    }
    let mut stack = ItemStack::new(item_key(host, item)?, count)?;
    if amount > 0 {
        let mut patch = Compound::new();
        patch.insert(
            crate::board::AMOUNT.into(),
            Tag::Int(i32::try_from(amount).unwrap_or(i32::MAX)),
        );
        stack.apply_components(&patch).ok()?;
    }
    Some(stack)
}

/// The finished food: its item with the `food_weights` and `food_spices`
/// components (`SushiDataComponent.FOOD_WEIGHTS`, `FOOD_SPICES`).
fn food_stack(
    host: &dyn Host,
    food: &str,
    weights: &[i32],
    spices: &[Option<&'static str>],
) -> Option<ItemStack> {
    let mut stack = ItemStack::new(item_key(host, food)?, 1)?;
    let mut patch = Compound::new();
    patch.insert(
        crate::FOOD_WEIGHTS.into(),
        Tag::List(weights.iter().map(|value| Tag::Int(*value)).collect()),
    );
    let mut spice_tag = Compound::new();
    for name in spices.iter().flatten() {
        spice_tag.insert((*name).into(), Tag::Byte(1));
    }
    patch.insert(crate::FOOD_SPICES.into(), Tag::Compound(spice_tag));
    stack.apply_components(&patch).ok()?;
    Some(stack)
}

/// Drop `stack` at `pos` as upstream's `Containers.dropItemStack` does: an item
/// entity summoned at the block's centre carrying it.
fn drop_food(host: &mut dyn ServerHost, pos: [i32; 3], stack: ItemStack) {
    let mut item = Compound::new();
    let id = stack.item().id(&*host);
    item.insert("id".into(), Tag::String(id.as_str().into()));
    item.insert(
        "count".into(),
        Tag::Int(i32::try_from(stack.count()).unwrap_or(i32::MAX)),
    );
    if let Some(components) = stack.components() {
        item.insert(
            "components".into(),
            Tag::Compound(components.as_nbt().clone()),
        );
    }
    let mut nbt = Compound::new();
    nbt.insert("Item".into(), Tag::Compound(item));
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    host.summon(host.dimension(), "minecraft:item", at, nbt);
}

// ---------------------------------------------------------------------------
// The `/sushigocrafting roller`, `roller_set` and `roller_weight` commands
// ---------------------------------------------------------------------------

/// Whether the block at `pos` is this mod's roller, the only block these
/// commands read.
fn is_roller(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    level
        .block(&*host, pos)
        .is_some_and(|key| key.id(&*host) == ROLLER)
}

/// The ingredient a slot of the roller holds, for the readout.
fn read_slots(
    host: &mut dyn ServerHost,
    entity: &mod_api::BlockEntityRef,
) -> Vec<Option<(String, u32, u32)>> {
    (0..MENU_SLOTS)
        .map(|index| {
            entity
                .item_slot(&*host, index as u32)
                .ok()
                .flatten()
                .filter(|stack| stack.count() > 0)
                .map(|stack| (stack.item().id(&*host), stack.count(), stack_amount(&stack)))
        })
        .collect()
}

/// The food the slots and type would make now, if any.
fn next_food(selected: &str, slots: &[Option<(String, u32, u32)>]) -> Option<String> {
    let food_type = food_type(selected)?;
    let chosen: Vec<&str> = food_type
        .ingredients
        .iter()
        .enumerate()
        .map(|(index, _)| {
            slots
                .get(index)
                .cloned()
                .flatten()
                .and_then(|(item, _, _)| runtime::ingredient_of(&item))
                .map_or(runtime::EMPTY_INGREDIENT, |row| row.name)
        })
        .collect();
    let id = runtime::food_id(food_type, &chosen);
    runtime::generated_foods().contains(&id).then_some(id)
}

/// `/sushigocrafting roller <pos>`: the readout line, [`roller_summary`].
pub(crate) fn readout(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    pos: [i32; 3],
) -> String {
    let Some(level) = command_level(&*host, invocation) else {
        return format!("{pos:?} is not a mod block entity.");
    };
    if !is_roller(host, level, pos) {
        return format!("{pos:?} is not a mod block entity.");
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return format!(
            "{ROLLER} at {} {} {}: no block entity",
            pos[0], pos[1], pos[2]
        );
    };
    let nbt = entity.data(&*host).unwrap_or_default();
    let selected = selected_name(&nbt);
    let weights = saved_weights(&nbt);
    let progress = saved_progress(&nbt);
    let slots = read_slots(host, &entity);
    let next = next_food(&selected, &slots);
    let borrowed: Vec<Option<(&str, u32, u32)>> = slots
        .iter()
        .map(|slot| {
            slot.as_ref()
                .map(|(item, count, amount)| (item.as_str(), *count, *amount))
        })
        .collect();
    let spices: Vec<Option<(&str, u32)>> = borrowed
        .iter()
        .skip(SLOTS)
        .map(|slot| slot.map(|(item, count, _)| (item, count)))
        .collect();
    roller_summary(
        pos,
        &selected,
        &borrowed[..SLOTS.min(borrowed.len())],
        &weights,
        progress,
        &spices,
        next.as_deref(),
    )
}

/// The block entity at `pos` if it is this mod's roller.
fn roller_entity(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
) -> Option<(LevelRef, [i32; 3], mod_api::BlockEntityRef)> {
    let pos = match invocation.argument("pos") {
        Some(mod_api::CommandArgumentValue::BlockPos(pos)) => *pos,
        _ => return None,
    };
    let level = command_level(&*host, invocation)?;
    if !is_roller(host, level, pos) {
        return None;
    }
    let entity = host.block_entity(level, pos)?;
    Some((level, pos, entity))
}

/// `/sushigocrafting roller_set <pos> <slot> <item> <amount>`: write a stack
/// into a slot (0..8) as a harness control, like `/setblock`.
pub(crate) fn set_slot(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    slot: i32,
    item: &str,
    amount: i32,
) {
    let Some((_level, _pos, entity)) = roller_entity(host, invocation) else {
        return;
    };
    let Ok(slot) = u32::try_from(slot) else {
        return;
    };
    if slot as usize >= MENU_SLOTS {
        return;
    }
    let amount = u32::try_from(amount.max(0)).unwrap_or(u32::MAX);
    let stack = if item == "minecraft:air" {
        None
    } else {
        stack_with_amount(&*host, item, 1, amount)
    };
    let _ = host.transaction(|host, tx| {
        entity
            .set_item_slot(host, tx, slot, stack.clone())
            .map_err(|_| ())?;
        Ok::<(), ()>(())
    });
}

/// `/sushigocrafting roller_weight <pos> <slot> <weight>`: set one saved
/// weight (0..4) as a harness control.
pub(crate) fn set_weight_command(
    host: &mut dyn ServerHost,
    invocation: &CommandInvocation,
    slot: i32,
    weight: i32,
) {
    let Some((_level, _pos, entity)) = roller_entity(host, invocation) else {
        return;
    };
    let Ok(slot) = usize::try_from(slot) else {
        return;
    };
    if slot >= SLOTS {
        return;
    }
    let Some(nbt) = entity.data(&*host) else {
        return;
    };
    let mut weights = saved_weights(&nbt);
    weights[slot] = u32::try_from(weight).unwrap_or(0).min(MAX_WEIGHT);
    let mut patch = Compound::new();
    write_weights(&mut patch, &weights);
    let _ = entity.merge_data(&mut *host, patch);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_container_is_the_eight_slot_menu_upstream_opens() {
        let container = container();
        assert_eq!(container.slots, 8, "six ingredients + two spices");
        for face in &container.faces {
            assert_eq!(face.len(), 8, "every face reaches all eight slots");
        }
        assert_eq!(container.menu.as_deref(), Some(MENU), "Titanium's openGui");
    }

    #[test]
    fn the_screen_puts_the_slots_where_upstreams_panel_does() {
        let screen = screen();
        assert_eq!((screen.width, screen.height), (176.0, 184.0));
        assert_eq!(screen.slots.len(), 8);
        assert_eq!(screen.slots[0], Some([138.0, 49.0]), "the first ingredient");
        assert_eq!(screen.slots[2], Some([78.0, 49.0]), "the rice");
        assert_eq!(screen.slots[5], Some([12.0, 77.0]), "the sixth");
        assert_eq!(screen.slots[6], Some([130.0, 76.0]), "the first spice");
        assert_eq!(screen.slots[7], Some([148.0, 76.0]), "the second spice");
        assert_eq!(screen.inventory_y, 102.0);
    }

    #[test]
    fn a_press_maps_to_the_button_upstream_would_send() {
        // The type buttons: 18x18 at 8 + i*20, 6.
        assert_eq!(button_at([10.0, 10.0], false), Some(Press::Type(0).id()));
        assert_eq!(button_at([50.0, 10.0], false), Some(Press::Type(2).id()));
        // The weight bar beside slot 0 is at 155, 48: 4x18.
        assert_eq!(
            button_at([156.0, 50.0], false),
            Some(
                Press::Weight {
                    slot: 0,
                    down: false
                }
                .id()
            )
        );
        assert_eq!(
            button_at([156.0, 50.0], true),
            Some(
                Press::Weight {
                    slot: 0,
                    down: true
                }
                .id()
            )
        );
        // The craft button at 148, 20.
        assert_eq!(button_at([150.0, 25.0], false), Some(CRAFT_ONE));
        assert_eq!(button_at([150.0, 25.0], true), Some(CRAFT_STACK));
        // Nothing there.
        assert_eq!(button_at([1.0, 1.0], false), None);
        assert_eq!(button_at([100.0, 100.0], false), None);
    }

    #[test]
    fn the_button_ids_round_trip() {
        for id in (TYPE_BASE..TYPE_BASE + FOOD_TYPES.len() as i32)
            .chain(WEIGHT_BASE..WEIGHT_BASE + SLOTS as i32 * 2)
            .chain([CRAFT_ONE, CRAFT_STACK])
        {
            let press = Press::of(id).unwrap_or_else(|| panic!("{id} is not a press"));
            assert_eq!(press.id(), id, "{press:?}");
        }
        assert_eq!(Press::of(0), None);
        assert_eq!(Press::of(1_000), None);
        assert_eq!(Press::of(CRAFT_ONE), Some(Press::Craft(1)));
        assert_eq!(Press::of(CRAFT_STACK), Some(Press::Craft(64)));
    }

    #[test]
    fn the_pointer_moves_from_the_top_at_weight_zero() {
        assert_eq!(weight_pointer_y(4), -1.0);
        assert_eq!(weight_pointer_y(0), 17.0);
        assert_eq!(weight_pointer_y(2), 8.0);
    }

    #[test]
    fn the_saved_state_defaults_to_the_first_type_and_no_weights() {
        let nbt = Compound::new();
        assert_eq!(selected_name(&nbt), "maki");
        assert_eq!(saved_weights(&nbt), vec![0; 6]);
        assert_eq!(saved_progress(&nbt), 0);
        let mut nbt = Compound::new();
        nbt.insert(KEY_SELECTED.into(), Tag::String("nigiri".into()));
        nbt.insert(KEY_WEIGHTS.into(), Tag::IntArray(vec![4, 9, -1]));
        nbt.insert(KEY_PROGRESS.into(), Tag::Int(3));
        assert_eq!(selected_name(&nbt), "nigiri");
        assert_eq!(
            saved_weights(&nbt),
            vec![4, 4, 0, 0, 0, 0],
            "clamped and padded"
        );
        assert_eq!(saved_progress(&nbt), 3);
        assert_eq!(derived_data(&nbt), [3, 3, 4, 4, 0, 0, 0, 0]);
    }

    #[test]
    fn the_roller_and_its_menu_are_named_after_the_mod() {
        assert_eq!(ROLLER, "sushigocrafting:roller");
        assert_eq!(ROLLER_TYPE, "roller");
        assert_eq!(MENU, "sushigocrafting:roller");
        assert_eq!(runtime::max_ingredients(), SLOTS);
        assert_eq!(runtime::FOOD_INGREDIENTS.len(), 16);
    }
}
