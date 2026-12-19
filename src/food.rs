//! The sushi foods' eating (`FoodItem`): the dynamic hunger, saturation and
//! effects a crafted food gives, read from its weights and spices.
//!
//! Every rule lives in [`crate::runtime`] (the ingredient table with its
//! effects, the weights' modifier, the food's hunger/saturation and the effect
//! pipeline); this file reads the used stack, calls them and applies the result
//! on the server. Upstream `FoodItem.finishUsingItem` computes `Info` and calls
//! `foodData.eat(hunger, saturation)` plus `addEffect` per instance; the port's
//! items carry a zero-value `minecraft:food`/`minecraft:consumable` pair, so the
//! game runs the eating animation and this hook adds the dynamic values.

use mod_api::{
    ActiveEffect, CommandSource, Hand, Host, HostSide, ItemStack, LivingEntityUseItemFinishEvent,
    LivingRef, PlayerRef, RandomSource, ServerHost, SoundSource, Tag,
};

use crate::runtime;

/// The `SushiDataComponent.FOOD_WEIGHTS` component: one int per slot.
const WEIGHTS: &str = crate::FOOD_WEIGHTS;
/// The `SushiDataComponent.FOOD_SPICES` component: a byte per consumed spice.
const SPICES: &str = crate::FOOD_SPICES;
/// The jar's three mob effects (`SushiContent.Effects`), declared by this
/// package's content. Acquired Taste and Small Bites act on a finished food;
/// Steady Hands is read by the cutting board ([`crate::board`]).
const ACQUIRED_TASTE: &str = "sushigocrafting:acquired_taste";
const SMALL_BITES: &str = "sushigocrafting:small_bites";

/// The rolled weights a finished food carries, in slot order.
fn stack_weights(stack: &ItemStack) -> Vec<i32> {
    let Some(components) = stack.components() else {
        return Vec::new();
    };
    match components.as_nbt().get(&WEIGHTS.into()) {
        Some(Tag::List(values)) => values
            .iter()
            .filter_map(|value| match value {
                Tag::Int(weight) => Some(*weight),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The consumed spice names a finished food carries, sorted so the effect
/// order is deterministic (Java iterates a `HashMap`; the modifiers commute
/// apart from one-tick truncation, recorded in `notes.md`).
fn stack_spices(stack: &ItemStack) -> Vec<String> {
    let Some(components) = stack.components() else {
        return Vec::new();
    };
    let Some(Tag::Compound(spices)) = components.as_nbt().get(&SPICES.into()) else {
        return Vec::new();
    };
    let mut names: Vec<String> = spices.keys().map(|key| key.to_string_lossy()).collect();
    names.sort();
    names
}

/// The `FoodItem.Info` of `stack`, `None` when it is not one of the generated
/// foods.
fn info(host: &dyn Host, stack: &ItemStack) -> Option<runtime::FoodInfo> {
    let item = stack.item().id(host);
    let (_, chosen) = runtime::food_from_id(&item)?;
    let spices = stack_spices(stack);
    let spices: Vec<&str> = spices.iter().map(String::as_str).collect();
    Some(runtime::food_info(&chosen, &stack_weights(stack), &spices))
}

/// `LivingEntityUseItemEvent.Finish` on the server: a finished generated food
/// feeds the acting player `(int) hunger` with the jar's saturation modifier,
/// applies its effects, then the two eating effects the jar reads there:
/// Acquired Taste adds more nutrition, Small Bites may give the remains back.
/// Effects the pin has no registry entry for are skipped; the foods' own table
/// stays in `runtime`.
pub(crate) fn finish(side: HostSide, event: &mut LivingEntityUseItemFinishEvent<'_>) {
    let HostSide::Server(host) = side else {
        return;
    };
    let Some(player) = host.players().acting_player() else {
        return;
    };
    let Some(info) = info(&*host, event.stack) else {
        return;
    };
    let _ = player.feed(host, info.hunger as i32, info.saturation);
    let living = host.living(player.entity());
    // The jar's FoodItem.finishUsingItem adds the effects before the two effect
    // listeners run, so the effects this very food gives are already on the
    // player when Acquired Taste and Small Bites read it.
    for effect in &info.effects {
        let Some(key) = host.effect_key(effect.effect) else {
            continue;
        };
        // AddIngredientEffect makes `new MobEffectInstance(effect, duration, level, false, false)`:
        // no ambient flag, no particles, no HUD icon (the five-argument constructor's visible
        // flag is also showIcon).
        let active = ActiveEffect::new(key, effect.duration, effect.amplifier, false, false, false);
        if let Some(living) = living {
            let _ = living.add_effect(host, &active);
        }
    }
    let Some(living) = living else {
        return;
    };
    // Acquired Taste: `eat(nutrition * (amplifier / 10), saturation * (amplifier / 10F))`
    // with `amplifier = instance.getAmplifier() + 1` (`AcquiredTasteEffect`).
    if let Some(effect) = active_effect(&*host, living, ACQUIRED_TASTE) {
        let (hunger, saturation) =
            runtime::acquired_taste(info.hunger as i32, info.saturation, effect.amplifier);
        if hunger > 0 || saturation > 0.0 {
            let _ = player.feed(host, hunger, saturation);
        }
    }
    // Small Bites: `nextInt(9) <= amplifier + 1` gives one of the food back,
    // with the jar's level-up sound (`SmallBitesEffect`).
    if let Some(effect) = active_effect(&*host, living, SMALL_BITES) {
        let roll = player
            .level(&*host)
            .and_then(|level| {
                level
                    .with_random(host, |random| random.next_int_bound(9).ok())
                    .flatten()
            })
            .map_or(0, |roll| u32::try_from(roll).unwrap_or(0));
        if runtime::small_bites_gives(effect.amplifier, roll) {
            give_back(host, player, event);
        }
    }
}

/// The active instance of the effect `id` on `living`, if it has it.
fn active_effect(host: &dyn Host, living: LivingRef, id: &str) -> Option<ActiveEffect> {
    let key = host.effect_key(id)?;
    living.effect(host, key)
}

/// Small Bites hands back one of the food being eaten (`SmallBitesEffect`,
/// whose jar description is "A chance to give you back the food you are
/// eating"). It goes into a free inventory slot through the tracked slot write:
/// a write to the hand is raced by the client's own use prediction and reads
/// back one short (measured), and an inventory give merges into the hand for
/// the same loss.
fn give_back(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    event: &mut LivingEntityUseItemFinishEvent<'_>,
) {
    let mut stack = event.stack.clone();
    if stack.set_count(1).is_err() {
        return;
    }
    let slot = player
        .inventory_slots(&*host)
        .and_then(|slots| (0..36).find(|slot| slots.iter().all(|(taken, _)| taken != slot)));
    let given = match slot {
        Some(slot) => player.set_inventory_slot(host, slot, Some(stack)).is_ok(),
        None => player.give_stack(host, stack).is_ok(),
    };
    if !given {
        return;
    }
    player.play_sound(
        host,
        "minecraft:entity.player.levelup",
        SoundSource::Players,
        0.2,
        1.0,
    );
}

/// `/sushigocrafting food`: the held stack's `Info` as one parsed line, for a
/// player and the harness (upstream has no command).
pub(crate) fn readout(host: &mut dyn ServerHost) -> String {
    let Some(player) = host.players().acting_player() else {
        return "sushigocrafting:food no player".to_owned();
    };
    let Some(living) = host.living(player.entity()) else {
        return "sushigocrafting:food no player".to_owned();
    };
    let Some(stack) = living.hand_item(&*host, Hand::Main) else {
        return "sushigocrafting:food held=none".to_owned();
    };
    let item = stack.item().id(&*host);
    let Some(info) = info(&*host, &stack) else {
        return format!("sushigocrafting:food held={item} not_a_food");
    };
    let effects: Vec<String> = info
        .effects
        .iter()
        .map(|effect| format!("{}:{}:{}", effect.effect, effect.duration, effect.amplifier))
        .collect();
    let effects = if effects.is_empty() {
        "none".to_owned()
    } else {
        effects.join(",")
    };
    format!(
        "sushigocrafting:food held={item} hunger={:.3} saturation={:.3} effects={effects}",
        info.hunger, info.saturation
    )
}

/// `/sushigocrafting food_set <level> <saturation>`: stand the running player at
/// an exact food bar (a harness control, like `clicks`/`tank`/`roller_set`, so a
/// leg can assert an eating delta from a known baseline).
pub(crate) fn set_food(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    level: i32,
    saturation: f32,
) -> String {
    let CommandSource::Player { player, .. } = source else {
        return "sushigocrafting:food_set runs as a player".to_owned();
    };
    let player = *player;
    let level = level.clamp(0, 20);
    let saturation = saturation.clamp(0.0, level as f32);
    let ok = player.set_food_level(host, level) && player.set_saturation(host, saturation);
    format!("sushigocrafting:food_set level={level} saturation={saturation:.3} ok={ok}")
}
