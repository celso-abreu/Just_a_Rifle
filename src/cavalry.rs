//! Cavalry & Saddlebag Logistics ("Cavalaria & Alforjes"):
//! 1. **3D Saddle Scabbard (`SADDLE_SCABBARD`)** on saddled Horses, Mules, Donkeys, Camels, and
//!    Skeleton/Zombie Horses — stow/draw via Sneak + Right-Click or `[G]` (`scabbard`), preserving
//!    loaded `.44-40` rounds, enchantments, and custom names across saves, dropping intact if
//!    unsaddled or killed, and rendering the 3D Winchester 1873 along the mount's flank.
//! 2. **Pack-Animal Chest Reloading** — seamlessly pulls `.44-40` cartridges from a ridden or
//!    nearby (`<= 3.5 m`) chested Mule, Donkey, Llama, or Trader Llama via `ENTITY_ITEMS`.
//! 3. **Mounted Cavalry Ballistics & Gallop Sway** — 3-layer self-mount friendly-fire protection,
//!    halted saddle stability vs. gallop spread, and 3-beat equine gallop-cadence sway.
//! 4. **Untamed Equine Gunshot Spook** — wild horses, donkeys, and llamas vocalize and bolt away
//!    from live gunshots while tamed animals and the shooter's mount hold steady.

use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

use mod_api::{
    AttachmentType, ClientHost, ENTITY_ITEMS, EntityInteractEvent, EntityRef, EntityUuid,
    EquipmentSlot, Hand, Holder, Host, HostSide, HostTransaction, ITEM_STACKS, InteractionResult,
    ItemResource, ItemStack, LevelRef, LivingEquipmentChangeEvent, PlayerRef,
    RenderLivingPostEvent, ResourceHandler, ServerHost, SoundSource, StackList, VarInt,
};

use crate::constants::*;
use crate::exploration::distance_3d;
use crate::pose::draw_back_sling_assembly;
use crate::server::{
    cancel_reload_for_cavalry, held_rifle_for_cavalry, rounds, send_sync_for_cavalry,
    shot_pitch_jitter_for_cavalry,
};
use crate::{
    RifleThirdPersonSync, CLIENT_TICKS, LOCAL_PACK_RESERVE_AMMO, RIFLE_KEY, RIFLE_MODELS,
    RIFLE_TP_SYNC, SERVER_TICKS,
};

/// Persistent, client-synced single-rifle Saddle Scabbard attachment (`just_a_rifle:saddle_scabbard`).
/// `copy_on_death: false` because mounts explicitly drop their scabbarded rifle into the world on death.
pub(crate) static SADDLE_SCABBARD: AttachmentType<StackList<ItemResource>> = AttachmentType {
    namespace: MOD_ID,
    name: "saddle_scabbard",
    default: Vec::new,
    codec: Some(ITEM_STACKS),
    copy_on_death: false,
    sync: true,
};

/// Server-synced local rider state: `0` = dismounted, `1..=255` = mounted at `(code - 1) * 0.1` m/s.
pub(crate) static CLIENT_MOUNT_SPEED_CODE: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy, Debug)]
struct ClientScabbardEntry {
    has_rifle: bool,
    hammer_uncocked: bool,
    last_checked_tick: u64,
    pinned_until_tick: u64,
}

static CLIENT_SCABBARDS: Mutex<BTreeMap<u32, ClientScabbardEntry>> = Mutex::new(BTreeMap::new());
static PENDING_SCABBARD_PROBES: Mutex<Vec<u32>> = Mutex::new(Vec::new());

#[derive(Clone, Copy, Debug)]
struct ServerPlayerCavalryState {
    mount_eid: u32,
    prev_mount_pos: Option<[f64; 3]>,
    mount_speed_bps: f32,
    last_step_tick: u64,
    last_sent_packed: i32,
    last_sent_tick: u64,
}

static SERVER_CAVALRY_STATES: Mutex<BTreeMap<u128, ServerPlayerCavalryState>> =
    Mutex::new(BTreeMap::new());
static SPOOKED_EQUINES: Mutex<BTreeMap<u32, u64>> = Mutex::new(BTreeMap::new());

pub(crate) fn reset_server_cavalry_state() {
    SERVER_CAVALRY_STATES.lock().unwrap().clear();
    SPOOKED_EQUINES.lock().unwrap().clear();
}

pub(crate) fn clear_client_cavalry_state() {
    CLIENT_MOUNT_SPEED_CODE.store(0, Ordering::Relaxed);
    LOCAL_PACK_RESERVE_AMMO.store(0, Ordering::Relaxed);
    CLIENT_SCABBARDS.lock().unwrap().clear();
    PENDING_SCABBARD_PROBES.lock().unwrap().clear();
}

// ---------------------------------------------------------------------------
// Species Classifiers & 3D Saddle Scabbard Geometry
// ---------------------------------------------------------------------------

pub(crate) fn is_scabbard_mount_kind(kind: &str) -> bool {
    matches!(
        kind,
        "minecraft:horse"
            | "minecraft:mule"
            | "minecraft:donkey"
            | "minecraft:camel"
            | "minecraft:skeleton_horse"
            | "minecraft:zombie_horse"
    )
}

pub(crate) fn is_pack_animal_kind(kind: &str) -> bool {
    matches!(
        kind,
        "minecraft:mule" | "minecraft:donkey" | "minecraft:llama" | "minecraft:trader_llama"
    )
}

pub(crate) fn is_spookable_equine_kind(kind: &str) -> bool {
    matches!(
        kind,
        "minecraft:horse"
            | "minecraft:donkey"
            | "minecraft:mule"
            | "minecraft:llama"
            | "minecraft:trader_llama"
    )
}

pub(crate) fn spook_angry_sound_for_kind(kind: &str) -> Option<(&'static str, f32, f32)> {
    match kind {
        "minecraft:horse" => Some((SND_HORSE_ANGRY, 0.95, 1.00)),
        "minecraft:donkey" | "minecraft:mule" => Some((SND_DONKEY_ANGRY, 0.92, 1.00)),
        "minecraft:llama" | "minecraft:trader_llama" => Some((SND_LLAMA_ANGRY, 0.90, 1.04)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ScabbardMountSpec {
    /// Anchor `[x, y, z]` in upright entity blocks (`-x` = mount's right flank, `+y` = up from
    /// feet, `+z` = forward along shoulder ahead of mule/donkey rear saddlebags).
    pub(crate) anchor: [f32; 3],
    /// Downward barrel pitch (`degrees`, `> 0` angles barrel forward-down and stock up-back).
    pub(crate) pitch_deg: f32,
    /// Subtle outward stock flare cant (`degrees`).
    pub(crate) cant_deg: f32,
    /// Uniform world-block scale for `[0..1]` rifle sub-models (`0.55` matches 3rd-person scale).
    pub(crate) scale: f32,
}

pub(crate) fn scabbard_mount_spec(kind: &str) -> Option<ScabbardMountSpec> {
    match kind {
        "minecraft:horse" | "minecraft:skeleton_horse" | "minecraft:zombie_horse" => {
            Some(ScabbardMountSpec {
                anchor: [-0.345, 1.04, 0.12],
                pitch_deg: 35.0,
                cant_deg: -6.0,
                scale: 0.54,
            })
        }
        "minecraft:mule" => Some(ScabbardMountSpec {
            anchor: [-0.325, 0.96, 0.16],
            pitch_deg: 38.0,
            cant_deg: -6.5,
            scale: 0.51,
        }),
        "minecraft:donkey" => Some(ScabbardMountSpec {
            anchor: [-0.310, 0.90, 0.16],
            pitch_deg: 39.0,
            cant_deg: -6.5,
            scale: 0.49,
        }),
        "minecraft:camel" => Some(ScabbardMountSpec {
            anchor: [-0.505, 1.66, 0.18],
            pitch_deg: 32.0,
            cant_deg: -5.5,
            scale: 0.58,
        }),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Server-Authoritative Saddle Scabbard Storage, Sync & Interactions
// ---------------------------------------------------------------------------

pub(crate) fn peek_scabbard_rifle(host: &mut dyn ServerHost, mount_eid: u32) -> Option<ItemStack> {
    let list = SADDLE_SCABBARD
        .get_existing(host, Holder::Entity(mount_eid))
        .ok()
        .flatten()?;
    let (res, amt) = list.into_iter().next().flatten()?;
    if amt == 0 {
        return None;
    }
    res.to_stack(1)
}

pub(crate) fn store_scabbard_rifle(
    host: &mut dyn ServerHost,
    mount_eid: u32,
    rifle: &ItemStack,
) -> bool {
    let res = ItemResource::of(rifle);
    SADDLE_SCABBARD
        .set(host, Holder::Entity(mount_eid), vec![Some((res, 1))])
        .is_ok()
}

pub(crate) fn take_scabbard_rifle(host: &mut dyn ServerHost, mount_eid: u32) -> Option<ItemStack> {
    let existing = peek_scabbard_rifle(host, mount_eid)?;
    if SADDLE_SCABBARD
        .remove(host, Holder::Entity(mount_eid))
        .is_ok()
    {
        Some(existing)
    } else {
        None
    }
}

fn broadcast_scabbard_cue(
    host: &mut dyn ServerHost,
    mount_ent: EntityRef,
    scabbard_rifle: Option<&ItemStack>,
) {
    let Some(chan) = RIFLE_TP_SYNC.get() else {
        return;
    };
    let Some(level) = mount_ent.level(host) else {
        return;
    };
    let Some(mpos) = mount_ent.position(host) else {
        return;
    };
    let Some(players) = level.online_players(host) else {
        return;
    };
    let state = match scabbard_rifle {
        Some(st) if rounds(st) > 0 => TP_CUE_SCABBARD_COCKED,
        Some(_) => TP_CUE_SCABBARD_UNCOCKED,
        None => TP_CUE_SCABBARD_EMPTY,
    };
    let payload = RifleThirdPersonSync {
        entity_id: VarInt(mount_ent.id() as i32),
        state: VarInt(state),
    };
    for p in players {
        if let Some(ppos) = p.entity().position(host) {
            let dx = ppos[0] - mpos[0];
            let dy = ppos[1] - mpos[1];
            let dz = ppos[2] - mpos[2];
            if dx * dx + dy * dy + dz * dz <= TP_BROADCAST_RADIUS_SQ {
                let _ = chan.send(host, p, &payload);
            }
        }
    }
}

/// Drops any scabbarded Winchester intact (preserving loaded `.44-40` rounds, enchantments, and
/// custom name) when a mount's saddle is removed or when the mount dies.
pub(crate) fn drop_scabbard_rifle_if_present(host: &mut dyn ServerHost, mount_eid: u32) -> bool {
    let Some(rifle_stack) = take_scabbard_rifle(host, mount_eid) else {
        return false;
    };
    if let Some(mount_ent) = host.entity(mount_eid) {
        let _ = mount_ent.spawn_at_location(host, rifle_stack, 0.85);
        if let Some(level) = mount_ent.level(host)
            && let Some(pos) = mount_ent.position(host)
        {
            level.play_sound(
                host,
                SND_HORSE_SADDLE,
                [pos[0], pos[1] + 0.9, pos[2]],
                SoundSource::Neutral,
                0.62,
                1.22,
            );
        }
        broadcast_scabbard_cue(host, mount_ent, None);
    }
    true
}

pub(crate) fn handle_mount_equipment_change(
    host: &mut dyn ServerHost,
    event: &LivingEquipmentChangeEvent<'_>,
) {
    if is_scabbard_mount_kind(event.kind) && event.slot == "saddle" && event.to.is_none() {
        let _ = drop_scabbard_rifle_if_present(host, event.entity);
    }
}

fn is_valid_saddled_scabbard_mount(host: &dyn ServerHost, mount_ent: EntityRef) -> bool {
    let Some(kind) = mount_ent.kind(host) else {
        return false;
    };
    if !is_scabbard_mount_kind(&kind.id(host).to_string()) {
        return false;
    }
    let Some(liv) = host.living(mount_ent) else {
        return false;
    };
    if !liv.is_alive(host).unwrap_or(false) || liv.is_baby(host).unwrap_or(false) {
        return false;
    }
    liv.equipment(host, EquipmentSlot::Saddle).is_some()
}

fn entity_distance_to_player(host: &dyn Host, player: PlayerRef, target: EntityRef) -> Option<f64> {
    let p_eye = player
        .entity()
        .eye_position(host)
        .or_else(|| player.entity().position(host))?;
    if let Some(b) = target.bounding_box(host) {
        let cx = p_eye[0].clamp(b[0][0], b[1][0]);
        let cy = p_eye[1].clamp(b[0][1], b[1][1]);
        let cz = p_eye[2].clamp(b[0][2], b[1][2]);
        Some(distance_3d(p_eye, [cx, cy, cz]))
    } else {
        target.position(host).map(|pos| distance_3d(p_eye, pos))
    }
}

fn selected_hotbar_slot_stack(
    host: &dyn ServerHost,
    player: PlayerRef,
) -> Option<(u32, Option<ItemStack>)> {
    let sel = player.selected_slot(host)? as u32;
    let slots = player.inventory_slots(host)?;
    let found = slots.into_iter().find(|(s, _)| *s == sel).map(|(_, st)| st);
    Some((sel, found))
}

/// Executes an atomic stow, draw, or rifle-swap between `player`'s selected main-hand slot and
/// `mount_ent`'s Saddle Scabbard. Returns `true` when an action occurred.
fn try_transfer_mount_scabbard(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    mount_ent: EntityRef,
) -> bool {
    if player.is_spectator(host).unwrap_or(false)
        || !is_valid_saddled_scabbard_mount(host, mount_ent)
    {
        return false;
    }
    let mount_eid = mount_ent.id();
    let Some((sel_slot, held_opt)) = selected_hotbar_slot_stack(host, player) else {
        return false;
    };
    let held_is_rifle = held_opt
        .as_ref()
        .is_some_and(|st| st.item().id(host).to_string() == WINCHESTER);
    let scabbard_opt = peek_scabbard_rifle(host, mount_eid);

    match (held_is_rifle, held_opt, scabbard_opt) {
        // Case 1: Holding Winchester + Empty Scabbard -> Stow into Saddle Scabbard.
        (true, Some(held_rifle_stack), None) => {
            cancel_reload_for_cavalry(host, player);
            if !store_scabbard_rifle(host, mount_eid, &held_rifle_stack) {
                return false;
            }
            if player.set_inventory_slot(host, sel_slot, None).is_err() {
                let _ = SADDLE_SCABBARD.remove(host, Holder::Entity(mount_eid));
                return false;
            }
            emit_scabbard_sound(host, mount_ent, true);
            broadcast_scabbard_cue(host, mount_ent, Some(&held_rifle_stack));
            send_sync_for_cavalry(host, player, SYNC_SCABBARD_STOWED, 0);
            true
        }
        // Case 2: Empty Main Hand + Occupied Scabbard -> Draw Winchester into Main Hand.
        (false, None, Some(stored_rifle)) => {
            let loaded = rounds(&stored_rifle);
            if player
                .set_inventory_slot(host, sel_slot, Some(stored_rifle.clone()))
                .is_err()
            {
                return false;
            }
            if SADDLE_SCABBARD
                .remove(host, Holder::Entity(mount_eid))
                .is_err()
            {
                let _ = player.set_inventory_slot(host, sel_slot, None);
                return false;
            }
            emit_scabbard_sound(host, mount_ent, false);
            broadcast_scabbard_cue(host, mount_ent, None);
            send_sync_for_cavalry(host, player, SYNC_SCABBARD_DRAWN, loaded);
            true
        }
        // Case 3: Holding Winchester + Occupied Scabbard -> Swap rifles cleanly.
        (true, Some(held_rifle_stack), Some(stored_rifle)) => {
            cancel_reload_for_cavalry(host, player);
            let loaded = rounds(&stored_rifle);
            if !store_scabbard_rifle(host, mount_eid, &held_rifle_stack) {
                return false;
            }
            if player
                .set_inventory_slot(host, sel_slot, Some(stored_rifle))
                .is_err()
            {
                return false;
            }
            emit_scabbard_sound(host, mount_ent, false);
            broadcast_scabbard_cue(host, mount_ent, Some(&held_rifle_stack));
            send_sync_for_cavalry(host, player, SYNC_SCABBARD_DRAWN, loaded);
            true
        }
        _ => false,
    }
}

fn emit_scabbard_sound(host: &mut dyn ServerHost, mount_ent: EntityRef, stowing: bool) {
    let Some(level) = mount_ent.level(host) else {
        return;
    };
    let Some(pos) = mount_ent.position(host) else {
        return;
    };
    let now = SERVER_TICKS.load(Ordering::Relaxed);
    let j = shot_pitch_jitter_for_cavalry(now, u128::from(mount_ent.id()) * 0x517C_C1B7);
    let at = [pos[0], pos[1] + 0.95, pos[2]];
    level.play_sound(
        host,
        SND_HORSE_SADDLE,
        at,
        SoundSource::Players,
        0.58,
        (if stowing { 1.12 } else { 1.26 }) + 0.03 * j,
    );
    level.play_sound(
        host,
        if stowing { SND_SLING } else { SND_COCK },
        at,
        SoundSource::Players,
        if stowing { 0.72 } else { 0.42 },
        (if stowing { 0.98 } else { 1.15 }) + 0.03 * j,
    );
}

/// Handles `Hooks::entity_interact` so:
/// - **Normal Right-Click** on foot NEVER intercepts mounting or feeding;
/// - **Sneak + Right-Click** on a saddled mount stows a held Winchester or draws a scabbarded
///   Winchester into an empty main hand, while falling through (`None`) to Vanilla's mount GUI
///   whenever holding other items (armor, saddle, chest, food) or when empty-handed with an empty scabbard;
/// - **Right-Click with an empty hand on your own current mount** while riding draws the
///   scabbarded Winchester directly into your hand without dismounting.
pub(crate) fn handle_mount_entity_interact(
    host: HostSide<'_>,
    event: &mut EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if event.hand != Hand::Main || !is_scabbard_mount_kind(event.kind) {
        return None;
    }
    let mount_eid = u32::try_from(event.entity).ok().filter(|&id| id != 0)?;

    match host {
        HostSide::Client(client_host) => {
            let player = client_host.local_player()?;
            let sneaking = player
                .entity()
                .is_shift_key_down(client_host)
                .unwrap_or(false);
            if !sneaking {
                return None;
            }
            let rifle_key = RIFLE_KEY.get().copied()?;
            let holding_rifle = event.stack.is_some_and(|st| st.item() == rifle_key);
            let hand_empty = event.stack.is_none();
            let client_has_scabbard = CLIENT_SCABBARDS
                .lock()
                .unwrap()
                .get(&mount_eid)
                .is_some_and(|e| e.has_rifle);
            if holding_rifle || (hand_empty && client_has_scabbard) {
                // Stop client hand-use fallthrough (so stowing never flickers ADS) after the
                // interact packet has already been dispatched to the server.
                Some(InteractionResult::Success)
            } else {
                None
            }
        }
        HostSide::Server(server_host) => {
            let player = server_host.players().acting_player()?;
            let mount_ent = server_host.entity(mount_eid)?;
            let sneaking = player
                .entity()
                .is_shift_key_down(server_host)
                .unwrap_or(false);
            let riding_this_mount = player
                .entity()
                .vehicle(server_host)
                .is_some_and(|v| v == mount_ent)
                || player
                    .entity()
                    .root_vehicle(server_host)
                    .is_some_and(|v| v == mount_ent);

            if !sneaking && !(riding_this_mount && event.stack.is_none()) {
                return None;
            }
            if try_transfer_mount_scabbard(server_host, player, mount_ent) {
                Some(InteractionResult::SuccessServer)
            } else {
                None
            }
        }
    }
}

/// Handles `[G]` (`ACTION_SCABBARD`) to stow/draw/swap with the rider's current saddled mount or
/// the nearest saddled mount within `SCABBARD_REACH_RANGE` (`3.6 m`) on foot.
pub(crate) fn handle_scabbard_key_action(host: &mut dyn ServerHost, player: PlayerRef) {
    if player.is_spectator(host).unwrap_or(false) {
        return;
    }

    // 1. Rider's own current mount takes top priority.
    if let Some(vehicle) = player
        .entity()
        .vehicle(host)
        .or_else(|| player.entity().root_vehicle(host))
        .filter(|&v| v != player.entity())
        && is_valid_saddled_scabbard_mount(host, vehicle)
        && try_transfer_mount_scabbard(host, player, vehicle)
    {
        return;
    }

    // 2. Otherwise search nearby saddled mounts within `SCABBARD_REACH_RANGE`.
    let Some(level) = player.entity().level(host) else {
        return;
    };
    let Some(ppos) = player.entity().position(host) else {
        return;
    };
    let r = SCABBARD_REACH_RANGE + 1.5;
    let Some(candidates) = level.entities_in(
        host,
        [ppos[0] - r, ppos[1] - r, ppos[2] - r],
        [ppos[0] + r, ppos[1] + r, ppos[2] + r],
    ) else {
        return;
    };

    let holding_rifle = held_rifle_for_cavalry(host, player).is_some();
    let mut best: Option<(i32, f64, EntityRef)> = None;
    for ent in candidates {
        if ent == player.entity() || !is_valid_saddled_scabbard_mount(host, ent) {
            continue;
        }
        let Some(dist) = entity_distance_to_player(host, player, ent) else {
            continue;
        };
        if dist > SCABBARD_REACH_RANGE {
            continue;
        }
        let has_stored = peek_scabbard_rifle(host, ent.id()).is_some();
        // Prefer an empty scabbard when stowing a held rifle, and an occupied scabbard when drawing.
        let priority = match (holding_rifle, has_stored) {
            (true, false) => 0,
            (false, true) => 0,
            (true, true) => 1,
            (false, false) => continue,
        };
        if best.is_none_or(|(bp, bd, _)| (priority, dist) < (bp, bd)) {
            best = Some((priority, dist, ent));
        }
    }

    if let Some((_, _, target_mount)) = best {
        let _ = try_transfer_mount_scabbard(host, player, target_mount);
    }
}

// ---------------------------------------------------------------------------
// Client 3D Saddle Scabbard Cache & Rendering (`Hooks::render_living_post`)
// ---------------------------------------------------------------------------

pub(crate) fn apply_tp_scabbard_cue(mount_eid: u32, cue: i32, now: u64) -> bool {
    match cue {
        TP_CUE_SCABBARD_COCKED | TP_CUE_SCABBARD_UNCOCKED => {
            let mut map = CLIENT_SCABBARDS.lock().unwrap();
            if map.len() >= 128 && !map.contains_key(&mount_eid) {
                map.retain(|_, v| now.saturating_sub(v.last_checked_tick) <= 200);
            }
            map.insert(
                mount_eid,
                ClientScabbardEntry {
                    has_rifle: true,
                    hammer_uncocked: cue == TP_CUE_SCABBARD_UNCOCKED,
                    last_checked_tick: now,
                    pinned_until_tick: now + 6,
                },
            );
            true
        }
        TP_CUE_SCABBARD_EMPTY => {
            CLIENT_SCABBARDS.lock().unwrap().insert(
                mount_eid,
                ClientScabbardEntry {
                    has_rifle: false,
                    hammer_uncocked: true,
                    last_checked_tick: now,
                    pinned_until_tick: now + 6,
                },
            );
            true
        }
        _ => false,
    }
}

/// Refreshes client scabbard render states at 20 Hz from Horizon's synced `SADDLE_SCABBARD`
/// attachment (`&mut dyn ClientHost`) so mounts loaded from disk or newly tracked in multiplayer
/// render their 3D Saddle Scabbard with zero per-frame Wasm boundary calls.
pub(crate) fn sync_client_scabbards_tick(host: &mut dyn ClientHost, now: u64) {
    let probes: Vec<u32> = {
        let mut pending = PENDING_SCABBARD_PROBES.lock().unwrap();
        core::mem::take(&mut *pending)
    };
    if !probes.is_empty() {
        let mut map = CLIENT_SCABBARDS.lock().unwrap();
        for eid in probes {
            if map
                .get(&eid)
                .is_some_and(|e| now < e.pinned_until_tick)
            {
                continue;
            }
            let decoded = SADDLE_SCABBARD
                .get_existing(host, Holder::Entity(eid))
                .ok()
                .flatten()
                .and_then(|list| list.into_iter().next().flatten())
                .filter(|(_, amt)| *amt > 0)
                .and_then(|(res, _)| res.to_stack(1));
            match decoded {
                Some(st) => {
                    map.insert(
                        eid,
                        ClientScabbardEntry {
                            has_rifle: true,
                            hammer_uncocked: rounds(&st) == 0,
                            last_checked_tick: now,
                            pinned_until_tick: 0,
                        },
                    );
                }
                None => {
                    map.insert(
                        eid,
                        ClientScabbardEntry {
                            has_rifle: false,
                            hammer_uncocked: true,
                            last_checked_tick: now,
                            pinned_until_tick: 0,
                        },
                    );
                }
            }
        }
    }

    if now % 60 == 0 {
        CLIENT_SCABBARDS
            .lock()
            .unwrap()
            .retain(|_, v| now.saturating_sub(v.last_checked_tick) <= 180);
    }
}

pub(crate) fn render_mount_saddle_scabbard(event: &mut RenderLivingPostEvent<'_>) {
    if event.entity.death_time > 0 || event.entity.baby {
        return;
    }
    let Some(spec) = scabbard_mount_spec(event.entity.kind) else {
        return;
    };
    let eid = event.entity.id;
    let now = CLIENT_TICKS.load(Ordering::Relaxed);

    let state = {
        let map = CLIENT_SCABBARDS.lock().unwrap();
        let cur = map.get(&eid).copied();
        let needs_probe = cur.is_none_or(|e| now.saturating_sub(e.last_checked_tick) >= 15);
        if needs_probe {
            let mut q = PENDING_SCABBARD_PROBES.lock().unwrap();
            if q.len() < 64 && !q.contains(&eid) {
                q.push(eid);
            }
        }
        cur
    };
    let Some(entry) = state.filter(|e| e.has_rifle) else {
        return;
    };
    let Some(models) = *RIFLE_MODELS.lock().unwrap() else {
        return;
    };

    // Subtle stride-synchronized leather scabbard motion derived from the mount's limb swing.
    let stride = event.entity.walk_position * 0.6662;
    let speed = event.entity.walk_speed.clamp(0.0, 1.0);
    let bob_y = stride.cos() * speed * 0.016;
    let rock_pitch = stride.sin() * speed * 2.4;

    let draw = &mut *event.draw;
    draw.push();
    draw.translate([spec.anchor[0], spec.anchor[1] + bob_y, spec.anchor[2]]);
    draw.rotate_about([0.0, 0.0, 1.0], spec.cant_deg, [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], spec.pitch_deg + rock_pitch, [0.0; 3]);
    draw.rotate_about([0.0, 1.0, 0.0], 180.0, [0.0; 3]);
    draw.scale([spec.scale; 3]);
    draw.translate([
        -BACK_SLING_CENTER_TEX[0] / 16.0,
        -BACK_SLING_CENTER_TEX[1] / 16.0,
        -BACK_SLING_CENTER_TEX[2] / 16.0,
    ]);

    let hammer_deg = if entry.hammer_uncocked { -34.0 } else { 0.0 };
    let _ = draw_back_sling_assembly(draw, models, hammer_deg);
    draw.pop();
}

// ---------------------------------------------------------------------------
// Pack-Animal `.44-40` Saddlebag Resupply (`ENTITY_ITEMS` + `HostTransaction`)
// ---------------------------------------------------------------------------

fn is_valid_tamed_pack_animal(host: &dyn ServerHost, ent: EntityRef) -> bool {
    let Some(kind) = ent.kind(host) else {
        return false;
    };
    if !is_pack_animal_kind(&kind.id(host).to_string()) {
        return false;
    }
    let Some(liv) = host.living(ent) else {
        return false;
    };
    liv.is_alive(host).unwrap_or(false)
        && !liv.is_baby(host).unwrap_or(false)
        && liv.is_tamed(host).unwrap_or(false)
}

/// Ordered candidate pack animals accessible to `player`: rider's own mount first, then closest
/// tamed pack animals within `PACK_RELOAD_RANGE` (`3.5 m`).
fn accessible_pack_animals(host: &dyn ServerHost, player: PlayerRef) -> Vec<EntityRef> {
    let mut out: Vec<(u8, f64, EntityRef)> = Vec::new();
    let player_ent = player.entity();

    if let Some(vehicle) = player_ent
        .vehicle(host)
        .or_else(|| player_ent.root_vehicle(host))
        .filter(|&v| v != player_ent)
        && is_valid_tamed_pack_animal(host, vehicle)
    {
        out.push((0, 0.0, vehicle));
    }

    if let Some(level) = player_ent.level(host)
        && let Some(ppos) = player_ent.position(host)
    {
        let r = PACK_RELOAD_RANGE + 1.5;
        if let Some(nearby) = level.entities_in(
            host,
            [ppos[0] - r, ppos[1] - r, ppos[2] - r],
            [ppos[0] + r, ppos[1] + r, ppos[2] + r],
        ) {
            for ent in nearby {
                if ent == player_ent
                    || out.iter().any(|(_, _, existing)| *existing == ent)
                    || !is_valid_tamed_pack_animal(host, ent)
                {
                    continue;
                }
                if let Some(dist) = entity_distance_to_player(host, player, ent)
                    && dist <= PACK_RELOAD_RANGE
                {
                    out.push((1, dist, ent));
                }
            }
        }
    }

    out.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.partial_cmp(&b.1).unwrap_or(core::cmp::Ordering::Equal))
    });
    out.into_iter().map(|(_, _, e)| e).collect()
}

fn count_pack_entity_cartridges(host: &mut dyn ServerHost, ent: EntityRef) -> u32 {
    let Some(cartridge_key) = crate::CARTRIDGE_KEY.get().copied() else {
        return 0;
    };
    let Some(cap) = ent.capability(host, &ENTITY_ITEMS, ()) else {
        return 0;
    };
    let n = cap.size(host);
    let mut total = 0_u32;
    for idx in 0..n {
        if let Some(res) = cap.resource(host, idx)
            && res.to_stack(1).is_some_and(|st| st.item() == cartridge_key)
        {
            total = total.saturating_add(cap.amount(host, idx));
        }
    }
    total
}

pub(crate) fn count_accessible_pack_ammo(host: &mut dyn ServerHost, player: PlayerRef) -> u32 {
    let mut total = 0_u32;
    for ent in accessible_pack_animals(host, player) {
        total = total.saturating_add(count_pack_entity_cartridges(host, ent));
    }
    total
}

pub(crate) fn has_pack_animal_cartridge(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let Some(cartridge_key) = crate::CARTRIDGE_KEY.get().copied() else {
        return false;
    };
    for ent in accessible_pack_animals(host, player) {
        let Some(cap) = ent.capability(host, &ENTITY_ITEMS, ()) else {
            continue;
        };
        let n = cap.size(host);
        for idx in 0..n {
            if cap.amount(host, idx) > 0
                && let Some(res) = cap.resource(host, idx)
                && res.to_stack(1).is_some_and(|st| st.item() == cartridge_key)
            {
                return true;
            }
        }
    }
    false
}

pub(crate) fn take_pack_animal_cartridge(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let Some(cartridge_key) = crate::CARTRIDGE_KEY.get().copied() else {
        return false;
    };
    for ent in accessible_pack_animals(host, player) {
        let took = host
            .transaction(|host, tx| {
                let Some(cap) = ent.capability(host, &ENTITY_ITEMS, ()) else {
                    return Err(());
                };
                let n = cap.size(host);
                for idx in 0..n {
                    if cap.amount(host, idx) == 0 {
                        continue;
                    }
                    let Some(res) = cap.resource(host, idx) else {
                        continue;
                    };
                    if res.to_stack(1).is_some_and(|st| st.item() == cartridge_key)
                        && cap.extract(host, tx, idx, &res, 1) == 1
                    {
                        return Ok(());
                    }
                }
                Err(())
            })
            .is_ok();

        if took {
            if let Some(level) = ent.level(host)
                && let Some(pos) = ent.position(host)
            {
                let now = SERVER_TICKS.load(Ordering::Relaxed);
                let j = shot_pitch_jitter_for_cavalry(now, player.uuid());
                level.play_sound(
                    host,
                    SND_PACK_RUSTLE,
                    [pos[0], pos[1] + 0.85, pos[2]],
                    SoundSource::Players,
                    0.42,
                    1.08 + 0.04 * j,
                );
            }
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Mounted Cavalry State, Spread, Bore Clearance & Gallop-Cadence Sway
// ---------------------------------------------------------------------------

/// Packs `(mounted, mount_speed_bps, pack_reserve)` into a single `VarInt`-friendly `i32`.
/// - Low 8 bits (`0..=255`): `0` = dismounted, `1..=255` = mounted at `(code - 1) * 0.1` m/s.
/// - Upper bits (`>> 8`): accessible pack-animal `.44-40` cartridges (`0..=9999`).
pub(crate) fn pack_cavalry_sync_payload(
    mounted: bool,
    mount_speed_bps: f32,
    pack_reserve: u32,
) -> i32 {
    let speed_code = if mounted {
        let tenths = if mount_speed_bps.is_finite() {
            (mount_speed_bps.max(0.0) * 10.0).round() as i32
        } else {
            0
        };
        (1 + tenths).clamp(1, 255)
    } else {
        0
    };
    let clamped_reserve = pack_reserve.min(9_999) as i32;
    (clamped_reserve << 8) | speed_code
}

pub(crate) fn unpack_cavalry_sync_payload(packed: i32) -> (bool, f32, u32) {
    if packed <= 0 {
        return (false, 0.0, 0);
    }
    let speed_code = (packed & 0xFF) as u32;
    let pack_reserve = ((packed >> 8).max(0) as u32).min(9_999);
    if speed_code == 0 {
        (false, 0.0, pack_reserve)
    } else {
        (true, (speed_code - 1) as f32 * 0.1, pack_reserve)
    }
}

pub(crate) fn tick_player_cavalry_state(host: &mut dyn ServerHost, now: u64) {
    let mut candidate_players: Vec<PlayerRef> = Vec::new();
    for dim in [DEFAULT_DIMENSION, "minecraft:the_nether", "minecraft:the_end"] {
        let Some(level) = host.level(dim) else {
            continue;
        };
        if !level.in_place(host) {
            continue;
        }
        if let Some(players) = level.online_players(host) {
            candidate_players.extend(players);
        }
    }

    let known_uuids: Vec<u128> = SERVER_CAVALRY_STATES.lock().unwrap().keys().copied().collect();
    for uuid in known_uuids {
        let Some(ent) = host.entity_by_uuid(EntityUuid(uuid)) else {
            SERVER_CAVALRY_STATES.lock().unwrap().remove(&uuid);
            continue;
        };
        if !ent.level(host).is_some_and(|lvl| lvl.in_place(host)) {
            continue;
        }
        if let Some(p) = host.player(uuid)
            && !candidate_players.contains(&p)
        {
            candidate_players.push(p);
        }
    }

    for player in candidate_players {
        let uuid = player.uuid();
        let prev = SERVER_CAVALRY_STATES.lock().unwrap().get(&uuid).copied();
        if prev.is_some_and(|st| st.last_step_tick >= now) {
            continue;
        }

        let player_ent = player.entity();
        let mount_opt = player_ent
            .root_vehicle(host)
            .filter(|&v| v != player_ent)
            .or_else(|| player_ent.vehicle(host).filter(|&v| v != player_ent));

        let (mount_eid, cur_mount_pos, mount_speed_bps) = if let Some(mount) = mount_opt {
            let mpos = mount.position(host);
            let vel_bps = mount.velocity(host).map_or(0.0, |[vx, _, vz]| {
                ((vx * vx + vz * vz).sqrt() * 20.0) as f32
            });
            let delta_bps = match (prev, mpos) {
                (Some(st), Some(cur))
                    if st.mount_eid == mount.id()
                        && st.prev_mount_pos.is_some()
                        && now > st.last_step_tick =>
                {
                    let p = st.prev_mount_pos.unwrap();
                    let dt_ticks = (now - st.last_step_tick).min(10) as f64;
                    let dx = cur[0] - p[0];
                    let dz = cur[2] - p[2];
                    let horiz = (dx * dx + dz * dz).sqrt();
                    if horiz < 12.0 {
                        ((horiz / dt_ticks) * 20.0) as f32
                    } else {
                        0.0
                    }
                }
                _ => 0.0,
            };
            let raw_bps = vel_bps.max(delta_bps).clamp(0.0, 25.0);
            let smoothed = match prev {
                Some(st) if st.mount_eid == mount.id() => {
                    st.mount_speed_bps + (raw_bps - st.mount_speed_bps) * 0.48
                }
                _ => raw_bps,
            };
            (mount.id(), mpos, smoothed)
        } else {
            (0, None, 0.0)
        };

        let pack_reserve = if mount_eid != 0 || now % 4 == (uuid as u64 % 4) {
            count_accessible_pack_ammo(host, player)
        } else {
            prev.map_or(0, |st| unpack_cavalry_sync_payload(st.last_sent_packed).2)
        };

        let packed = pack_cavalry_sync_payload(mount_eid != 0, mount_speed_bps, pack_reserve);
        let prev_packed = prev.map_or(0, |st| st.last_sent_packed);
        let heartbeat_due = (mount_eid != 0 || pack_reserve > 0)
            && prev.is_none_or(|st| now.saturating_sub(st.last_sent_tick) >= 10);

        let sent_tick = if packed != prev_packed || heartbeat_due {
            send_sync_for_cavalry(host, player, SYNC_CAVALRY_STATE, packed as u32);
            now
        } else {
            prev.map_or(0, |st| st.last_sent_tick)
        };

        SERVER_CAVALRY_STATES.lock().unwrap().insert(
            uuid,
            ServerPlayerCavalryState {
                mount_eid,
                prev_mount_pos: cur_mount_pos,
                mount_speed_bps,
                last_step_tick: now,
                last_sent_packed: packed,
                last_sent_tick: sent_tick,
            },
        );
    }
}

/// Returns `(mount_entity, is_living_mount, horizontal_speed_bps)` when `player` is riding a mount.
pub(crate) fn player_mount_motion(
    host: &dyn ServerHost,
    player: PlayerRef,
) -> Option<(EntityRef, bool, f32)> {
    let player_ent = player.entity();
    let mount = player_ent
        .root_vehicle(host)
        .filter(|&v| v != player_ent)
        .or_else(|| player_ent.vehicle(host).filter(|&v| v != player_ent))?;
    let is_living = host.living(mount).is_some();
    let cached_bps = SERVER_CAVALRY_STATES
        .lock()
        .unwrap()
        .get(&player.uuid())
        .filter(|st| st.mount_eid == mount.id())
        .map_or(0.0, |st| st.mount_speed_bps);
    let live_vel_bps = mount
        .velocity(host)
        .map_or(0.0, |[vx, _, vz]| ((vx * vx + vz * vz).sqrt() * 20.0) as f32);
    Some((mount, is_living, cached_bps.max(live_vel_bps)))
}

/// Pure mounted cavalry spread curve (`degrees`):
/// - Halted in the saddle (`<= CAVALRY_HALT_MAX_BPS`): steady carbine saddle rest (`SPREAD_HIP_STAND` / `SPREAD_ADS_STAND`);
/// - Galloping: hipfire opens naturally with mount speed while shouldered ADS dampens bounce sharply.
pub(crate) fn compute_cavalry_spread(mount_speed_bps: f32, ads_blend: f32) -> f32 {
    let gallop_t = ((mount_speed_bps - CAVALRY_HALT_MAX_BPS)
        / (CAVALRY_FULL_GALLOP_BPS - CAVALRY_HALT_MAX_BPS))
        .clamp(0.0, 1.0);
    let hip = SPREAD_HIP_STAND + (SPREAD_HIP_GALLOP - SPREAD_HIP_STAND) * gallop_t;
    let ads = SPREAD_ADS_STAND + (SPREAD_ADS_GALLOP - SPREAD_ADS_STAND) * gallop_t;
    let a = ads_blend.clamp(0.0, 1.0);
    hip + (ads - hip) * a
}

/// Returns `true` when `victim_eid` is the shooter's own mount (`recorded_mount_eid`) or shares
/// the same vehicle (`is_passenger_of_same_vehicle`, e.g. a two-rider Camel).
pub(crate) fn is_shooter_own_mount(
    host: &dyn ServerHost,
    shooter_eid: u32,
    victim_eid: u32,
    recorded_mount_eid: u32,
) -> bool {
    if victim_eid == 0 {
        return false;
    }
    if recorded_mount_eid != 0 && victim_eid == recorded_mount_eid {
        return true;
    }
    if shooter_eid != 0
        && let Some(shooter_ent) = host.entity(shooter_eid)
        && let Some(victim_ent) = host.entity(victim_eid)
    {
        if shooter_ent.vehicle(host) == Some(victim_ent)
            || shooter_ent.root_vehicle(host) == Some(victim_ent)
            || shooter_ent
                .is_passenger_of_same_vehicle(host, victim_ent)
                .unwrap_or(false)
        {
            return true;
        }
    }
    false
}

/// Computes the forward exit distance `t_exit > 0` where ray `origin + dir * t` (`|dir| == 1`)
/// leaves `bounds` inflated by `inflate` blocks. Returns `None` if the ray misses or exits behind `origin`.
pub(crate) fn compute_ray_aabb_exit_distance(
    origin: [f64; 3],
    dir: [f64; 3],
    bounds: [[f64; 3]; 2],
    inflate: f64,
) -> Option<f64> {
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if !len.is_finite() || len < 1e-7 {
        return None;
    }
    let d = [dir[0] / len, dir[1] / len, dir[2] / len];
    let min_b = [
        bounds[0][0] - inflate,
        bounds[0][1] - inflate,
        bounds[0][2] - inflate,
    ];
    let max_b = [
        bounds[1][0] + inflate,
        bounds[1][1] + inflate,
        bounds[1][2] + inflate,
    ];

    let mut t_min = f64::NEG_INFINITY;
    let mut t_max = f64::INFINITY;
    for axis in 0..3 {
        if d[axis].abs() < 1e-9 {
            if origin[axis] < min_b[axis] || origin[axis] > max_b[axis] {
                return None;
            }
        } else {
            let inv = 1.0 / d[axis];
            let mut t1 = (min_b[axis] - origin[axis]) * inv;
            let mut t2 = (max_b[axis] - origin[axis]) * inv;
            if t1 > t2 {
                core::mem::swap(&mut t1, &mut t2);
            }
            t_min = t_min.max(t1);
            t_max = t_max.min(t2);
            if t_min > t_max {
                return None;
            }
        }
    }

    if t_max > 0.0 && t_min <= MOUNT_BORE_CLEARANCE_MAX_DIST {
        Some(t_max)
    } else {
        None
    }
}

/// Evaluates 1st-person 3-beat equine gallop-cadence sway (`(trans_delta, rot_deg_delta)`).
/// Settles to exact `[0, 0, 0]` when dismounted or halted in the saddle, and dampens by `84%` in ADS.
pub(crate) fn evaluate_gallop_sway(
    gallop_blend: f32,
    gallop_phase: f32,
    aim: f32,
    sway_mul: f32,
) -> ([f32; 3], [f32; 3]) {
    let g = gallop_blend.clamp(0.0, 1.0);
    let sm = sway_mul.clamp(0.0, 2.0);
    if g <= 1e-4 || sm <= 1e-4 {
        return ([0.0; 3], [0.0; 3]);
    }
    let ads_damp = 1.0 - 0.84 * aim.clamp(0.0, 1.0);
    let amp = g * ads_damp * sm;

    let p1 = gallop_phase;
    let p2 = gallop_phase * 2.0 - 0.65;
    // Asymmetric 3-beat canter/gallop suspension wave ("ta-da-DUM").
    let crest = p1.sin() + 0.38 * p2.sin();
    let rock = (p1 + 0.85).cos() + 0.30 * p2.cos();
    let stirrup_sway = (gallop_phase * 0.5).sin();

    let trans = [
        0.0055 * stirrup_sway * amp,
        -0.0135 * crest * amp,
        0.0045 * rock * amp,
    ];
    let rot = [
        1.55 * rock * amp,
        0.55 * stirrup_sway * amp,
        1.15 * stirrup_sway * amp,
    ];
    (trans, rot)
}

pub(crate) fn step_gallop_phase(phase: f32, gallop_blend: f32, dt: f32) -> f32 {
    let g = gallop_blend.clamp(0.0, 1.0);
    if g <= 0.01 {
        return phase;
    }
    let freq_hz = 1.85 + 1.15 * g;
    (phase + dt * freq_hz * TAU) % TAU
}

// ---------------------------------------------------------------------------
// Untamed Equine Gunshot Spook
// ---------------------------------------------------------------------------

/// Computes a normalized horizontal retreat direction `(dx, dz)` away from `shot_origin`.
pub(crate) fn compute_spook_retreat_dir(
    shot_origin: [f64; 3],
    equine_pos: [f64; 3],
    fallback_seed: u64,
) -> [f64; 2] {
    let rx = equine_pos[0] - shot_origin[0];
    let rz = equine_pos[2] - shot_origin[2];
    let len = (rx * rx + rz * rz).sqrt();
    if len.is_finite() && len >= 0.05 {
        [rx / len, rz / len]
    } else {
        let angle = ((fallback_seed & 0xFFFF) as f64 / 65536.0) * core::f64::consts::TAU;
        [angle.cos(), angle.sin()]
    }
}

/// Startles nearby untamed, unmounted horses, donkeys, mules, and llamas within `18 m` of a live
/// `.44-40` gunshot: emits species-authentic vocalization, a startled hop, and a fast retreat path.
/// Tamed animals and any mounted/ridden entities hold steady.
pub(crate) fn spook_nearby_untamed_equines(
    host: &mut dyn ServerHost,
    level: LevelRef,
    shooter: PlayerRef,
    shot_origin: [f64; 3],
    now: u64,
) {
    let r = EQUINE_SPOOK_RADIUS;
    let Some(entities) = level.entities_in(
        host,
        [shot_origin[0] - r, shot_origin[1] - 8.0, shot_origin[2] - r],
        [shot_origin[0] + r, shot_origin[1] + 8.0, shot_origin[2] + r],
    ) else {
        return;
    };

    {
        let mut cd = SPOOKED_EQUINES.lock().unwrap();
        if cd.len() > 64 {
            cd.retain(|_, &mut until| now < until);
        }
    }

    let shooter_ent = shooter.entity();
    let shooter_vehicle = shooter_ent.vehicle(host);
    let shooter_root = shooter_ent.root_vehicle(host);

    for ent in entities {
        if ent == shooter_ent || Some(ent) == shooter_vehicle || Some(ent) == shooter_root {
            continue;
        }
        let Some(kind_id) = ent.kind(host).map(|k| k.id(host).to_string()) else {
            continue;
        };
        let Some((angry_snd, base_vol, base_pitch)) = spook_angry_sound_for_kind(&kind_id) else {
            continue;
        };
        let Some(pos) = ent.position(host) else {
            continue;
        };
        let dist = distance_3d(shot_origin, pos);
        if !dist.is_finite() || dist > EQUINE_SPOOK_RADIUS {
            continue;
        }

        let Some(liv) = host.living(ent) else {
            continue;
        };
        // Tamed mounts, owned animals, and any ridden animals stay steady under gunfire.
        if !liv.is_alive(host).unwrap_or(false)
            || liv.is_tamed(host).unwrap_or(false)
            || liv.owner(host).is_some()
            || ent.passengers(host).is_some_and(|p| !p.is_empty())
        {
            continue;
        }

        let eid = ent.id();
        {
            let mut cd = SPOOKED_EQUINES.lock().unwrap();
            if cd.get(&eid).is_some_and(|&until| now < until) {
                continue;
            }
            cd.insert(eid, now + EQUINE_SPOOK_COOLDOWN_TICKS);
        }

        let dir = compute_spook_retreat_dir(shot_origin, pos, now ^ (u64::from(eid) * 0x9E37_79B9));
        let j = shot_pitch_jitter_for_cavalry(now, u128::from(eid) * 0xBF58_476D);
        level.play_sound(
            host,
            angry_snd,
            [pos[0], pos[1] + 1.0, pos[2]],
            SoundSource::Neutral,
            base_vol,
            (base_pitch + 0.05 * j).clamp(0.75, 1.35),
        );

        if ent.on_ground(host).unwrap_or(true) {
            let cur_v = ent.velocity(host).unwrap_or([0.0; 3]);
            let _ = ent.set_velocity(
                host,
                [
                    (cur_v[0] + dir[0] * 0.28).clamp(-0.75, 0.75),
                    cur_v[1].max(0.24),
                    (cur_v[2] + dir[1] * 0.28).clamp(-0.75, 0.75),
                ],
            );
        }

        if let Some(mob) = host.mob(ent) {
            let retreat_dist = 10.5_f64;
            let _ = mob.move_to(
                host,
                [
                    pos[0] + dir[0] * retreat_dist,
                    pos[1],
                    pos[2] + dir[1] * retreat_dist,
                ],
                1.65,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn species_classifiers_and_scabbard_specs_cover_frontier_mounts() {
        for mount in [
            "minecraft:horse",
            "minecraft:mule",
            "minecraft:donkey",
            "minecraft:camel",
            "minecraft:skeleton_horse",
            "minecraft:zombie_horse",
        ] {
            assert!(is_scabbard_mount_kind(mount), "{mount} should accept scabbard");
            let spec = scabbard_mount_spec(mount).expect("missing 3D scabbard spec");
            assert!(spec.anchor[0] < -0.25, "{mount} should rest on right flank");
            assert!(spec.anchor[1] > 0.80);
            assert!(spec.scale > 0.45 && spec.scale < 0.65);
        }
        assert!(!is_scabbard_mount_kind("minecraft:pig"));
        assert!(is_pack_animal_kind("minecraft:mule"));
        assert!(is_pack_animal_kind("minecraft:donkey"));
        assert!(is_pack_animal_kind("minecraft:llama"));
        assert!(is_pack_animal_kind("minecraft:trader_llama"));
        assert!(!is_pack_animal_kind("minecraft:horse"));
    }

    #[test]
    fn cavalry_sync_payload_round_trips_dismounted_halted_and_galloping() {
        let p0 = pack_cavalry_sync_payload(false, 5.0, 24);
        assert_eq!(unpack_cavalry_sync_payload(p0), (false, 0.0, 24));

        let p_halt = pack_cavalry_sync_payload(true, 0.0, 0);
        let (m1, s1, r1) = unpack_cavalry_sync_payload(p_halt);
        assert!(m1);
        assert!(s1.abs() < 1e-4);
        assert_eq!(r1, 0);

        let p_gallop = pack_cavalry_sync_payload(true, 9.4, 128);
        let (m2, s2, r2) = unpack_cavalry_sync_payload(p_gallop);
        assert!(m2);
        assert!((s2 - 9.4).abs() < 0.06);
        assert_eq!(r2, 128);
    }

    #[test]
    fn cavalry_spread_rewards_halted_saddle_and_ads_stabilization() {
        let halt_hip = compute_cavalry_spread(0.0, 0.0);
        let halt_ads = compute_cavalry_spread(0.0, 1.0);
        assert!((halt_hip - SPREAD_HIP_STAND).abs() < 1e-5);
        assert!((halt_ads - SPREAD_ADS_STAND).abs() < 1e-5);

        let gallop_hip = compute_cavalry_spread(9.5, 0.0);
        let gallop_ads = compute_cavalry_spread(9.5, 1.0);
        assert!((gallop_hip - SPREAD_HIP_GALLOP).abs() < 1e-5);
        assert!((gallop_ads - SPREAD_ADS_GALLOP).abs() < 1e-5);
        assert!(gallop_ads < gallop_hip * 0.10);
    }

    #[test]
    fn gallop_sway_zeroes_at_halt_and_dampens_in_ads() {
        assert_eq!(
            evaluate_gallop_sway(0.0, 1.2, 0.0, 1.0),
            ([0.0; 3], [0.0; 3])
        );
        let (hip_t, hip_r) = evaluate_gallop_sway(1.0, 1.1, 0.0, 1.0);
        let (ads_t, ads_r) = evaluate_gallop_sway(1.0, 1.1, 1.0, 1.0);
        assert!(hip_t[1].abs() > 0.005);
        assert!(ads_t[1].abs() < hip_t[1].abs() * 0.20);
        assert!(ads_r[0].abs() < hip_r[0].abs() * 0.20);
    }

    #[test]
    fn ray_aabb_exit_clears_own_mount_neck_and_ignores_away_shots() {
        let horse_box = [[-0.7, 0.0, -0.7], [0.7, 1.6, 0.7]];
        // Rider eye at y=2.35 firing forward-down through horse's front head/neck box:
        let t_exit = compute_ray_aabb_exit_distance(
            [0.0, 2.35, 0.0],
            [0.0, -0.65, 0.76],
            horse_box,
            MOUNT_BORE_CLEARANCE_INFLATE,
        )
        .expect("downward shot over horse neck should intersect inflated box");
        assert!(t_exit > 0.8 && t_exit < 2.2);

        // Rider firing straight up/level well above horse box:
        assert!(
            compute_ray_aabb_exit_distance(
                [0.0, 2.45, 0.0],
                [0.0, 0.1, 0.995],
                horse_box,
                MOUNT_BORE_CLEARANCE_INFLATE,
            )
            .is_none()
        );
    }

    #[test]
    fn spook_retreat_points_away_from_gunshot_and_routes_species_audio() {
        let dir = compute_spook_retreat_dir([10.0, 64.0, 10.0], [13.0, 64.0, 14.0], 42);
        assert!((dir[0] - 0.6).abs() < 1e-6);
        assert!((dir[1] - 0.8).abs() < 1e-6);

        let fallback = compute_spook_retreat_dir([5.0, 64.0, 5.0], [5.0, 64.0, 5.0], 12345);
        let norm = (fallback[0] * fallback[0] + fallback[1] * fallback[1]).sqrt();
        assert!((norm - 1.0).abs() < 1e-6);

        assert_eq!(
            spook_angry_sound_for_kind("minecraft:horse").map(|s| s.0),
            Some(SND_HORSE_ANGRY)
        );
        assert_eq!(
            spook_angry_sound_for_kind("minecraft:mule").map(|s| s.0),
            Some(SND_DONKEY_ANGRY)
        );
        assert_eq!(
            spook_angry_sound_for_kind("minecraft:trader_llama").map(|s| s.0),
            Some(SND_LLAMA_ANGRY)
        );
        assert!(spook_angry_sound_for_kind("minecraft:cow").is_none());
    }
}
