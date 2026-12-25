//! The jar's two fish, `ShrimpEntity` and `TunaEntity`, as the pin's general
//! entity types.
//!
//! A general entity is a game-owned row with no family behaviour of its own
//! (`docs/design/mod-api/general-entity-types.md`): this module declares both
//! types, keeps each row's own state in an attachment (health, air, swim
//! target - what the Java entities keep in fields), ticks it in
//! `general_entity_tick` (a swim in water, a flop in air, the water animals'
//! air supply, and the jar's entity loot on death), and reads it back in
//! `/sushigocrafting fish`.
//!
//! What the pin cannot give the fish is recorded in `notes.md`: there is no
//! general-entity draw route (the renderer), no player attack route to a
//! general row (so the fish dies of its own drying, as a vanilla fish out of
//! water does), and no natural spawning for a general type.

use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentHolder, AttachmentQueries, AttachmentType, Command,
    Compound, EntityPart, EntityRef, EntitySpawn, GameMode, GeneralEntityCategory,
    GeneralEntityTickEvent, GeneralSavePolicy, Holder, Host, HostSide, HostTransaction,
    InteractionResult, ItemPart, ItemPlace, ItemResource, ItemStack, LevelRef, RandomSource,
    RegisterCommandsEvent, Registrar, ServerHost, SpawnBody, Tag, UseOnEvent,
};

use crate::board::item_key;
use crate::runtime::{
    FISH_DROWN_DAMAGE, FISH_MAX_AIR, FISH_MAX_HEALTH, Fish, bucket_fish, bucket_pours_into,
    egg_may_spawn, egg_spawn_pos, fish_air, fish_drops, flop_offset, spawn_egg_fish, swim_velocity,
    wander_target,
};

/// The shrimp (`SushiContent.EntityTypes.SHRIMP`).
pub(crate) const SHRIMP: &str = "sushigocrafting:shrimp";
/// The tuna (`SushiContent.EntityTypes.TUNA`).
pub(crate) const TUNA: &str = "sushigocrafting:tuna";

/// Both fish's box: `EntityType.Builder … .sized(0.7F, 0.4F)`
/// (`SushiContent.EntityTypes`).
pub(crate) const FISH_WIDTH: f64 = 0.7;
pub(crate) const FISH_HEIGHT: f64 = 0.4;
/// `clientTrackingRange(4)`.
const TRACKING_CHUNKS: i32 = 4;
/// The standard entity update interval.
const UPDATE_INTERVAL: i32 = 3;

/// The swim speed of the port's tick, in blocks a tick: a general entity has
/// no goal AI, so the fish's motion is the port's own, slow like a fish's.
const SWIM_SPEED: f64 = 0.02;
/// How far the wander goes from where the fish was put.
const WANDER_RADIUS: f64 = 1.0;
/// Ticks between two wander picks.
const WANDER_TICKS: u32 = 40;
/// Ticks between two flops on land.
const FLOP_TICKS: u32 = 10;
/// How far one flop moves it.
const FLOP_REACH: f64 = 0.05;
/// How near a `/sushigocrafting fish` position a fish is read.
const READOUT_RADIUS: f64 = 8.0;

/// One fish's own state: what `ShrimpEntity`/`TunaEntity` keep in fields.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FishState {
    /// The entity type's id (`sushigocrafting:shrimp`).
    pub kind: String,
    pub health: f32,
    pub air: i32,
    /// Where it was first ticked: the swim wanders around here, so it stays
    /// in the water it was put in.
    pub home: [f64; 3],
    /// Where the current swim goes.
    pub target: [f64; 3],
    /// Ticks it has moved, so the wander and the flop keep a cadence.
    pub moves: u32,
}

impl FishState {
    fn new(kind: &str, at: [f64; 3]) -> Self {
        Self {
            kind: kind.to_owned(),
            health: FISH_MAX_HEALTH,
            air: FISH_MAX_AIR,
            home: at,
            target: at,
            moves: 0,
        }
    }

    /// Whether it names one of this package's kinds (a state of another mod's
    /// entity, or the empty default, is not ours).
    fn is_fish(&self) -> bool {
        Fish::of(&self.kind).is_some()
    }
}

/// The per-fish attachment key (`sushigocrafting:fish`): saved with the entity,
/// not synced (nothing on the client reads it).
pub(crate) static FISH: AttachmentType<FishState> = AttachmentType {
    namespace: "sushigocrafting",
    name: "fish",
    default: || FishState {
        kind: String::new(),
        health: 0.0,
        air: 0,
        home: [0.0; 3],
        target: [0.0; 3],
        moves: 0,
    },
    codec: Some(AttachmentCodec {
        encode: encode_fish,
        decode: decode_fish,
    }),
    copy_on_death: false,
    sync: false,
};

fn encode_fish(state: &FishState) -> Result<Compound, AttachmentError> {
    let mut out = Compound::new();
    out.insert("kind".into(), Tag::String(state.kind.as_str().into()));
    out.insert("health".into(), Tag::Float(state.health.to_bits()));
    out.insert("air".into(), Tag::Int(state.air));
    out.insert(
        "home".into(),
        Tag::List(state.home.map(|v| Tag::Double(v.to_bits())).to_vec()),
    );
    out.insert(
        "target".into(),
        Tag::List(state.target.map(|v| Tag::Double(v.to_bits())).to_vec()),
    );
    out.insert(
        "moves".into(),
        Tag::Int(i32::try_from(state.moves).unwrap_or(i32::MAX)),
    );
    Ok(out)
}

fn decode_fish(data: &Compound) -> Result<FishState, AttachmentError> {
    let kind = match data.get(&"kind".into()) {
        Some(Tag::String(kind)) => kind.to_string_lossy(),
        _ => return Err(AttachmentError::Decode),
    };
    let health = match data.get(&"health".into()) {
        Some(Tag::Float(bits)) => f32::from_bits(*bits),
        _ => return Err(AttachmentError::Decode),
    };
    let air = match data.get(&"air".into()) {
        Some(Tag::Int(air)) => *air,
        _ => return Err(AttachmentError::Decode),
    };
    let home = decode_doubles(data, "home")?;
    let target = decode_doubles(data, "target")?;
    let moves = match data.get(&"moves".into()) {
        Some(Tag::Int(moves)) => u32::try_from(*moves).unwrap_or(0),
        _ => return Err(AttachmentError::Decode),
    };
    Ok(FishState {
        kind,
        health,
        air,
        home,
        target,
        moves,
    })
}

fn decode_doubles(data: &Compound, key: &str) -> Result<[f64; 3], AttachmentError> {
    let Some(Tag::List(values)) = data.get(&key.into()) else {
        return Err(AttachmentError::Decode);
    };
    let mut out = [0.0f64; 3];
    if values.len() != 3 {
        return Err(AttachmentError::Decode);
    }
    for (slot, value) in values.iter().enumerate() {
        let Tag::Double(bits) = value else {
            return Err(AttachmentError::Decode);
        };
        out[slot] = f64::from_bits(*bits);
    }
    Ok(out)
}

/// The fish's Part: the general row's authoritative tick.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FishPart;

#[mod_api::horizon_part]
impl EntityPart for FishPart {
    fn general_entity_tick(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GeneralEntityTickEvent<'_>,
    ) {
        tick(host, event.kind, event.entity);
    }
}

/// Declare both types and attach [`FishPart`] to each. An error is the
/// registration's own, refused through the context by the caller.
pub(crate) fn declare(registrar: &mut dyn Registrar) -> Result<(), String> {
    for (fish, id) in [(Fish::Shrimp, SHRIMP), (Fish::Tuna, TUNA)] {
        registrar
            .declare_general_entity(
                fish_path(fish),
                GeneralEntityCategory::WaterCreature,
                FISH_WIDTH,
                FISH_HEIGHT,
                GeneralSavePolicy::Save,
                true,
                TRACKING_CHUNKS,
                UPDATE_INTERVAL,
                1,
                &[],
            )
            .map_err(|error| format!("{}: {error:?}", fish.id()))?;
        registrar.entity_part(id, FishPart);
    }
    Ok(())
}

/// The declaration path of a fish, in this mod's namespace.
fn fish_path(fish: Fish) -> &'static str {
    match fish {
        Fish::Shrimp => "shrimp",
        Fish::Tuna => "tuna",
    }
}

/// The jar's command surface: `/sushigocrafting fish <x> <y> <z>` and the
/// harness spawner `/sushigocrafting fish_spawn <x> <y> <z> <kind>`.
pub(crate) fn declare_commands(event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .push(Command::new("sushigocrafting fish <pos:block_pos>"));
    event.commands.push(Command::new(
        "sushigocrafting fish_spawn <pos:block_pos> <kind:word>",
    ));
}

/// The harness spawn: one fish through the pin's general insertion path
/// (`LevelRef::spawn_entity` with `SpawnBody::General`), which is what a mod's
/// spawn goes through - vanilla's `/summon` does not make general rows. Like
/// `clicks`/`tank`/`cooler_set`, this is a harness control upstream does not
/// have; it answers with the spawned id and handle, or why not.
pub(crate) fn spawn(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    kind: &str,
) -> String {
    let id = if kind.contains(':') {
        kind.to_owned()
    } else {
        format!("sushigocrafting:{kind}")
    };
    let Some(fish) = Fish::of(&id) else {
        return format!("unknown fish {kind}: name shrimp or tuna");
    };
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ];
    match level.spawn_entity(host, fish.id(), at, &EntitySpawn::new(SpawnBody::General)) {
        Some(entity) => format!(
            "spawned {} at {} {} {} id={}",
            fish.id(),
            pos[0],
            pos[1],
            pos[2],
            entity.id()
        ),
        None => format!("the level refused to spawn {}", fish.id()),
    }
}

/// The readout of the fish nearest a position: its kind, health, air and
/// whether it stands in water.
pub(crate) fn readout(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let none = || format!("no fish at {} {} {}", pos[0], pos[1], pos[2]);
    let centre = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ];
    let Ok(query) = host.query(&FISH) else {
        return none();
    };
    let mut nearest: Option<(f64, EntityRef, FishState)> = None;
    for row in query.iter() {
        let Ok(row) = row else { continue };
        let AttachmentHolder::Entity(entity) = row.holder else {
            continue;
        };
        let Some(at) = entity.position(&*host) else {
            continue;
        };
        let distance = ((at[0] - centre[0]).powi(2)
            + (at[1] - centre[1]).powi(2)
            + (at[2] - centre[2]).powi(2))
        .sqrt();
        if distance > READOUT_RADIUS {
            continue;
        }
        if nearest.as_ref().is_none_or(|(best, _, _)| distance < *best) {
            nearest = Some((distance, entity, (*row.value).clone()));
        }
    }
    let Some((_, entity, state)) = nearest else {
        return none();
    };
    let Some(at) = entity.position(&*host) else {
        return none();
    };
    let in_water = entity
        .level(&*host)
        .is_some_and(|level| water_at(&*host, level, at));
    format!(
        "{} at {} {} {} health={:.2} air={} water={}",
        state.kind,
        at[0].floor() as i32,
        at[1].floor() as i32,
        at[2].floor() as i32,
        state.health,
        state.air,
        in_water
    )
}

/// One general row's tick: the air supply, the death and its loot, and the swim
/// or the flop.
fn tick(host: &mut dyn ServerHost, kind: &str, entity: EntityRef) {
    let Some(fish) = Fish::of(kind) else { return };
    let Some(position) = entity.position(&*host) else {
        return;
    };
    let Some(level) = entity.level(&*host) else {
        return;
    };
    let in_water = water_at(&*host, level, position);
    let holder = Holder::Entity(entity.id());
    let Ok(mut state) = FISH.get(host, holder) else {
        return;
    };
    if !state.is_fish() {
        state = FishState::new(fish.id(), position);
    }
    let (air, drying) = fish_air(state.air, in_water);
    state.air = air;
    if drying {
        state.health -= FISH_DROWN_DAMAGE;
    }
    if state.health <= 0.0 {
        drop_loot(host, level, fish, position);
        let _ = FISH.remove(host, holder);
        let _ = entity.discard(host);
        return;
    }
    state.moves = state.moves.wrapping_add(1);
    let next = if in_water {
        if state.moves % WANDER_TICKS == 0
            && let Some(rolls) = level.with_random(host, |random| {
                [
                    random.next_double(),
                    random.next_double(),
                    random.next_double(),
                ]
            })
        {
            state.target = wander_target(state.home, rolls, WANDER_RADIUS);
        }
        let step = swim_velocity(position, state.target, SWIM_SPEED);
        [
            position[0] + step[0],
            position[1] + step[1],
            position[2] + step[2],
        ]
    } else if state.moves % FLOP_TICKS == 0 {
        let rolls = level.with_random(host, |random| {
            [
                random.next_double() * 2.0 - 1.0,
                random.next_double() * 2.0 - 1.0,
            ]
        });
        let offset = flop_offset(rolls.unwrap_or([0.0; 2]), FLOP_REACH);
        [
            position[0] + offset[0],
            position[1] + offset[1],
            position[2] + offset[2],
        ]
    } else {
        position
    };
    if next != position {
        let _ = entity.teleport_to(host, next, None);
    }
    let _ = FISH.set(host, holder, state);
}

/// Whether the fluid in the fish's feet block is water: `LevelHost::fluid_state`
/// (the pin's `entity_is_in_water` answers nothing for a general row).
fn water_at(host: &dyn Host, level: LevelRef, position: [f64; 3]) -> bool {
    let at = [
        position[0].floor() as i32,
        position[1].floor() as i32,
        position[2].floor() as i32,
    ];
    level
        .fluid_state(host, at)
        .is_some_and(|fluid| !fluid.is_empty() && fluid.fluid.id(host) == "minecraft:water")
}

/// The jar's entity loot: its table's stacks as item entities at the fish, on
/// the level's own random (the port's loot tables are pure runtime rows).
fn drop_loot(host: &mut dyn ServerHost, level: LevelRef, fish: Fish, position: [f64; 3]) {
    let chance = level
        .with_random(host, |random| random.next_double())
        .unwrap_or(1.0);
    for (id, count) in fish_drops(fish, chance) {
        let Some(item) = item_key(&*host, id) else {
            continue;
        };
        let Some(stack) = mod_api::ItemStack::new(item, count) else {
            continue;
        };
        let _ = level.spawn_item(host, position[0], position[1], position[2], stack, 10);
    }
}

// ---------------------------------------------------------------------------
// The fish's items: the buckets and the spawn eggs
// ---------------------------------------------------------------------------

/// The fish buckets and spawn eggs' Part: a bucket pours its fish into water,
/// a spawn egg places it beside the clicked face.
pub(crate) struct FishItemPart;

#[mod_api::horizon_part]
impl ItemPart for FishItemPart {
    /// `MobBucketItem.use` / `SpawnEggItem.useOn`. The client answers nothing:
    /// its own prediction of these items spawns no general row, and the
    /// server's answer is authoritative.
    fn use_on(&self, side: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = side else {
            return None;
        };
        let item = event.stack.item().id(&*host);
        if let Some(fish) = bucket_fish(&item) {
            return pour(host, fish, event);
        }
        let fish = spawn_egg_fish(&item)?;
        place(host, fish, event)
    }
}

/// The mob bucket's emptying: the fish into the water the click targets, and
/// the bucket exchanged for an empty one (a creative hand keeps it, as
/// `ItemUtils.createFilledResult` leaves it). The port pours into existing
/// water only; it places no fluid of its own.
fn pour(
    host: &mut dyn ServerHost,
    fish: Fish,
    event: &mut UseOnEvent<'_>,
) -> Option<InteractionResult> {
    let level = host.level(host.dimension())?;
    let target = crate::crops::placement_target(&*host, level, event.pos, event.face)?;
    let fluid = level.fluid_state(&*host, target)?;
    let id = fluid.fluid.id(&*host);
    if !bucket_pours_into(Some((id.as_str(), u32::from(fluid.amount)))) {
        return Some(InteractionResult::Fail);
    }
    let creative = host
        .player(event.player)
        .and_then(|player| player.game_mode(&*host))
        == Some(GameMode::Creative);
    if !creative {
        let empty = item_key(&*host, "minecraft:bucket").and_then(|key| ItemStack::new(key, 1))?;
        let hand = ItemPlace::PlayerHand {
            player: event.player,
            hand: event.hand,
        };
        let resource = ItemResource::of(&empty);
        let mut swapped = false;
        let _ = host.transaction(|host, tx| {
            swapped = hand.exchange(host, tx, &resource, 1) == 1;
            Ok::<(), ()>(())
        });
        if !swapped {
            return Some(InteractionResult::Fail);
        }
    }
    let at = [
        f64::from(target[0]) + 0.5,
        f64::from(target[1]),
        f64::from(target[2]) + 0.5,
    ];
    let _ = level.spawn_entity(host, fish.id(), at, &EntitySpawn::new(SpawnBody::General));
    Some(InteractionResult::Success)
}

/// The spawn egg's placement: the fish beside the clicked face, and one egg
/// used up (a creative hand keeps it, as `ItemAccess.extract` documents).
fn place(
    host: &mut dyn ServerHost,
    fish: Fish,
    event: &mut UseOnEvent<'_>,
) -> Option<InteractionResult> {
    let level = host.level(host.dimension())?;
    let target = egg_spawn_pos(event.pos, event.face);
    let block = level.block(&*host, target).map(|key| key.id(&*host));
    if !egg_may_spawn(block.as_deref()) {
        return Some(InteractionResult::Fail);
    }
    let hand = ItemPlace::PlayerHand {
        player: event.player,
        hand: event.hand,
    };
    let resource = ItemResource::of(event.stack);
    let mut used = false;
    let _ = host.transaction(|host, tx| {
        used = hand.extract(host, tx, &resource, 1) == 1;
        Ok::<(), ()>(())
    });
    if !used {
        return Some(InteractionResult::Fail);
    }
    let at = [
        f64::from(target[0]) + 0.5,
        f64::from(target[1]),
        f64::from(target[2]) + 0.5,
    ];
    let _ = level.spawn_entity(host, fish.id(), at, &EntitySpawn::new(SpawnBody::General));
    Some(InteractionResult::Success)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The saved compound round-trips every field, and a key of the wrong tag
    /// kind refuses instead of defaulting.
    #[test]
    fn the_fish_state_round_trips_through_its_codec() {
        let state = FishState {
            kind: SHRIMP.to_owned(),
            health: 1.0,
            air: -7,
            home: [1.5, 64.0, -3.25],
            target: [2.0, 64.5, -3.0],
            moves: 41,
        };
        assert_eq!(decode_fish(&encode_fish(&state).unwrap()), Ok(state));
        let mut broken = encode_fish(&FishState::new(SHRIMP, [0.0; 3])).unwrap();
        broken.insert("air".into(), Tag::String("nope".into()));
        assert_eq!(decode_fish(&broken), Err(AttachmentError::Decode));
    }

    /// Only this package's two ids make a fish state.
    #[test]
    fn only_the_two_jar_ids_are_fish() {
        assert!(FishState::new(SHRIMP, [0.0; 3]).is_fish());
        assert!(FishState::new(TUNA, [0.0; 3]).is_fish());
        assert!(!FishState::new("minecraft:cod", [0.0; 3]).is_fish());
        assert!(!(FISH.default)().is_fish(), "the empty default");
    }

    /// The declaration paths are this mod's namespace.
    #[test]
    fn the_declaration_paths_are_this_mods() {
        assert_eq!(fish_path(Fish::Shrimp), "shrimp");
        assert_eq!(fish_path(Fish::Tuna), "tuna");
        assert_eq!(SHRIMP, Fish::Shrimp.id());
        assert_eq!(TUNA, Fish::Tuna.id());
    }

    /// The fish box is the jar's `sized(0.7, 0.4)`.
    #[test]
    fn the_fish_box_is_the_jars() {
        assert_eq!((FISH_WIDTH, FISH_HEIGHT), (0.7, 0.4));
    }
}
