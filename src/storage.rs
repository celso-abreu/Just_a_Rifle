//! Storage & Display Systems ("Exposição & Guarda de Armas"):
//! 1. **Wooden Shelf (`minecraft:*_shelf`) Exclusive Horizontal Gun-Rack** — a single Winchester
//!    1873 spans all 3 shelf cubbies horizontally from center `slot = 1` (`~0.975` blocks wide):
//!    - Placing a Winchester onto an empty shelf (clicking left, center, or right) always centers
//!      it in `slot = 1`;
//!    - Placing a Winchester onto a shelf that already holds other items is refused;
//!    - Placing or hopper-pushing any other item onto a shelf that holds a Winchester is refused;
//!    - Clicking ANY of the 3 shelf sections with an empty main hand retrieves the Winchester (or
//!      swaps cleanly when holding another Winchester);
//!    - Redstone-powered multi-shelf hotbar swaps reject mixed 3-slot slices that would cram other
//!      items onto the same shelf as a Winchester, and hopper insertions into empty shelves
//!      auto-center into `slot = 1`.
//! 2. **Decorated Pot (`minecraft:decorated_pot`) Decorative Muzzle Tip** — whenever a Winchester
//!    is stored inside a Decorated Pot (via right-click or hopper), a subtle, realistic blued-steel
//!    muzzle crown + front sight blade + magazine cap (`just_a_rifle:special/winchester_pot_tip`)
//!    peeks out of the pot's dark top neck at a slight lean, persisting across chunk saves,
//!    syncing to clients via `POT_RIFLES`, and cleaning up automatically on hopper extraction or
//!    pot break/shatter.

use std::collections::BTreeMap;
use std::sync::atomic::Ordering;
use std::sync::Mutex;

use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentQueries, AttachmentQueriesMut, AttachmentType,
    ClientHost, Compound, EntityUuid, Flow, GameEventContext, Hand, Holder, Host, HostSide,
    HostTransaction, ITEMS, InteractionResult, InventoryMoveItemEvent, ItemResource, ItemStack,
    LevelRef, ModelInstance, Overlay, PlayLevelSoundAtPositionEvent, PlayerRef,
    RightClickBlockEvent, ServerHost, SoundSource, Tag, WorldDrawContext,
};

use crate::constants::*;
use crate::server::{cancel_reload_for_cavalry, rounds, send_sync_for_cavalry};
use crate::world_fx::{centered_row_major_3x4, sample_world_light};
use crate::{DECORATED_POT_BLOCK_KEY, RIFLE_KEY, RIFLE_MODELS, SERVER_TICKS};

// ---------------------------------------------------------------------------
// Persistent Chunk Attachments (`POT_RIFLES` & `RIFLE_SHELVES`)
// ---------------------------------------------------------------------------

pub(crate) fn encode_pot_rifles(entries: &Vec<[i32; 4]>) -> Result<Compound, AttachmentError> {
    let mut flat = Vec::with_capacity(entries.len() * 4);
    for &[x, y, z, facing] in entries {
        flat.extend_from_slice(&[x, y, z, facing]);
    }
    Ok([("pots".into(), Tag::IntArray(flat))].into())
}

pub(crate) fn decode_pot_rifles(data: &Compound) -> Result<Vec<[i32; 4]>, AttachmentError> {
    match data.get(&"pots".into()) {
        None => Ok(Vec::new()),
        Some(Tag::IntArray(flat)) if flat.len() % 4 == 0 => Ok(flat
            .chunks_exact(4)
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect()),
        _ => Err(AttachmentError::Decode),
    }
}

pub(crate) fn encode_rifle_shelves(entries: &Vec<[i32; 3]>) -> Result<Compound, AttachmentError> {
    let mut flat = Vec::with_capacity(entries.len() * 3);
    for &[x, y, z] in entries {
        flat.extend_from_slice(&[x, y, z]);
    }
    Ok([("shelves".into(), Tag::IntArray(flat))].into())
}

pub(crate) fn decode_rifle_shelves(data: &Compound) -> Result<Vec<[i32; 3]>, AttachmentError> {
    match data.get(&"shelves".into()) {
        None => Ok(Vec::new()),
        Some(Tag::IntArray(flat)) if flat.len() % 3 == 0 => {
            Ok(flat.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect())
        }
        _ => Err(AttachmentError::Decode),
    }
}

/// Client-synced chunk attachment tracking Decorated Pots holding a Winchester (`[x, y, z, facing]`).
pub(crate) static POT_RIFLES: AttachmentType<Vec<[i32; 4]>> = AttachmentType {
    namespace: MOD_ID,
    name: "pot_rifles",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: encode_pot_rifles,
        decode: decode_pot_rifles,
    }),
    copy_on_death: false,
    sync: true,
};

/// Server-persisted chunk attachment tracking Wooden Shelves holding a Winchester (`[x, y, z]`)
/// so read-only `Hooks::inventory_move_item` (`&dyn ServerHost`) immediately blocks hoppers from
/// pushing other items onto a rifle shelf even on the very first tick after a world reload.
pub(crate) static RIFLE_SHELVES: AttachmentType<Vec<[i32; 3]>> = AttachmentType {
    namespace: MOD_ID,
    name: "rifle_shelves",
    default: Vec::new,
    codec: Some(AttachmentCodec {
        encode: encode_rifle_shelves,
        decode: decode_rifle_shelves,
    }),
    copy_on_death: false,
    sync: false,
};

// ---------------------------------------------------------------------------
// Runtime State & Caches
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CachedShelfOccupancy {
    Empty,
    HasRifle,
    HasOtherItems,
}

#[derive(Clone)]
struct PendingPotClick {
    dimension: String,
    pos: [i32; 3],
    facing_idx: i32,
    tick: u64,
}

#[derive(Clone)]
struct PendingPotMutation {
    dimension: String,
    pos: [i32; 3],
    inserted: bool,
}

#[derive(Clone)]
struct PendingShelfTask {
    dimension: String,
    pos: [i32; 3],
    center_rifle: bool,
}

#[derive(Clone, Copy)]
struct ClientPotRifle {
    pos: [i32; 3],
    facing_idx: i32,
    light: mod_api::LightCoords,
}

static PENDING_POT_CLICKS: Mutex<Vec<PendingPotClick>> = Mutex::new(Vec::new());
static PENDING_POT_MUTATIONS: Mutex<Vec<PendingPotMutation>> = Mutex::new(Vec::new());
static PENDING_SHELF_TASKS: Mutex<Vec<PendingShelfTask>> = Mutex::new(Vec::new());
static SHELF_OCCUPANCY_CACHE: Mutex<BTreeMap<(String, [i32; 3]), CachedShelfOccupancy>> =
    Mutex::new(BTreeMap::new());
static CLIENT_POT_RIFLES: Mutex<Vec<ClientPotRifle>> = Mutex::new(Vec::new());

const SOUND_SHELF_PLACE: &str = "minecraft:block.shelf.place_item";
const SOUND_SHELF_TAKE: &str = "minecraft:block.shelf.take_item";
const SOUND_SHELF_SWAP: &str = "minecraft:block.shelf.single_swap";
const GAME_EVENT_ITEM_INTERACT_FINISH: &str = "minecraft:item_interact_finish";

pub(crate) fn reset_server_storage_state() {
    PENDING_POT_CLICKS.lock().unwrap().clear();
    PENDING_POT_MUTATIONS.lock().unwrap().clear();
    PENDING_SHELF_TASKS.lock().unwrap().clear();
    SHELF_OCCUPANCY_CACHE.lock().unwrap().clear();
}

pub(crate) fn clear_client_storage_state() {
    CLIENT_POT_RIFLES.lock().unwrap().clear();
}

pub(crate) fn queue_pot_rifle_removal(dimension: &str, pos: [i32; 3]) {
    let mut q = PENDING_POT_MUTATIONS.lock().unwrap();
    if q.len() < 128 {
        q.push(PendingPotMutation {
            dimension: dimension.to_string(),
            pos,
            inserted: false,
        });
    }
}

// ---------------------------------------------------------------------------
// Block & Facing Classifiers
// ---------------------------------------------------------------------------

pub(crate) fn strip_state_props(state_str: &str) -> &str {
    state_str.split('[').next().unwrap_or(state_str)
}

pub(crate) fn is_wooden_shelf_block_id(block_id: &str) -> bool {
    let id = strip_state_props(block_id);
    id.ends_with("_shelf")
        && !id.ends_with("bookshelf")
        && id.bytes().any(|b| b == b':')
}

pub(crate) fn facing_str_to_idx(facing: &str) -> i32 {
    match facing {
        "north" => 0,
        "east" => 1,
        "south" => 2,
        "west" => 3,
        _ => 2,
    }
}

pub(crate) fn facing_normal(facing: &str) -> Option<[i32; 3]> {
    match facing {
        "north" => Some([0, 0, -1]),
        "south" => Some([0, 0, 1]),
        "west" => Some([-1, 0, 0]),
        "east" => Some([1, 0, 0]),
        _ => None,
    }
}

fn left_step_for_facing(facing: &str) -> Option<[i32; 3]> {
    match facing {
        "north" => Some([1, 0, 0]),
        "east" => Some([0, 0, 1]),
        "south" => Some([-1, 0, 0]),
        "west" => Some([0, 0, -1]),
        _ => None,
    }
}

fn right_step_for_facing(facing: &str) -> Option<[i32; 3]> {
    left_step_for_facing(facing).map(|[dx, dy, dz]| [-dx, -dy, -dz])
}

fn block_id_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let st = level.block_state(host, pos)?;
    let raw = host.block_state_string(st)?;
    Some(strip_state_props(&raw).to_string())
}

fn is_decorated_pot_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    if let Some(pot_key) = DECORATED_POT_BLOCK_KEY.get().copied()
        && level.block(host, pos) == Some(pot_key)
    {
        return true;
    }
    block_id_at(host, level, pos).is_some_and(|id| id == DECORATED_POT_BLOCK)
}

fn is_wooden_shelf_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    block_id_at(host, level, pos).is_some_and(|id| is_wooden_shelf_block_id(&id))
}

fn chunk_pos_of(pos: [i32; 3]) -> [i32; 2] {
    [pos[0].div_euclid(16), pos[2].div_euclid(16)]
}

// ---------------------------------------------------------------------------
// Chunk Attachment Read/Write Helpers
// ---------------------------------------------------------------------------

fn set_pot_rifle_flag(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    facing_idx: i32,
    present: bool,
) {
    let holder = Holder::Chunk(chunk_pos_of(pos));
    let mut list = POT_RIFLES
        .get_existing(host, holder)
        .ok()
        .flatten()
        .unwrap_or_default();
    let before_len = list.len();
    list.retain(|&[x, y, z, _]| [x, y, z] != pos);
    if present {
        list.push([pos[0], pos[1], pos[2], facing_idx.clamp(0, 3)]);
        let _ = POT_RIFLES.set(host, holder, list);
    } else if list.len() != before_len {
        if list.is_empty() {
            let _ = POT_RIFLES.remove(host, holder);
        } else {
            let _ = POT_RIFLES.set(host, holder, list);
        }
    }
}

fn set_rifle_shelf_flag(
    host: &mut dyn ServerHost,
    dimension: &str,
    pos: [i32; 3],
    occ: CachedShelfOccupancy,
) {
    {
        let mut cache = SHELF_OCCUPANCY_CACHE.lock().unwrap();
        if cache.len() >= 512 && !cache.contains_key(&(dimension.to_string(), pos)) {
            cache.clear();
        }
        cache.insert((dimension.to_string(), pos), occ);
    }
    let holder = Holder::Chunk(chunk_pos_of(pos));
    let mut list = RIFLE_SHELVES
        .get_existing(host, holder)
        .ok()
        .flatten()
        .unwrap_or_default();
    let before_len = list.len();
    list.retain(|&p| p != pos);
    if occ == CachedShelfOccupancy::HasRifle {
        list.push(pos);
        let _ = RIFLE_SHELVES.set(host, holder, list);
    } else if list.len() != before_len {
        if list.is_empty() {
            let _ = RIFLE_SHELVES.remove(host, holder);
        } else {
            let _ = RIFLE_SHELVES.set(host, holder, list);
        }
    }
}

fn is_persisted_rifle_shelf_readonly(host: &dyn ServerHost, pos: [i32; 3]) -> bool {
    let Ok(query) = host.query(&RIFLE_SHELVES) else {
        return false;
    };
    for row in query.iter().flatten() {
        if row.value.contains(&pos) {
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Shelf Inspection & Powered-Swap Validation
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct ShelfSnapshot {
    slots: [Option<ItemStack>; 3],
    rifle_slot: Option<usize>,
    any_occupied: bool,
}

fn inspect_shelf_slots(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<ShelfSnapshot> {
    let rifle_key = RIFLE_KEY.get().copied()?;
    let cap = level.capability(host, &ITEMS, pos, None)?;
    if cap.size(host) != 3 {
        return None;
    }
    let mut slots: [Option<ItemStack>; 3] = [None, None, None];
    let mut rifle_slot = None;
    let mut any_occupied = false;
    for (idx, out_slot) in slots.iter_mut().enumerate() {
        let amt = cap.amount(host, idx);
        if amt > 0
            && let Some(res) = cap.resource(host, idx)
        {
            let st = res.to_stack(amt);
            any_occupied = true;
            if st.item() == rifle_key && rifle_slot.is_none() {
                rifle_slot = Some(idx);
            }
            *out_slot = Some(st);
        }
    }
    Some(ShelfSnapshot {
        slots,
        rifle_slot,
        any_occupied,
    })
}

fn occupancy_of(snap: &ShelfSnapshot) -> CachedShelfOccupancy {
    if snap.rifle_slot.is_some() {
        CachedShelfOccupancy::HasRifle
    } else if snap.any_occupied {
        CachedShelfOccupancy::HasOtherItems
    } else {
        CachedShelfOccupancy::Empty
    }
}

/// Validates a 3-slot hotbar slice (`Some(true)` = Winchester, `Some(false)` = other item,
/// `None` = empty) about to swap onto one powered Wooden Shelf:
/// - No Winchester in the slice -> always valid;
/// - A single Winchester in center slot `1` with `0` and `2` empty -> valid;
/// - Any Winchester mixed with other items or placed off-center (`slot 0` or `slot 2`) -> invalid.
pub(crate) fn validate_powered_shelf_hotbar_slice(slice: [Option<bool>; 3]) -> bool {
    let rifle_count = slice.iter().filter(|&&s| s == Some(true)).count();
    if rifle_count == 0 {
        return true;
    }
    slice == [None, Some(true), None]
}

fn powered_shelf_chain(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    facing: &str,
) -> Vec<[i32; 3]> {
    let (Some(left), Some(right)) = (left_step_for_facing(facing), right_step_for_facing(facing))
    else {
        return vec![pos];
    };
    let mut result = vec![pos];
    for (dir, end_name, prepend) in [(left, "left", true), (right, "right", false)] {
        for step in 1..3 {
            let p = [
                pos[0] + dir[0] * step,
                pos[1] + dir[1] * step,
                pos[2] + dir[2] * step,
            ];
            if !is_wooden_shelf_at(host, level, p) {
                break;
            }
            let p_powered = level
                .block_property(host, p, "powered")
                .is_some_and(|v| v == "true");
            let p_facing = level.block_property(host, p, "facing");
            if !p_powered || p_facing.as_deref() != Some(facing) {
                break;
            }
            let part = level
                .block_property(host, p, "side_chain")
                .unwrap_or_else(|| "unconnected".to_string());
            if part == "center" || part == end_name {
                if prepend {
                    result.insert(0, p);
                } else {
                    result.push(p);
                }
            }
            if part != "center" {
                break;
            }
        }
    }
    result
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

// ---------------------------------------------------------------------------
// Server Interaction Hooks (`right_click_block`, `play_level_sound`, `inventory_move_item`)
// ---------------------------------------------------------------------------

pub(crate) fn on_right_click_block(
    host: HostSide<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Flow {
    let HostSide::Server(host) = host else {
        return Flow::Continue;
    };
    if event.click.hand != Hand::Main {
        return Flow::Continue;
    }
    let Some(rifle_key) = RIFLE_KEY.get().copied() else {
        return Flow::Continue;
    };
    let Some(player) = host.player(EntityUuid(event.click.player)) else {
        return Flow::Continue;
    };
    if player.is_spectator(host).unwrap_or(false) {
        return Flow::Continue;
    }
    let Some(level) = player.entity().level(host) else {
        return Flow::Continue;
    };
    let pos = event.click.pos;
    let dim = host.dimension().to_string();

    // Match vanilla `useItemOn` sneak gate: sneaking with either hand full skips block interaction.
    let sneaking = player.entity().is_shift_key_down(host).unwrap_or(false);
    let (_, main_stack_probe) = selected_hotbar_slot_stack(host, player).unwrap_or((0, None));
    let off_occupied = player
        .inventory_slots(host)
        .is_some_and(|slots| slots.iter().any(|(idx, _)| *idx == 40));
    if sneaking && (main_stack_probe.is_some() || off_occupied) {
        return Flow::Continue;
    }

    // 1. Decorated Pot: record candidate right-click when holding a Winchester so
    //    `on_server_level_sound_for_storage` confirms actual insertion (`block.decorated_pot.insert`).
    if is_decorated_pot_at(host, level, pos) {
        if event.click.stack.is_some_and(|st| st.item() == rifle_key) {
            let facing = level
                .block_property(host, pos, "facing")
                .unwrap_or_else(|| "south".to_string());
            let now = SERVER_TICKS.load(Ordering::Relaxed);
            let mut clicks = PENDING_POT_CLICKS.lock().unwrap();
            clicks.retain(|c| now.saturating_sub(c.tick) <= 2);
            if clicks.len() < 32 {
                clicks.push(PendingPotClick {
                    dimension: dim,
                    pos,
                    facing_idx: facing_str_to_idx(&facing),
                    tick: now,
                });
            }
        }
        return Flow::Continue;
    }

    // 2. Wooden Shelf (`*_shelf`): enforce exclusive 1-Winchester-per-shelf horizontal gun rack.
    if !is_wooden_shelf_at(host, level, pos) {
        return Flow::Continue;
    }
    let Some(facing) = level.block_property(host, pos, "facing") else {
        return Flow::Continue;
    };
    if facing_normal(&facing) != Some(event.click.hit.face) {
        // Only the open front face of a Wooden Shelf interacts with items.
        return Flow::Continue;
    }
    let powered = level
        .block_property(host, pos, "powered")
        .is_some_and(|v| v == "true");

    if powered {
        // Validate redstone-powered hotbar swap across the connected shelf chain (`1..=3` shelves).
        let chain = powered_shelf_chain(host, level, pos, &facing);
        let inv_slots = player.inventory_slots(host).unwrap_or_default();
        let count = chain.len() as i32;
        for i in 0..count {
            let mut slice: [Option<bool>; 3] = [None, None, None];
            for n in 0..3_i32 {
                let hotbar_idx = 9 - (count - i) * 3 + n;
                if (0..9).contains(&hotbar_idx) {
                    slice[n as usize] = inv_slots
                        .iter()
                        .find(|(s, _)| *s == hotbar_idx as u32)
                        .map(|(_, st)| st.item() == rifle_key);
                }
            }
            if !validate_powered_shelf_hotbar_slice(slice) {
                *event.cancellation_result = InteractionResult::Fail;
                return Flow::Cancel;
            }
        }
        // Schedule post-swap cache refresh for every shelf in the powered chain.
        {
            let mut tasks = PENDING_SHELF_TASKS.lock().unwrap();
            for p in chain {
                if tasks.len() < 128 {
                    tasks.push(PendingShelfTask {
                        dimension: dim.clone(),
                        pos: p,
                        center_rifle: true,
                    });
                }
            }
        }
        return Flow::Continue;
    }

    let Some(snap) = inspect_shelf_slots(host, level, pos) else {
        return Flow::Continue;
    };
    let Some((sel_slot, held_opt)) = selected_hotbar_slot_stack(host, player) else {
        return Flow::Continue;
    };
    let held_is_rifle = held_opt.as_ref().is_some_and(|st| st.item() == rifle_key);
    let creative = player.is_creative(host).unwrap_or(false);

    match (snap.rifle_slot, held_is_rifle, held_opt) {
        // Shelf currently displays a Winchester:
        (Some(r_slot), false, None) => {
            // Empty hand clicking ANY of the 3 shelf sections retrieves the Winchester!
            let Some(stored_rifle) = snap.slots[r_slot].clone() else {
                return Flow::Continue;
            };
            let Some(cap) = level.capability(host, &ITEMS, pos, None) else {
                return Flow::Continue;
            };
            let res = ItemResource::of(&stored_rifle);
            let extracted = host.transaction(|host, tx| {
                if cap.extract(host, tx, r_slot, &res, 1) == 1 {
                    Ok(())
                } else {
                    Err(())
                }
            });
            if extracted.is_err() {
                return Flow::Continue;
            }
            let loaded = rounds(&stored_rifle);
            if player
                .set_inventory_slot(host, sel_slot, Some(stored_rifle.clone()))
                .is_err()
            {
                // Roll back into center slot 1 if player inventory write unexpectedly failed.
                if let Some(cap2) = level.capability(host, &ITEMS, pos, None) {
                    let _ = host.transaction(|host, tx| {
                        let _ = cap2.insert(host, tx, 1, &res, 1);
                        Ok::<(), ()>(())
                    });
                }
                return Flow::Continue;
            }
            set_rifle_shelf_flag(host, &dim, pos, CachedShelfOccupancy::Empty);
            emit_shelf_feedback(host, level, player, pos, SOUND_SHELF_TAKE);
            send_sync_for_cavalry(host, player, SYNC_SCABBARD_DRAWN, loaded);
            *event.cancellation_result = InteractionResult::Success;
            Flow::Cancel
        }
        (Some(r_slot), true, Some(held_rifle)) => {
            // Holding another Winchester swaps rifles cleanly in center `slot = 1`.
            let Some(stored_rifle) = snap.slots[r_slot].clone() else {
                return Flow::Continue;
            };
            cancel_reload_for_cavalry(host, player);
            let Some(cap) = level.capability(host, &ITEMS, pos, None) else {
                return Flow::Continue;
            };
            let out_res = ItemResource::of(&stored_rifle);
            let in_res = ItemResource::of(&held_rifle);
            let swapped = host.transaction(|host, tx| {
                if cap.extract(host, tx, r_slot, &out_res, 1) == 1
                    && cap.insert(host, tx, 1, &in_res, 1) == 1
                {
                    Ok(())
                } else {
                    Err(())
                }
            });
            if swapped.is_err() {
                return Flow::Continue;
            }
            let loaded = rounds(&stored_rifle);
            let _ = player.set_inventory_slot(host, sel_slot, Some(stored_rifle));
            set_rifle_shelf_flag(host, &dim, pos, CachedShelfOccupancy::HasRifle);
            emit_shelf_feedback(host, level, player, pos, SOUND_SHELF_SWAP);
            send_sync_for_cavalry(host, player, SYNC_SCABBARD_DRAWN, loaded);
            *event.cancellation_result = InteractionResult::Success;
            Flow::Cancel
        }
        (Some(_), false, Some(_)) => {
            // Refuse placing/swapping any non-rifle item onto a shelf occupied by a Winchester.
            set_rifle_shelf_flag(host, &dim, pos, CachedShelfOccupancy::HasRifle);
            *event.cancellation_result = InteractionResult::Fail;
            Flow::Cancel
        }
        // Shelf has NO Winchester, and player holds a Winchester:
        (None, true, Some(held_rifle)) => {
            if snap.any_occupied {
                // Shelf already holds other items — require an empty shelf for the full-width rifle.
                set_rifle_shelf_flag(host, &dim, pos, CachedShelfOccupancy::HasOtherItems);
                *event.cancellation_result = InteractionResult::Fail;
                return Flow::Cancel;
            }
            cancel_reload_for_cavalry(host, player);
            let Some(cap) = level.capability(host, &ITEMS, pos, None) else {
                return Flow::Continue;
            };
            let in_res = ItemResource::of(&held_rifle);
            let placed = host.transaction(|host, tx| {
                if cap.insert(host, tx, 1, &in_res, 1) == 1 {
                    Ok(())
                } else {
                    Err(())
                }
            });
            if placed.is_err() {
                return Flow::Continue;
            }
            if !creative {
                let _ = player.set_inventory_slot(host, sel_slot, None);
            }
            set_rifle_shelf_flag(host, &dim, pos, CachedShelfOccupancy::HasRifle);
            emit_shelf_feedback(host, level, player, pos, SOUND_SHELF_PLACE);
            if !creative {
                send_sync_for_cavalry(host, player, SYNC_SCABBARD_STOWED, 0);
            }
            *event.cancellation_result = InteractionResult::Success;
            Flow::Cancel
        }
        // Ordinary items on an ordinary shelf: 100% vanilla behavior, but refresh cache afterward.
        (None, _, _) => {
            let mut tasks = PENDING_SHELF_TASKS.lock().unwrap();
            if tasks.len() < 128 {
                tasks.push(PendingShelfTask {
                    dimension: dim,
                    pos,
                    center_rifle: false,
                });
            }
            Flow::Continue
        }
    }
}

fn emit_shelf_feedback(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    pos: [i32; 3],
    sound_id: &str,
) {
    let center = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    level.play_sound(host, sound_id, center, SoundSource::Blocks, 1.0, 1.0);
    let affected = level.block_state(host, pos);
    level.game_event(
        host,
        GAME_EVENT_ITEM_INTERACT_FINISH,
        center,
        GameEventContext {
            source_entity: Some(player.entity()),
            affected_state: affected,
        },
    );
}

/// Confirms a player right-click Winchester insertion into a `minecraft:decorated_pot` at the exact
/// moment the server emits `minecraft:block.decorated_pot.insert` (`pot_item` was empty).
pub(crate) fn on_server_level_sound_for_storage(
    host: &mut dyn ServerHost,
    event: &PlayLevelSoundAtPositionEvent,
) {
    if event.sound.namespace() != "minecraft" || event.sound.path() != "block.decorated_pot.insert"
    {
        return;
    }
    let now = SERVER_TICKS.load(Ordering::Relaxed);
    let pos = [
        event.position[0].floor() as i32,
        event.position[1].floor() as i32,
        event.position[2].floor() as i32,
    ];
    let dim = host.dimension();
    let matched_facing = {
        let mut clicks = PENDING_POT_CLICKS.lock().unwrap();
        if let Some(idx) = clicks.iter().position(|c| {
            c.pos == pos && c.dimension == dim && now.saturating_sub(c.tick) <= 2
        }) {
            Some(clicks.remove(idx).facing_idx)
        } else {
            None
        }
    };
    if let Some(facing_idx) = matched_facing {
        set_pot_rifle_flag(host, pos, facing_idx, true);
    }
}

/// Enforces Wooden Shelf exclusivity and tracks Decorated Pot transfers during hopper automation
/// (`Hooks::inventory_move_item`, read-only `host: &dyn ServerHost`).
pub(crate) fn on_inventory_move_item(
    host: &dyn ServerHost,
    event: &mut InventoryMoveItemEvent<'_>,
) -> Flow {
    let dim = host.dimension().to_string();
    let Some(level) = host.level(&dim) else {
        return Flow::Continue;
    };
    let moving_rifle = event.item == WINCHESTER;

    // 1. Decorated Pot hopper insert/extract tracking.
    if moving_rifle {
        if is_decorated_pot_at(host, level, event.destination) {
            let mut q = PENDING_POT_MUTATIONS.lock().unwrap();
            if q.len() < 128 {
                q.push(PendingPotMutation {
                    dimension: dim.clone(),
                    pos: event.destination,
                    inserted: true,
                });
            }
        }
        if is_decorated_pot_at(host, level, event.source) {
            let mut q = PENDING_POT_MUTATIONS.lock().unwrap();
            if q.len() < 128 {
                q.push(PendingPotMutation {
                    dimension: dim.clone(),
                    pos: event.source,
                    inserted: false,
                });
            }
        }
    }

    // 2. Wooden Shelf source extraction: refresh shelf occupancy after the hopper pulls an item out.
    if is_wooden_shelf_at(host, level, event.source) {
        let mut tasks = PENDING_SHELF_TASKS.lock().unwrap();
        if tasks.len() < 128 {
            tasks.push(PendingShelfTask {
                dimension: dim.clone(),
                pos: event.source,
                center_rifle: false,
            });
        }
    }

    // 3. Wooden Shelf destination exclusivity.
    if is_wooden_shelf_at(host, level, event.destination) {
        let cached = SHELF_OCCUPANCY_CACHE
            .lock()
            .unwrap()
            .get(&(dim.clone(), event.destination))
            .copied();
        let persisted_rifle = is_persisted_rifle_shelf_readonly(host, event.destination);

        if persisted_rifle || cached == Some(CachedShelfOccupancy::HasRifle) {
            // A shelf displaying a Winchester is completely full — block all hopper insertions.
            return Flow::Cancel;
        }

        if moving_rifle {
            match cached {
                Some(CachedShelfOccupancy::Empty) => {
                    // Allow insertion into empty shelf, then immediately move slot 0 -> center slot 1
                    // at `level_tick_post` and mark `HasRifle`.
                    SHELF_OCCUPANCY_CACHE
                        .lock()
                        .unwrap()
                        .insert((dim.clone(), event.destination), CachedShelfOccupancy::HasRifle);
                    let mut tasks = PENDING_SHELF_TASKS.lock().unwrap();
                    if tasks.len() < 128 {
                        tasks.push(PendingShelfTask {
                            dimension: dim,
                            pos: event.destination,
                            center_rifle: true,
                        });
                    }
                    return Flow::Continue;
                }
                Some(CachedShelfOccupancy::HasOtherItems) | Some(CachedShelfOccupancy::HasRifle) => {
                    return Flow::Cancel;
                }
                None => {
                    // First hopper attempt on an unprobed shelf (e.g., tick 1 after world reload):
                    // probe authoritative `ITEMS` slots in `level_tick_post` first so we never mix
                    // a Winchester onto a shelf that already had saved items; hopper retries in 8t.
                    let mut tasks = PENDING_SHELF_TASKS.lock().unwrap();
                    if tasks.len() < 128 {
                        tasks.push(PendingShelfTask {
                            dimension: dim,
                            pos: event.destination,
                            center_rifle: false,
                        });
                    }
                    return Flow::Cancel;
                }
            }
        } else {
            // Non-rifle item pushed into a shelf without a Winchester: refresh occupancy cache.
            let mut tasks = PENDING_SHELF_TASKS.lock().unwrap();
            if tasks.len() < 128 {
                tasks.push(PendingShelfTask {
                    dimension: dim,
                    pos: event.destination,
                    center_rifle: false,
                });
            }
        }
    }

    Flow::Continue
}

// ---------------------------------------------------------------------------
// Server Dimension Tick (`level_tick_post`) Maintenance
// ---------------------------------------------------------------------------

pub(crate) fn tick_server_storage(host: &mut dyn ServerHost, now: u64) {
    let cur_dim = host.dimension().to_string();
    let Some(level) = host.level(&cur_dim) else {
        return;
    };
    if !level.in_place(host) {
        return;
    }

    // 1. Apply queued Decorated Pot mutations for this dimension.
    {
        let mut mutations = PENDING_POT_MUTATIONS.lock().unwrap();
        if !mutations.is_empty() {
            let mut rest = Vec::new();
            for m in core::mem::take(&mut *mutations) {
                if m.dimension != cur_dim {
                    rest.push(m);
                    continue;
                }
                if m.inserted && is_decorated_pot_at(host, level, m.pos) {
                    let facing = level
                        .block_property(host, m.pos, "facing")
                        .unwrap_or_else(|| "south".to_string());
                    set_pot_rifle_flag(host, m.pos, facing_str_to_idx(&facing), true);
                } else {
                    set_pot_rifle_flag(host, m.pos, 0, false);
                }
            }
            *mutations = rest;
        }
    }

    // 2. Apply queued Wooden Shelf slot probes & hopper center-slot normalizations.
    {
        let mut tasks = PENDING_SHELF_TASKS.lock().unwrap();
        if !tasks.is_empty() {
            let mut rest = Vec::new();
            for t in core::mem::take(&mut *tasks) {
                if t.dimension != cur_dim {
                    rest.push(t);
                    continue;
                }
                if !is_wooden_shelf_at(host, level, t.pos) {
                    set_rifle_shelf_flag(host, &cur_dim, t.pos, CachedShelfOccupancy::Empty);
                    continue;
                }
                let Some(mut snap) = inspect_shelf_slots(host, level, t.pos) else {
                    continue;
                };
                if t.center_rifle
                    && let Some(r_slot) = snap.rifle_slot
                    && r_slot != 1
                    && snap.slots[1].is_none()
                    && let Some(rifle_stack) = snap.slots[r_slot].clone()
                    && let Some(cap) = level.capability(host, &ITEMS, t.pos, None)
                {
                    let res = ItemResource::of(&rifle_stack);
                    let _ = host.transaction(|host, tx| {
                        if cap.extract(host, tx, r_slot, &res, 1) == 1
                            && cap.insert(host, tx, 1, &res, 1) == 1
                        {
                            Ok(())
                        } else {
                            Err(())
                        }
                    });
                    if let Some(updated) = inspect_shelf_slots(host, level, t.pos) {
                        snap = updated;
                    }
                }
                set_rifle_shelf_flag(host, &cur_dim, t.pos, occupancy_of(&snap));
            }
            *tasks = rest;
        }
    }

    // 3. Periodic lightweight pruning (`0` work when no pots/shelves hold a Winchester):
    //    cleans up saved chunk attachments whenever a Decorated Pot or Shelf is mined, shattered,
    //    exploded, or replaced.
    if now % 10 == 0 {
        if let Ok(pot_query) = host.query_mut(&POT_RIFLES) {
            let mut updates = Vec::new();
            for row in pot_query.iter().flatten() {
                let mut filtered = row.value().clone();
                filtered.retain(|&[x, y, z, _]| {
                    !level.is_loaded(host, [x, y, z]) || is_decorated_pot_at(host, level, [x, y, z])
                });
                if filtered.len() != row.value().len() {
                    updates.push((row, filtered));
                }
            }
            for (row, filtered) in updates {
                if filtered.is_empty() {
                    let _ = row.remove(host);
                } else {
                    let _ = row.set(host, filtered);
                }
            }
        }

        if let Ok(shelf_query) = host.query_mut(&RIFLE_SHELVES) {
            let mut positions_to_verify = Vec::new();
            for row in shelf_query.iter().flatten() {
                for &p in row.value() {
                    if level.is_loaded(host, p) {
                        positions_to_verify.push(p);
                    }
                }
            }
            for p in positions_to_verify {
                if !is_wooden_shelf_at(host, level, p) {
                    set_rifle_shelf_flag(host, &cur_dim, p, CachedShelfOccupancy::Empty);
                } else if let Some(snap) = inspect_shelf_slots(host, level, p) {
                    set_rifle_shelf_flag(host, &cur_dim, p, occupancy_of(&snap));
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Client Decorated Pot Muzzle-Tip Sync & World Rendering
// ---------------------------------------------------------------------------

const POT_TIP_SCALE: f32 = 0.58;
const POT_TIP_PITCH_DEG: f32 = 77.0; // 13° natural lean from vertical against the inner rim
const POT_TIP_ORIGIN_Y_OFFSET: f64 = 1.280;
const POT_TIP_RIM_RADIAL_OFFSET: f64 = 0.040;
const POT_TIP_MAX_RENDER_DIST_SQ: f64 = 64.0 * 64.0;

/// Computes the deterministic `(origin, yaw_deg)` for a Winchester barrel tip peeking out of the
/// Decorated Pot at `pos` with cardinal `facing_idx` (`0=N, 1=E, 2=S, 3=W`).
pub(crate) fn pot_tip_world_placement(pos: [i32; 3], facing_idx: i32) -> ([f64; 3], f32) {
    let base_yaw = match facing_idx & 3 {
        0 => 180.0_f32, // North-facing pot: lean slightly toward north-front corner
        1 => 90.0_f32,  // East-facing pot
        2 => 0.0_f32,   // South-facing pot
        _ => 270.0_f32, // West-facing pot
    };
    // Subtle deterministic corner variation (`+18° .. +34°`) so multiple pots look naturally placed
    // while keeping the front sight silhouette readable from the front of the pot.
    let hash = (pos[0] as u32)
        .wrapping_mul(0x27D4_EB2D)
        .wrapping_add((pos[1] as u32).wrapping_mul(0x1656_67B1))
        .wrapping_add((pos[2] as u32).wrapping_mul(0x9E37_79B9));
    let jitter_deg = 18.0 + ((hash & 0xFF) as f32 / 255.0) * 16.0;
    let yaw_deg = (base_yaw + jitter_deg).rem_euclid(360.0);
    let (sy, cy) = yaw_deg.to_radians().sin_cos();

    // Lean direction in world XZ is `(-sy, -cy)` (matching `-col_z` where muzzle `z_c = -0.25` points).
    let origin = [
        f64::from(pos[0]) + 0.5 + f64::from(-sy) * POT_TIP_RIM_RADIAL_OFFSET,
        f64::from(pos[1]) + POT_TIP_ORIGIN_Y_OFFSET,
        f64::from(pos[2]) + 0.5 + f64::from(-cy) * POT_TIP_RIM_RADIAL_OFFSET,
    ];
    (origin, yaw_deg)
}

/// Right-handed (`det > 0`) `3x4` instance matrix orienting `winchester_pot_tip` (`muzzle` at
/// `z_c = -0.25`, `stem` at `z_c = +0.25`, `front sight` at `+Y`) upward out of the pot's neck.
pub(crate) fn pot_tip_instance_transform(yaw_deg: f32, pitch_deg: f32, scale: f32) -> [f32; 12] {
    let (sy, cy) = yaw_deg.to_radians().sin_cos();
    let (sp, cp) = pitch_deg.to_radians().sin_cos();
    let s = scale.max(0.01);
    let col_x = [cy * s, 0.0, -sy * s];
    let col_y = [(sy * sp) * s, cp * s, (cy * sp) * s];
    let col_z = [(sy * cp) * s, -sp * s, (cy * cp) * s];
    centered_row_major_3x4(col_x, col_y, col_z)
}

pub(crate) fn sync_client_pot_rifles_tick(host: &mut dyn ClientHost, tick: u64) {
    if tick % 2 != 0 {
        return;
    }
    let dim = host.dimension().to_string();
    let Some(level) = host.level(&dim) else {
        CLIENT_POT_RIFLES.lock().unwrap().clear();
        return;
    };
    let cam_pos = host
        .camera_entity()
        .and_then(|e| e.position(host))
        .unwrap_or([0.0, 64.0, 0.0]);

    let mut visible = Vec::new();
    if let Ok(query) = host.query(&POT_RIFLES) {
        for row in query.iter().flatten() {
            for &[x, y, z, stored_facing] in row.value {
                let dx = (f64::from(x) + 0.5) - cam_pos[0];
                let dy = (f64::from(y) + 1.25) - cam_pos[1];
                let dz = (f64::from(z) + 0.5) - cam_pos[2];
                if dx * dx + dy * dy + dz * dz > POT_TIP_MAX_RENDER_DIST_SQ {
                    continue;
                }
                if !is_decorated_pot_at(host, level, [x, y, z]) {
                    continue;
                }
                let live_facing = level
                    .block_property(host, [x, y, z], "facing")
                    .map(|f| facing_str_to_idx(&f))
                    .unwrap_or(stored_facing);
                let light = sample_world_light(host, &dim, [x, y + 1, z]);
                visible.push(ClientPotRifle {
                    pos: [x, y, z],
                    facing_idx: live_facing,
                    light,
                });
            }
        }
    }
    *CLIENT_POT_RIFLES.lock().unwrap() = visible;
}

pub(crate) fn submit_pot_rifle_tips(draw: &mut dyn WorldDrawContext) {
    let Some(models) = *RIFLE_MODELS.lock().unwrap() else {
        return;
    };
    let pots = CLIENT_POT_RIFLES.lock().unwrap();
    if pots.is_empty() {
        return;
    }
    let mut instances = Vec::with_capacity(pots.len());
    for pot in pots.iter() {
        let (origin, yaw_deg) = pot_tip_world_placement(pot.pos, pot.facing_idx);
        let transform = pot_tip_instance_transform(yaw_deg, POT_TIP_PITCH_DEG, POT_TIP_SCALE);
        instances.push(ModelInstance::new(
            origin,
            transform,
            0xFF_FF_FF_FF,
            pot.light,
            Overlay::NONE,
        ));
    }
    let _ = draw.draw_model_instances(models.pot_tip, &instances);
}

// ---------------------------------------------------------------------------
// Unit Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn det3(m: [f32; 12]) -> f32 {
        let (a, b, c) = (m[0], m[1], m[2]);
        let (d, e, f) = (m[4], m[5], m[6]);
        let (g, h, i) = (m[8], m[9], m[10]);
        a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
    }

    fn apply3x4(m: [f32; 12], p: [f32; 3]) -> [f32; 3] {
        [
            m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + m[3],
            m[4] * p[0] + m[5] * p[1] + m[6] * p[2] + m[7],
            m[8] * p[0] + m[9] * p[1] + m[10] * p[2] + m[11],
        ]
    }

    #[test]
    fn wooden_shelf_classifier_matches_all_shelf_woods_and_rejects_bookshelves() {
        for wood in [
            "oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "mangrove", "cherry",
            "pale_oak", "bamboo", "crimson", "warped",
        ] {
            let id = format!("minecraft:{wood}_shelf[facing=south,powered=false]");
            assert!(is_wooden_shelf_block_id(&id), "failed to match {id}");
        }
        assert!(!is_wooden_shelf_block_id("minecraft:bookshelf"));
        assert!(!is_wooden_shelf_block_id("minecraft:chiseled_bookshelf[facing=north]"));
        assert!(!is_wooden_shelf_block_id("minecraft:decorated_pot"));
    }

    #[test]
    fn powered_shelf_hotbar_slice_enforces_exclusive_centered_rifle_rule() {
        assert!(validate_powered_shelf_hotbar_slice([None, None, None]));
        assert!(validate_powered_shelf_hotbar_slice([
            Some(false),
            Some(false),
            Some(false)
        ]));
        assert!(validate_powered_shelf_hotbar_slice([None, Some(true), None]));

        // Reject mixed items + rifle or off-center rifles.
        assert!(!validate_powered_shelf_hotbar_slice([
            Some(true),
            None,
            None
        ]));
        assert!(!validate_powered_shelf_hotbar_slice([
            None,
            None,
            Some(true)
        ]));
        assert!(!validate_powered_shelf_hotbar_slice([
            Some(false),
            Some(true),
            None
        ]));
        assert!(!validate_powered_shelf_hotbar_slice([
            Some(true),
            Some(true),
            None
        ]));
    }

    #[test]
    fn pot_rifles_and_shelves_codecs_roundtrip_and_reject_corrupt_lengths() {
        let pots = vec![[10, 64, -20, 2], [-5, 70, 33, 0]];
        let encoded_pots = encode_pot_rifles(&pots).unwrap();
        assert_eq!(decode_pot_rifles(&encoded_pots).unwrap(), pots);

        let bad_pots: Compound = [("pots".into(), Tag::IntArray(vec![1, 2, 3]))].into();
        assert!(decode_pot_rifles(&bad_pots).is_err());

        let shelves = vec![[1, 65, 2], [-14, 80, 99]];
        let encoded_shelves = encode_rifle_shelves(&shelves).unwrap();
        assert_eq!(decode_rifle_shelves(&encoded_shelves).unwrap(), shelves);

        let bad_shelves: Compound = [("shelves".into(), Tag::IntArray(vec![1, 2]))].into();
        assert!(decode_rifle_shelves(&bad_shelves).is_err());
    }

    #[test]
    fn pot_tip_transform_is_right_handed_and_stays_inside_pot_neck_bounds() {
        for facing in 0..4 {
            let pos = [12, 64, -8];
            let (origin, yaw) = pot_tip_world_placement(pos, facing);
            let m = pot_tip_instance_transform(yaw, POT_TIP_PITCH_DEG, POT_TIP_SCALE);

            // Positive determinant prevents inside-out backfaces.
            let expected_det = POT_TIP_SCALE.powi(3);
            assert!(
                (det3(m) - expected_det).abs() < 1e-4,
                "bad determinant {} vs {}",
                det3(m),
                expected_det
            );

            // Muzzle crown (`z = 4/16 = 0.25` in `[0..1]`) peeks ~0.17 blocks above `Y = 1.250` rim.
            let muzzle_rel = apply3x4(m, [0.5, 0.5, 0.25]);
            let muzzle_y = origin[1] + f64::from(muzzle_rel[1]) - f64::from(pos[1]);
            assert!(
                (1.38..=1.46).contains(&muzzle_y),
                "unexpected muzzle height {muzzle_y}"
            );

            // Stem base (`z = 12/16 = 0.75` in `[0..1]`) stays safely inside the opaque `Y = 1.0625..1.25`
            // neck/collar (`|dx|, |dz| < 0.10` around block center `[0.5, 0.5]`).
            let stem_rel = apply3x4(m, [0.5, 0.5, 0.75]);
            let stem_x = origin[0] + f64::from(stem_rel[0]) - (f64::from(pos[0]) + 0.5);
            let stem_y = origin[1] + f64::from(stem_rel[1]) - f64::from(pos[1]);
            let stem_z = origin[2] + f64::from(stem_rel[2]) - (f64::from(pos[2]) + 0.5);
            assert!(
                (1.08..=1.22).contains(&stem_y),
                "stem base y {stem_y} outside collar"
            );
            assert!(
                stem_x.abs() < 0.10 && stem_z.abs() < 0.10,
                "stem base ({stem_x}, {stem_z}) too close to pot neck wall"
            );
        }
    }
}
