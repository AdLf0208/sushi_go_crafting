//! The jar's two global loot modifiers as the pin's `loot_drops` hook.
//!
//! `data/neoforge/loot_modifiers/global_loot_modifiers.json` lists
//! `sushigocrafting:grass_seeds` and `sushigocrafting:item_amount`, so both run on
//! every loot roll: the first replaces a grass break's wheat seeds with one
//! weighted seed, keeping the count; the second gives every rolled `AmountItem`
//! stack its random amount (`AmountItem.random(null, level)`).
//!
//! At the pin `loot_drops` is the global-loot-modifier step of a block's, mob's or
//! player-use drop (the hook's own doc names NeoForge's global loot modifiers),
//! drawing from the level's own random stream. A container's fill is the separate
//! `container_loot_filled` hook ([`container_filled`]): it hands a read-only level
//! host, so that stream is the port's own, seeded from the fill's context.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use mod_api::{
    ContainerLootFilledEvent, ItemStack, LevelRef, LootDropsEvent, RandomSource, ServerHost,
};

use crate::board::{amount_stack, amount_stack_of, item_key};
use crate::runtime::{self, Amount};

/// The twelve `AmountItem` keys, resolved at registration: the
/// `container_loot_filled` hook gets a read-only level host that cannot name an
/// item id, so the match is on the key `ItemStack::item` returns.
static AMOUNT_KEYS: OnceLock<Vec<(mod_api::ItemKey, Amount)>> = OnceLock::new();

/// How many container fills this game has rolled: the pin gives the hook no
/// level random stream, so the fill's own stream is seeded from its context and
/// this ordinal (two fills of one chest then differ, as Java's would).
static FILLS: AtomicU64 = AtomicU64::new(0);

/// Resolve the `AmountItem` table for the container hook (`Hooks::register`).
pub(crate) fn resolve_amount_keys(registrar: &mut dyn mod_api::Registrar) {
    let keys = runtime::AMOUNT_ITEMS
        .iter()
        .map(|(id, amount)| (registrar.item_key(id), *amount))
        .collect();
    let _ = AMOUNT_KEYS.set(keys);
}

/// The `container_loot_filled` body: `ItemAmountLootModifier` on a container's
/// rolled list. `grass_seeds` only ever acts on a broken block's drops, so
/// this half is the AmountItem roll alone, drawn from the fill's own stream
/// (the pin's read-only level host has none to advance).
pub(crate) fn container_filled(
    _level: &dyn mod_api::LevelHost,
    event: &mut ContainerLootFilledEvent<'_>,
) {
    let Some(amounts) = AMOUNT_KEYS.get() else {
        return;
    };
    if event.drops.is_empty() {
        return;
    }
    let context = event.context;
    let fill = FILLS.fetch_add(1, Ordering::Relaxed);
    let seed = runtime::container_loot_seed(
        context.table,
        context.dimension,
        context.origin,
        context.opener,
        fill,
    );
    let bounds: Vec<Option<Amount>> = event
        .drops
        .iter()
        .map(|stack| {
            amounts
                .iter()
                .find(|(key, _)| *key == stack.item())
                .map(|(_, amount)| *amount)
        })
        .collect();
    for (stack, amount) in event
        .drops
        .iter_mut()
        .zip(runtime::container_amounts(&bounds, seed))
    {
        let Some(amount) = amount else {
            continue;
        };
        if let Some(replacement) = amount_stack_of(stack.item(), amount) {
            *stack = replacement;
        }
    }
}

/// The `loot_drops` body: the seeded grass drops, then the AmountItem amounts.
pub(crate) fn drops(host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
    let context = *event.context;
    let Some(level) = host.level(context.dimension) else {
        return;
    };
    // `grass_seeds`' condition: the broken block is one of the jar's four.
    let grass = context
        .block
        .is_some_and(|(_, state)| runtime::seed_loot_applies(&state.block().id(&*host)));
    for stack in event.drops.iter_mut() {
        let id = stack.item().id(&*host);
        if grass && id == runtime::WHEAT_SEEDS {
            // `SeedsLootModifier.doApply`: one weighted pick, the count kept.
            let count = stack.count();
            let Some(roll) = next_int(level, host, runtime::SEED_LOOT_TOTAL) else {
                continue;
            };
            let Some(key) = item_key(&*host, runtime::seed_pick(roll)) else {
                continue;
            };
            if let Some(replacement) = ItemStack::new(key, count) {
                *stack = replacement;
            }
        } else if let Some(amount) = runtime::amount_item(&id) {
            // `ItemAmountLootModifier.doApply`: `AmountItem.random(null, level)`.
            let span = amount.max.saturating_sub(amount.min).max(1);
            let Some(roll) = next_int(level, host, span) else {
                continue;
            };
            let rolled = runtime::cut_amount(amount, roll);
            if let Some(replacement) = amount_stack(&*host, &id, rolled) {
                *stack = replacement;
            }
        }
    }
}

/// One `nextInt(bound)` from the level's own stream, as Java draws it: the
/// stream advances once and the level keeps the new state.
fn next_int(level: LevelRef, host: &mut dyn ServerHost, bound: u32) -> Option<u32> {
    let bound = i32::try_from(bound).unwrap_or(i32::MAX);
    level
        .with_random(&mut *host, |random| random.next_int_bound(bound).ok())
        .flatten()
        .map(|roll| u32::try_from(roll).unwrap_or(0))
}
