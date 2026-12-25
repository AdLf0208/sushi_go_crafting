//! Sushi Go Crafting for Horizon — slice 1: the cutting board, one flat SDK package.
//!
//! Ported from Sushi Go Crafting 1.21-0.6.7 (`Buuz135/SushiGoCrafting`, MIT); see
//! [`FINDINGS.md`](https://github.com/Buuz135/SushiGoCrafting) for the behaviour read
//! from the jar and the upstream repository, and `notes.md` for the hook map, the gaps
//! and the migration to the SDK format.
//!
//! [`runtime`] is the pure truth — the jar's six recipes, the knife-stroke state machine,
//! the amount roll, the insertion rule, the placement yaw mapping and the readout line —
//! and is byte-identical to the retired `.hnmod` port's `runtime.rs`. [`board`] is the
//! glue: a block Part (the click and the placement state), the block entity type and the
//! one-slot container declarations, the saved stroke count, and the `/sushigocrafting`
//! commands. `assets/` and `data/` are the carried content; the whole mod is this one
//! `.hmod`.
//!
//! # Where the retired container's hooks went
//!
//! The 2026-11-17 mod-API merge (#16941, launcher >= 0.2.70) retired `.hnmod`: the plan,
//! the injection points and the per-hook helper files are gone, and a hook is a typed
//! method or, for a moment that belongs to one object, a Part. The mapping is:
//!
//! | `.hnmod` hook (API) | here |
//! |---|---|
//! | `component_types` (65) | [`Hooks::component_types`] |
//! | `block_entity` (15) | the block entity **type** declared in [`Hooks::register`] |
//! | `block_entity_container` (16) | [`Registrar::block_container`] in [`Hooks::register`] |
//! | `state_for_placement` (76) | [`board::BoardPart::state_for_placement`] (a `BlockPart`) |
//! | `right_click_block` (21) | [`board::BoardPart::use_item_on`] / `use_without_item` |
//! | `register_commands` (8) | [`Hooks::register_commands`] |
//! | `perform_command` (8) | [`Hooks::run_mod_command`], on typed arguments |
//! | the `content_root` injection (AE2 pattern) | gone: one flat `.hmod` carries `assets/` and `data/` itself |

pub mod avocado;
pub mod barrel;
pub mod board;
pub mod combine;
pub mod cooler;
pub mod crops;
pub mod fish;
pub mod food;
pub mod loot;
pub mod rice_cooker;
pub mod roller;
pub mod runtime;

use mod_api::{
    self, ComponentTypesEvent, Flow, Hooks, RegisterCommandsEvent, Registrar, RegistrationContext,
    RunModCommandEvent, ServerHost,
};

/// The registered component type of a finished food's per-slot weights
/// (`SushiDataComponent.FOOD_WEIGHTS`: a list of ints).
pub(crate) const FOOD_WEIGHTS: &str = "sushigocrafting:food_weights";
/// The registered component type of a finished food's spices
/// (`SushiDataComponent.FOOD_SPICES`: a compound of the consumed spice names).
pub(crate) const FOOD_SPICES: &str = "sushigocrafting:food_spices";

/// One menu slot for a screen: its top-left position, with no empty-slot icon
/// (`Screen::slots` holds `Option<[f32; 2]>` since `ee172b7`; every machine
/// here draws a plain slot).
pub(crate) fn screen_slot(position: [f32; 2]) -> [f32; 2] {
    position
}

/// The placer's yaw in degrees for the four-way facing: a player's view
/// angle, or a directional placer's direction mapped onto the same convention
/// (a block faces its placer, so a direction is read as the look direction).
/// `PlacementContext` keeps these on `PlacementSource` since `c666da0`.
pub(crate) fn placement_yaw(context: &mod_api::PlacementContext) -> f32 {
    match context.source {
        mod_api::PlacementSource::Player { yaw, .. } => yaw,
        mod_api::PlacementSource::Directional { direction } => match direction {
            mod_api::Direction::East => 270.0,
            mod_api::Direction::West => 90.0,
            mod_api::Direction::South => 0.0,
            mod_api::Direction::North => 180.0,
            _ => 0.0,
        },
        _ => 0.0,
    }
}

/// The mod has no per-session state: a board's whole state is its block entity's slot and
/// saved stroke count, and the recipe table is a constant.
#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Declare the board and the fermentation barrel: their block entity types (one block
    /// entity each, starting from an empty compound), their containers, the barrel's tank, and
    /// the Parts that answer the placement state, the click, the tick and the screen.
    fn register(&self, registrar: &mut dyn Registrar, _cx: &RegistrationContext) {
        let block = registrar.block_key(board::BOARD);
        registrar.block_container(&block, board::container());
        // A refusal is the game's to report at load: without the type the board keeps no
        // storage, and the click and the readout then find nothing.
        let kind = board::declare(registrar);
        // `block_entity_part` also puts the block half on the block: the click, the
        // placement state and the renderer are one Part.
        if let Err(error) = registrar.block_entity_part(&kind, board::BoardPart) {
            _cx.refuse(&error.to_string());
        }

        let barrel = registrar.block_key(barrel::BARREL);
        registrar.block_container(&barrel, barrel::container());
        registrar.block_fluids(&barrel, barrel::tanks());
        // One Part on the block entity type: `block_entity_part` also puts its block half on
        // every block of the type, which is what makes the bucket click reach it as well as the
        // tick and the screen. A `block_part` call for the same type as well attaches it twice
        // and the engine refuses the whole package.
        let kind = barrel::declare(registrar);
        if let Err(error) = registrar.block_entity_part(&kind, barrel::BarrelPart) {
            _cx.refuse(&error.to_string());
        }

        let cooker = registrar.block_key(rice_cooker::COOKER);
        registrar.block_container(&cooker, rice_cooker::container());
        registrar.block_fluids(&cooker, rice_cooker::tanks());
        let kind = rice_cooker::declare(registrar);
        if let Err(error) = registrar.block_entity_part(&kind, rice_cooker::CookerPart) {
            _cx.refuse(&error.to_string());
        }

        let cooler = registrar.block_key(cooler::COOLER);
        registrar.block_container(&cooler, cooler::container());
        let kind = cooler::declare(registrar);
        if let Err(error) = registrar.block_entity_part(&kind, cooler::CoolerPart) {
            _cx.refuse(&error.to_string());
        }

        let roller = registrar.block_key(roller::ROLLER);
        registrar.block_container(&roller, roller::container());
        let kind = roller::declare(registrar);
        if let Err(error) = registrar.block_entity_part(&kind, roller::RollerPart) {
            _cx.refuse(&error.to_string());
        }

        // The jar's two fish: general entity types (the pin's own family) with
        // this port's tick attached.
        if let Err(error) = fish::declare(registrar) {
            _cx.refuse(&error);
        }

        // The fish's items: a bucket pours its fish into water, a spawn egg
        // places it. One Part on each of the four, switching on the item.
        for item in [
            "sushigocrafting:shrimp_bucket",
            "sushigocrafting:tuna_bucket",
            "sushigocrafting:shrimp_spawn_egg",
            "sushigocrafting:tuna_spawn_egg",
        ] {
            let key = registrar.item_key(item);
            registrar.item_part(key, fish::FishItemPart);
        }

        // The jar's code-defined `combine_amount` crafting recipe: the cap
        // table is resolved here because the recipe callbacks are pure and
        // have no host to look an item id up with.
        let caps = runtime::AMOUNT_ITEMS
            .iter()
            .map(|(id, amount)| (registrar.item_key(id), *id, amount.max_combine))
            .collect();
        registrar.register_crafting_recipe_serializer(
            combine::SERIALIZER,
            combine::CombineAmount::new(caps),
        );

        // The `item_amount` modifier on container loot matches the same table
        // by key: the `container_loot_filled` hook's level host cannot name an
        // item id.
        loot::resolve_amount_keys(registrar);

        // The generated foods' tooltip (the jar's `FoodItem.appendHoverText`):
        // registered for `minecraft:food`, the component every generated food
        // carries, and it answers nothing for another item.
        let appender = std::sync::Arc::new(food::FoodTooltip);
        let placement = mod_api::TooltipPlacement::BeforeAll;
        registrar.register_tooltip_appender("minecraft:food", placement, appender);

        // The avocado tree's leaves: the stage-2 harvest and the stage-1
        // ripening. The sapling's growth is the `block_grow_feature` hook below,
        // which needs no Part.
        let leaves = registrar.block_key(avocado::LEAVES);
        registrar.block_part(leaves, avocado::LeavesPart);
        // Its bone meal (`AvocadoLeavesBlock` implements `BonemealableBlock`).
        registrar.block_part(leaves, avocado::LeavesBonemealPart);

        // The rice crop's compiled halves: `WaterCropBlock`'s water-only
        // placement and its dirt ground (`CustomCropBlock`'s predicate).
        let rice = registrar.block_key(crops::RICE_CROP);
        registrar.block_part(rice, crops::RiceCropPart);

        // The rice seeds' click: the same two rules answered on the item, where
        // the client's dry-run prediction sees them (it does not dispatch a
        // block Part), so a refused click keeps the seed.
        let seeds = registrar.item_key("sushigocrafting:rice_seeds");
        registrar.item_part(seeds, crops::RiceSeedPart);

        // Every crop's bone meal: the jar's `getBonemealAgeIncrease` / 3 and
        // its capped growth (`CustomCropBlock` on all five, the rice crop's
        // `WaterCropBlock` included).
        for crop in crops::CROPS {
            let block = registrar.block_key(crop);
            registrar.block_part(block, crops::BonemealPart);
        }
    }

    /// Before content loads: register `sushigocrafting:amount`, the `AmountItem`
    /// component, so a cut's stack carries it through saves and the network and the game
    /// knows its type (an unregistered component is kept as an unknown entry and does not
    /// survive to the client — measured in game, `notes.md` deviation 3).
    fn component_types(&self, _cx: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.push(board::AMOUNT.to_owned());
        event.types.push(FOOD_WEIGHTS.to_owned());
        event.types.push(FOOD_SPICES.to_owned());
    }

    /// `/sushigocrafting board|clicks <x> <y> <z>`: the readout and the harness's stroke
    /// setter. Upstream registers no commands of its own.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        board::declare_commands(event);
        fish::declare_commands(event);
    }

    /// The command bodies. The dispatcher has already parsed and resolved every argument,
    /// so nothing here splits a line; the readout text is the retired port's, byte for
    /// byte, because the existing in-game assertions match on it.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals.first().map(String::as_str) != Some(board::COMMAND) {
            return Flow::Continue;
        }
        let line = board::run_command(host, event.source, event.command);
        board::feedback(host, &line);
        Flow::Cancel
    }

    /// A use of an item ran its time: a finished sushi food feeds the player
    /// the jar's dynamic hunger and saturation and applies its effects.
    fn living_entity_use_item_finish(
        &self,
        side: mod_api::HostSide,
        event: &mut mod_api::LivingEntityUseItemFinishEvent<'_>,
    ) {
        food::finish(side, event);
    }

    /// A block broke: the cooler box's contents ride its dropped item as vanilla's
    /// `minecraft:block_entity_data` (upstream saves its custom tile component).
    fn block_drops(
        &self,
        level: &dyn mod_api::LevelHost,
        event: &mut mod_api::BlockDropsEvent<'_>,
    ) -> Flow {
        cooler::block_drops(level, event)
    }

    /// A break or a death rolled its drops: the jar's two global loot modifiers
    /// (`grass_seeds`, `item_amount`) act on them, as NeoForge's modifier step does.
    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut mod_api::LootDropsEvent<'_>) {
        loot::drops(host, event);
    }

    /// A container's loot was rolled: the jar's `item_amount` modifier gives
    /// every `AmountItem` stack its random amount (the `grass_seeds` half names a
    /// broken block, which a container fill is not).
    fn container_loot_filled(
        &self,
        level: &dyn mod_api::LevelHost,
        event: &mut mod_api::ContainerLootFilledEvent<'_>,
    ) {
        loot::container_filled(level, event);
    }

    /// A sapling is about to grow: this package's avocado sapling grows the
    /// jar's `sushigocrafting:avocado_tree` instead of its oak template's tree.
    fn block_grow_feature(
        &self,
        level: &mut dyn mod_api::LevelRandomHost,
        event: &mut mod_api::BlockGrowFeatureEvent<'_>,
    ) -> Flow {
        avocado::grow_feature(level, event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The engine refuses a package that attaches one Part type to one block twice, or that
    /// names a block entity type it did not declare. This runs the port's own `register`
    /// through the SDK's registration path, so the assertion is the engine's own verdict
    /// (`industrialforegoing`'s test): with the barrel's Part attached by `block_part` *and*
    /// `block_entity_part`, it answered "… is attached to … twice".
    #[test]
    fn the_engine_accepts_every_part_of_this_package() {
        let category = |_: &str| false;
        let position = |_: &str| None;
        let schema = mod_api::__private::RuleSchema {
            category: &category,
            position: &position,
            rule_count: 0,
        };
        let mods = vec![mod_api::ModEntry::new("sushigocrafting", Box::new(Mod))];
        // The general entity declarations are phase-owned: install the
        // dispatch backend first, then scope this thread to the registration
        // phase the loader runs `register` in.
        mod_api::__private::initialize().unwrap();
        let _phase =
            mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::Registration);
        let refused =
            mod_api::__private::install_parts(&mods, &schema, |_: &mod_api::DimensionSettings| {
                false
            });
        assert!(
            refused.is_ok(),
            "the engine refuses this package: {refused:?}"
        );
    }
}
