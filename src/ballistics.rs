//! `.44-40` terminal ballistics: sub-tick 3D ray-AABB headshot geometry,
//! smooth long-range velocity/damage falloff (`> 40 m`), and short-lived
//! `projectile_impact` -> `living_damage_pre` impact handoff.

use std::sync::Mutex;

use crate::constants::{
    MINECART_SHOT_PUSH, RICOCHET_MAX_COS_NORMAL, RICOCHET_MIN_SPEED_BPT, RICOCHET_SPEED_RETENTION,
    SHIELD_MIN_RIFLE_WEAR, SHIELD_RIFLE_KNOCKBACK,
};

/// Precision cranial impact multiplier (`14.0 * 1.5 = 21.0` HP = `10.5` hearts).
pub(crate) const HEADSHOT_MULTIPLIER: f32 = 1.5;
/// Full-power `.44-40` flat-damage plateau (`0 ..= 40` blocks).
pub(crate) const FALLOFF_START_METERS: f64 = 40.0;
/// Extreme frontier range where smooth Hermite falloff levels off (`110` blocks).
pub(crate) const FALLOFF_END_METERS: f64 = 110.0;
/// Minimum retained `.44-40` damage factor at `>= 110` blocks (`72%`).
pub(crate) const FALLOFF_FLOOR_MULTIPLIER: f32 = 0.72;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BallisticEvaluation {
    pub(crate) is_headshot: bool,
    pub(crate) total_multiplier: f32,
}

#[derive(Clone, Copy, Debug)]
struct PendingBulletImpact {
    projectile_id: u32,
    owner_id: i32,
    target_id: i32,
    eval: BallisticEvaluation,
    age_ticks: u8,
}

#[derive(Clone, Copy, Debug)]
struct PendingShieldBlock {
    projectile_id: u32,
    owner_id: i32,
    target_id: i32,
    distance_multiplier: f32,
    age_ticks: u8,
}

static PENDING_IMPACTS: Mutex<Vec<PendingBulletImpact>> = Mutex::new(Vec::new());
static PENDING_SHIELD_BLOCKS: Mutex<Vec<PendingShieldBlock>> = Mutex::new(Vec::new());

pub(crate) fn clear_all_pending_impacts() {
    if let Ok(mut list) = PENDING_IMPACTS.lock() {
        list.clear();
    }
    if let Ok(mut list) = PENDING_SHIELD_BLOCKS.lock() {
        list.clear();
    }
}

pub(crate) fn tick_pending_impacts() {
    if let Ok(mut list) = PENDING_IMPACTS.lock() {
        list.retain_mut(|entry| {
            entry.age_ticks = entry.age_ticks.saturating_add(1);
            entry.age_ticks <= 4
        });
    }
    if let Ok(mut list) = PENDING_SHIELD_BLOCKS.lock() {
        list.retain_mut(|entry| {
            entry.age_ticks = entry.age_ticks.saturating_add(1);
            entry.age_ticks <= 4
        });
    }
}

pub(crate) fn record_pending_shield_block(
    projectile_id: u32,
    owner_id: i32,
    target_id: i32,
    distance_multiplier: f32,
) {
    if let Ok(mut list) = PENDING_SHIELD_BLOCKS.lock() {
        if list.len() >= 64 {
            list.remove(0);
        }
        list.push(PendingShieldBlock {
            projectile_id,
            owner_id,
            target_id,
            distance_multiplier,
            age_ticks: 0,
        });
    }
}

pub(crate) fn take_pending_shield_block(
    projectile_id: u32,
    owner_id: i32,
    target_id: i32,
) -> Option<f32> {
    let Ok(mut list) = PENDING_SHIELD_BLOCKS.lock() else {
        return None;
    };
    let idx = list
        .iter()
        .rposition(|e| {
            projectile_id != 0 && e.projectile_id == projectile_id && e.target_id == target_id
        })
        .or_else(|| {
            list.iter()
                .rposition(|e| e.owner_id == owner_id && e.target_id == target_id)
        })?;
    Some(list.swap_remove(idx).distance_multiplier)
}

pub(crate) fn record_pending_impact(
    projectile_id: u32,
    owner_id: i32,
    target_id: i32,
    eval: BallisticEvaluation,
) {
    if let Ok(mut list) = PENDING_IMPACTS.lock() {
        if list.len() >= 64 {
            list.remove(0);
        }
        list.push(PendingBulletImpact {
            projectile_id,
            owner_id,
            target_id,
            eval,
            age_ticks: 0,
        });
    }
}

pub(crate) fn take_pending_impact(
    projectile_id: u32,
    owner_id: i32,
    target_id: i32,
) -> Option<BallisticEvaluation> {
    let mut list = PENDING_IMPACTS.lock().ok()?;
    let idx = list
        .iter()
        .rposition(|e| {
            projectile_id != 0 && e.projectile_id == projectile_id && e.target_id == target_id
        })
        .or_else(|| {
            list.iter()
                .rposition(|e| e.owner_id == owner_id && e.target_id == target_id)
        })?;
    Some(list.swap_remove(idx).eval)
}

/// Resolves a projectile's flight velocity, rejecting both `None` and Horizon's
/// `Some([0.0, 0.0, 0.0])` lifted-projectile sentinel during `Hooks::projectile_impact`.
pub(crate) fn non_zero_velocity(vel: Option<[f64; 3]>, fallback: [f64; 3]) -> [f64; 3] {
    if let Some(v) = vel {
        let sq = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
        if sq.is_finite() && sq > 1e-8 {
            return v;
        }
    }
    fallback
}

/// Smooth Hermite (`smoothstep`) distance damage factor:
/// - `0 ..= 40 m`: `1.00×` (`14.0` body / `21.0` headshot)
/// - `40 .. 110 m`: smooth roll-off from `1.00×` down to `0.72×`
///   (at `50 m`, headshot is still `20.7` HP — rewarding long-range ADS headshots!)
/// - `>= 110 m`: `0.72×` (`10.1` body / `15.1` headshot)
pub(crate) fn distance_damage_multiplier(distance_m: f64) -> f32 {
    if !distance_m.is_finite() || distance_m <= FALLOFF_START_METERS {
        return 1.0;
    }
    if distance_m >= FALLOFF_END_METERS {
        return FALLOFF_FLOOR_MULTIPLIER;
    }
    let t = ((distance_m - FALLOFF_START_METERS) / (FALLOFF_END_METERS - FALLOFF_START_METERS))
        .clamp(0.0, 1.0) as f32;
    let smooth = t * t * (3.0 - 2.0 * t);
    1.0 - smooth * (1.0 - FALLOFF_FLOOR_MULTIPLIER)
}

/// Evaluates combined distance falloff + `1.5×` headshot terminal multiplier.
pub(crate) fn evaluate_ballistics(distance_m: f64, is_headshot: bool) -> BallisticEvaluation {
    let distance_factor = distance_damage_multiplier(distance_m);
    let head_factor = if is_headshot {
        HEADSHOT_MULTIPLIER
    } else {
        1.0
    };
    BallisticEvaluation {
        is_headshot,
        total_multiplier: distance_factor * head_factor,
    }
}

/// 3D Kay-Kajiya slab ray-AABB entry point (`t >= 0` or origin inside box).
pub fn ray_aabb_entry_point(
    origin: [f64; 3],
    dir: [f64; 3],
    min: [f64; 3],
    max: [f64; 3],
) -> Option<[f64; 3]> {
    let mut t_min = 0.0_f64;
    let mut t_max = f64::INFINITY;

    for axis in 0..3 {
        let o = origin[axis];
        let d = dir[axis];
        let b_min = min[axis];
        let b_max = max[axis];
        if d.abs() < 1e-9 {
            if o < b_min || o > b_max {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (b_min - o) * inv;
            let mut t2 = (b_max - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            t_min = t_min.max(t1);
            t_max = t_max.min(t2);
            if t_min > t_max {
                return None;
            }
        }
    }

    Some([
        origin[0] + dir[0] * t_min,
        origin[1] + dir[1] * t_min,
        origin[2] + dir[2] * t_min,
    ])
}

/// Anatomical lower Y boundary of a living entity's cranial zone, or `None` for
/// tiny/flat critters (`height < 0.65`) that have no distinct upper head hitbox.
pub fn anatomical_head_floor_y(
    min_y: f64,
    max_y: f64,
    eye_height: Option<f64>,
) -> Option<f64> {
    let height = max_y - min_y;
    if !height.is_finite() || height < 0.65 {
        return None;
    }
    if height >= 1.35 {
        // Humanoid & tall mobs (Player 1.8, Zombie 1.95, Skeleton 1.99, Creeper 1.7,
        // Enderman 2.9): top ~28% skull box anchored seamlessly around eye_height.
        let top_band = max_y - (height * 0.28).clamp(0.38, 0.62);
        let floor = match eye_height {
            Some(eh) if eh.is_finite() && eh > height * 0.60 && eh < height => {
                let eye_floor = min_y + eh - (height * 0.13).clamp(0.16, 0.28);
                top_band.min(eye_floor)
            }
            _ => top_band,
        };
        Some(floor.clamp(min_y + height * 0.55, max_y - 0.15))
    } else {
        // Compact upright mobs (e.g. Baby Zombie 0.975, Spider 0.9): upper 30% head/eye band.
        Some(max_y - height * 0.30)
    }
}

/// Sub-tick 3D ray-AABB headshot test for fast `15.0 blocks/tick` (`300 m/s`) rounds.
/// Traces from `ray_origin` along `ray_dir` into `aabb` (with vanilla's `0.3`-block
/// projectile collision inflation fallback) and checks whether the entry point lands
/// inside the target's cranial band.
pub fn is_ray_headshot_on_box(
    ray_origin: [f64; 3],
    ray_dir: [f64; 3],
    fallback_hit_pos: [f64; 3],
    aabb: [[f64; 3]; 2],
    eye_height: Option<f64>,
) -> bool {
    let [min, max] = aabb;
    let Some(head_floor_y) = anatomical_head_floor_y(min[1], max[1], eye_height) else {
        return false;
    };

    let dir_len_sq =
        ray_dir[0] * ray_dir[0] + ray_dir[1] * ray_dir[1] + ray_dir[2] * ray_dir[2];

    let impact_y = if dir_len_sq > 1e-8 {
        if let Some(pt) = ray_aabb_entry_point(ray_origin, ray_dir, min, max) {
            pt[1]
        } else {
            // Vanilla ProjectileUtil::getEntityHitResult inflates entity AABBs by 0.3 blocks.
            let inflated_min = [min[0] - 0.32, min[1] - 0.18, min[2] - 0.32];
            let inflated_max = [max[0] + 0.32, max[1] + 0.18, max[2] + 0.32];
            if let Some(pt) =
                ray_aabb_entry_point(ray_origin, ray_dir, inflated_min, inflated_max)
            {
                pt[1].clamp(min[1], max[1])
            } else {
                fallback_hit_pos[1]
            }
        }
    } else {
        fallback_hit_pos[1]
    };

    impact_y >= head_floor_y && impact_y <= max[1] + 0.20
}

/// Heavy `.44-40` soft-lead durability wear applied when a raised shield stops a rifle shot:
/// scales with incoming damage (`70%`, rounded up) with a `6`-point floor (`10` wear at `< 40 m`).
pub(crate) fn compute_shield_rifle_wear(incoming_damage: f32) -> i32 {
    if !incoming_damage.is_finite() || incoming_damage <= 0.0 {
        return SHIELD_MIN_RIFLE_WEAR;
    }
    ((incoming_damage * 0.70).ceil() as i32).max(SHIELD_MIN_RIFLE_WEAR)
}

/// Horizontal momentum transfer (`Entity::push`) imparted to a defender whose raised shield stops
/// a `300 m/s` `.44-40` slug.
pub(crate) fn compute_shield_knockback_impulse(ray_dir: [f64; 3]) -> Option<[f64; 3]> {
    let horiz_sq = ray_dir[0] * ray_dir[0] + ray_dir[2] * ray_dir[2];
    if !horiz_sq.is_finite() || horiz_sq < 1e-8 {
        return None;
    }
    let inv = 1.0 / horiz_sq.sqrt();
    Some([
        ray_dir[0] * inv * SHIELD_RIFLE_KNOCKBACK,
        0.08,
        ray_dir[2] * inv * SHIELD_RIFLE_KNOCKBACK,
    ])
}

/// Computes the world-space exit point `2 mm` past the far face of voxel `block` when a bullet
/// enters at `entry_at` travelling along `dir`, enabling sub-block `#minecraft:leaves` perforation
/// without re-hitting `block` or skipping an adjacent solid/leaf face.
pub(crate) fn compute_voxel_ray_exit(
    block: [i32; 3],
    entry_at: [f64; 3],
    dir: [f64; 3],
) -> Option<[f64; 3]> {
    let len_sq = dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2];
    if !len_sq.is_finite() || len_sq < 1e-8 {
        return None;
    }
    let inv_len = 1.0 / len_sq.sqrt();
    let u = [dir[0] * inv_len, dir[1] * inv_len, dir[2] * inv_len];

    let mut p0 = [0.0_f64; 3];
    let mut t_exit = f64::INFINITY;
    for axis in 0..3 {
        let lo = f64::from(block[axis]);
        let hi = lo + 1.0;
        let nudged = entry_at[axis] + u[axis] * 1e-3;
        p0[axis] = nudged.clamp(lo + 1e-4, hi - 1e-4);
        if u[axis].abs() > 1e-6 {
            let bound = if u[axis] > 0.0 { hi } else { lo };
            let t_axis = (bound - p0[axis]) / u[axis];
            if t_axis >= 0.0 {
                t_exit = t_exit.min(t_axis);
            }
        }
    }
    if !t_exit.is_finite() {
        return None;
    }
    let step = t_exit.clamp(0.0, 1.80) + 0.002;
    Some([
        p0[0] + u[0] * step,
        p0[1] + u[1] * step,
        p0[2] + u[2] * step,
    ])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ButtonShotOutcome {
    None,
    /// Sideways graze (or hitting an already-depressed fragile button): tears the wooden/bamboo/fungus
    /// button off its mount immediately without emitting a new Redstone press.
    ShatterFragile,
    /// Inward impact (`dot >= 0.25`) on an unpowered wooden/bamboo/fungus button: slams the button
    /// inward (`powered=true`) for a brief `4`-tick Redstone pulse before splintering it apart.
    PressAndShatterFragile,
    /// Inward impact (`dot >= 0.25`) on an unpowered stone/polished-blackstone button: depresses
    /// cleanly (`20`-tick pulse) and survives intact.
    PressStone,
}

fn horizontal_facing_vec(facing: &str) -> [f64; 3] {
    match facing {
        "north" => [0.0, 0.0, -1.0],
        "south" => [0.0, 0.0, 1.0],
        "west" => [-1.0, 0.0, 0.0],
        "east" => [1.0, 0.0, 0.0],
        _ => [0.0, 0.0, 1.0],
    }
}

/// Returns the block offset (`[dx, dy, dz]`) of the supporting block to which a `face` / `facing`
/// `LeverBlock` or `ButtonBlock` is attached, matching Horizon `redstone.rs::attached_update_neighbours`.
pub(crate) fn attached_support_offset(face_prop: &str, facing_prop: &str) -> [i32; 3] {
    match face_prop {
        "floor" => [0, -1, 0],
        "ceiling" => [0, 1, 0],
        _ => match facing_prop {
            "north" => [0, 0, 1],
            "south" => [0, 0, -1],
            "west" => [1, 0, 0],
            "east" => [-1, 0, 0],
            _ => [0, -1, 0],
        },
    }
}

/// Distance (`0..1`) from the hit point `local_hit` inside `[0..1]^3` to the supporting block face
/// of a `face` / `facing` mounted switch (`<= 0.19` lies on the cobblestone/mounting base).
fn switch_distance_from_support(face_prop: &str, facing_prop: &str, local_hit: [f64; 3]) -> f64 {
    match face_prop {
        "floor" => local_hit[1],
        "ceiling" => 1.0 - local_hit[1],
        _ => match facing_prop {
            "north" => 1.0 - local_hit[2],
            "south" => local_hit[2],
            "west" => 1.0 - local_hit[0],
            "east" => local_hit[0],
            _ => local_hit[1],
        },
    }
}

/// Synthesizes sub-voxel `[min_x, min_y, min_z, max_x, max_y, max_z]` hit boxes for a `LeverBlock`
/// or `ButtonBlock`:
/// 1. Uses `engine_boxes` when non-empty, or falls back to exact vanilla `ButtonBlock`/`LeverBlock`
///    AABBs when `state_outline` is unavailable.
/// 2. For `minecraft:lever`, appends the protruding 45°-angled wooden handle/knob envelope
///    (`9.5/16` depth, `2.5/16 .. 13.5/16` tilt span) so shots aimed directly at the wooden lever
///    knob hit the handle cleanly even outside Mojang's `6/16` base bracket outline.
pub(crate) fn switch_hit_boxes(
    is_lever: bool,
    is_button: bool,
    face_prop: &str,
    facing_prop: &str,
    powered: bool,
    engine_boxes: Option<&[[f64; 6]]>,
) -> Vec<[f64; 6]> {
    let mut out = Vec::with_capacity(2);
    if let Some(existing) = engine_boxes.filter(|b| !b.is_empty()) {
        out.extend_from_slice(existing);
    } else if is_button {
        let d = if powered { 1.0 / 16.0 } else { 2.0 / 16.0 };
        let b = match face_prop {
            "floor" => match facing_prop {
                "east" | "west" => [6.0 / 16.0, 0.0, 5.0 / 16.0, 10.0 / 16.0, d, 11.0 / 16.0],
                _ => [5.0 / 16.0, 0.0, 6.0 / 16.0, 11.0 / 16.0, d, 10.0 / 16.0],
            },
            "ceiling" => match facing_prop {
                "east" | "west" => {
                    [6.0 / 16.0, 1.0 - d, 5.0 / 16.0, 10.0 / 16.0, 1.0, 11.0 / 16.0]
                }
                _ => [5.0 / 16.0, 1.0 - d, 6.0 / 16.0, 11.0 / 16.0, 1.0, 10.0 / 16.0],
            },
            _ => match facing_prop {
                "east" => [0.0, 6.0 / 16.0, 5.0 / 16.0, d, 10.0 / 16.0, 11.0 / 16.0],
                "west" => [1.0 - d, 6.0 / 16.0, 5.0 / 16.0, 1.0, 10.0 / 16.0, 11.0 / 16.0],
                "south" => [5.0 / 16.0, 6.0 / 16.0, 0.0, 11.0 / 16.0, 10.0 / 16.0, d],
                _ => [5.0 / 16.0, 6.0 / 16.0, 1.0 - d, 11.0 / 16.0, 10.0 / 16.0, 1.0],
            },
        };
        out.push(b);
    } else if is_lever {
        let d = 6.0 / 16.0;
        let b = match face_prop {
            "floor" => match facing_prop {
                "east" | "west" => [4.0 / 16.0, 0.0, 5.0 / 16.0, 12.0 / 16.0, d, 11.0 / 16.0],
                _ => [5.0 / 16.0, 0.0, 4.0 / 16.0, 11.0 / 16.0, d, 12.0 / 16.0],
            },
            "ceiling" => match facing_prop {
                "east" | "west" => {
                    [4.0 / 16.0, 1.0 - d, 5.0 / 16.0, 12.0 / 16.0, 1.0, 11.0 / 16.0]
                }
                _ => [5.0 / 16.0, 1.0 - d, 4.0 / 16.0, 11.0 / 16.0, 1.0, 12.0 / 16.0],
            },
            _ => match facing_prop {
                "east" => [0.0, 4.0 / 16.0, 5.0 / 16.0, d, 12.0 / 16.0, 11.0 / 16.0],
                "west" => [1.0 - d, 4.0 / 16.0, 5.0 / 16.0, 1.0, 12.0 / 16.0, 11.0 / 16.0],
                "south" => [5.0 / 16.0, 4.0 / 16.0, 0.0, 11.0 / 16.0, 12.0 / 16.0, d],
                _ => [5.0 / 16.0, 4.0 / 16.0, 1.0 - d, 11.0 / 16.0, 12.0 / 16.0, 1.0],
            },
        };
        out.push(b);
    }

    if is_lever {
        let hd = 9.5 / 16.0;
        let handle = match face_prop {
            "floor" => match facing_prop {
                "east" | "west" => {
                    [2.5 / 16.0, 0.0, 5.5 / 16.0, 13.5 / 16.0, hd, 10.5 / 16.0]
                }
                _ => [5.5 / 16.0, 0.0, 2.5 / 16.0, 10.5 / 16.0, hd, 13.5 / 16.0],
            },
            "ceiling" => match facing_prop {
                "east" | "west" => {
                    [2.5 / 16.0, 1.0 - hd, 5.5 / 16.0, 13.5 / 16.0, 1.0, 10.5 / 16.0]
                }
                _ => [5.5 / 16.0, 1.0 - hd, 2.5 / 16.0, 10.5 / 16.0, 1.0, 13.5 / 16.0],
            },
            _ => match facing_prop {
                "east" => [0.0, 2.5 / 16.0, 5.5 / 16.0, hd, 13.5 / 16.0, 10.5 / 16.0],
                "west" => [1.0 - hd, 2.5 / 16.0, 5.5 / 16.0, 1.0, 13.5 / 16.0, 10.5 / 16.0],
                "south" => [5.5 / 16.0, 2.5 / 16.0, 0.0, 10.5 / 16.0, 13.5 / 16.0, hd],
                _ => [5.5 / 16.0, 2.5 / 16.0, 1.0 - hd, 10.5 / 16.0, 13.5 / 16.0, 1.0],
            },
        };
        out.push(handle);
    }

    out
}

/// Evaluates whether a `.44-40` bullet toggles a `minecraft:lever` based on **both** where the
/// bullet strikes (`local_hit` must hit the protruding lever handle rather than the cobblestone
/// base) and the 3D direction of the shot (`ray_dir` must push the handle toward its opposite
/// position rather than into its mechanical stop or sideways into the hinge pin).
pub(crate) fn evaluate_lever_shot(
    face_prop: &str,
    facing_prop: &str,
    powered: bool,
    local_hit: [f64; 3],
    ray_dir: [f64; 3],
) -> bool {
    let len_sq = ray_dir[0] * ray_dir[0] + ray_dir[1] * ray_dir[1] + ray_dir[2] * ray_dir[2];
    if !len_sq.is_finite() || len_sq < 1e-8 {
        return false;
    }
    let inv = 1.0 / len_sq.sqrt();
    let d = [ray_dir[0] * inv, ray_dir[1] * inv, ray_dir[2] * inv];

    // 1. Hit-point check: hitting the 3-texel (`0.1875`) cobblestone base bracket never flips the handle.
    if switch_distance_from_support(face_prop, facing_prop, local_hit) <= 0.19 {
        return false;
    }

    match face_prop {
        "wall" => {
            // Wall levers point UP (+Y) when `powered=false` and DOWN (-Y) when `powered=true`.
            // Mechanical grazing shots push vertically (`d[1] <= -0.05` or `>= 0.05`), while direct
            // frontal rifle impacts (`push_into_support >= 0.35`) on the active handle half also
            // snap the angled lever across natural standing/eye-level aim (`|d[1]| <= 0.14`), still
            // rejecting steep shots into the mechanical stop.
            let sup = attached_support_offset(face_prop, facing_prop);
            let push_into_support =
                d[0] * f64::from(sup[0]) + d[1] * f64::from(sup[1]) + d[2] * f64::from(sup[2]);
            if !powered {
                local_hit[1] >= 0.36
                    && (d[1] <= -0.05 || (push_into_support >= 0.35 && d[1] <= 0.14))
            } else {
                local_hit[1] <= 0.64
                    && (d[1] >= 0.05 || (push_into_support >= 0.35 && d[1] >= -0.14))
            }
        }
        "floor" | "ceiling" => {
            // Floor & ceiling levers tilt toward `+facing` when `powered=false` and `-facing` when `powered=true`.
            let f = horizontal_facing_vec(facing_prop);
            let rel = [local_hit[0] - 0.5, 0.0, local_hit[2] - 0.5];
            let hit_along_facing = rel[0] * f[0] + rel[2] * f[2];
            let dir_along_facing = d[0] * f[0] + d[2] * f[2];
            if !powered {
                hit_along_facing >= -0.10 && -dir_along_facing >= 0.18
            } else {
                -hit_along_facing >= -0.10 && dir_along_facing >= 0.18
            }
        }
        _ => false,
    }
}

/// Classifies a `.44-40` impact on any `*_button`:
/// - Fragile wooden / bamboo / fungus buttons act as single-use triggers when unpowered and struck
///   inward (`dot >= 0.25` -> `PressAndShatterFragile`: depresses & powers Redstone for `4` ticks
///   before splintering), while sideways grazes or already-powered hits splinter immediately
///   (`ShatterFragile`).
/// - Sturdy stone / polished-blackstone buttons depress (`PressStone`) only when unpowered and
///   struck along their inward pressing axis toward the supporting block (`dot >= 0.25`).
pub(crate) fn classify_button_shot(
    block_id: &str,
    in_wooden_buttons_tag: bool,
    face_prop: &str,
    facing_prop: &str,
    powered: bool,
    ray_dir: [f64; 3],
) -> ButtonShotOutcome {
    let id = block_id.strip_prefix("minecraft:").unwrap_or(block_id);
    if !id.ends_with("_button") && !in_wooden_buttons_tag {
        return ButtonShotOutcome::None;
    }

    let is_sturdy_stone = id == "stone_button" || id == "polished_blackstone_button";
    let is_fragile = !is_sturdy_stone || in_wooden_buttons_tag;

    let inward_press = !powered && {
        let len_sq = ray_dir[0] * ray_dir[0] + ray_dir[1] * ray_dir[1] + ray_dir[2] * ray_dir[2];
        if len_sq.is_finite() && len_sq >= 1e-8 {
            let inv = 1.0 / len_sq.sqrt();
            let d = [ray_dir[0] * inv, ray_dir[1] * inv, ray_dir[2] * inv];
            let sup = attached_support_offset(face_prop, facing_prop);
            let push_into_support =
                d[0] * f64::from(sup[0]) + d[1] * f64::from(sup[1]) + d[2] * f64::from(sup[2]);
            push_into_support >= 0.25
        } else {
            false
        }
    };

    if is_fragile {
        if inward_press {
            ButtonShotOutcome::PressAndShatterFragile
        } else {
            ButtonShotOutcome::ShatterFragile
        }
    } else if inward_press {
        ButtonShotOutcome::PressStone
    } else {
        ButtonShotOutcome::None
    }
}

/// Squared Euclidean distance from point `p` to the finite 3D segment `a -> b`.
pub(crate) fn point_to_segment_dist_sq(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
    let len_sq = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
    let t = if len_sq > 1e-12 {
        ((ap[0] * ab[0] + ap[1] * ab[1] + ap[2] * ab[2]) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = p[0] - (a[0] + ab[0] * t);
    let dy = p[1] - (a[1] + ab[1] * t);
    let dz = p[2] - (a[2] + ab[2] * t);
    dx * dx + dy * dy + dz * dz
}

/// Exact sub-tick ray intersection against a `noCollision` block's `OutlineShape` (`[0..1]^3` boxes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RayOutlineHit {
    pub(crate) t: f64,
    pub(crate) at: [f64; 3],
    pub(crate) local_hit: [f64; 3],
    pub(crate) face: [i32; 3],
}

fn fallback_opposing_cardinal_face(delta: [f64; 3]) -> [i32; 3] {
    let ax = delta[0].abs();
    let ay = delta[1].abs();
    let az = delta[2].abs();
    if ax >= ay && ax >= az {
        [if delta[0] >= 0.0 { -1 } else { 1 }, 0, 0]
    } else if ay >= az {
        [0, if delta[1] >= 0.0 { -1 } else { 1 }, 0]
    } else {
        [0, 0, if delta[2] >= 0.0 { -1 } else { 1 }]
    }
}

/// Tests finite 3D segment `seg_a -> seg_b` (`t in [0.0, 1.0]`) against a block's `[0..1]^3`
/// outline boxes, inflating each box inside `[0..1]^3` by `radius` (the `.44` slug radius) while
/// clamping `local_hit` back to the true box bounds for switch-pivot geometry.
pub(crate) fn intersect_segment_with_outline_boxes(
    block: [i32; 3],
    boxes: &[[f64; 6]],
    seg_a: [f64; 3],
    seg_b: [f64; 3],
    radius: f64,
) -> Option<RayOutlineHit> {
    let delta = [
        seg_b[0] - seg_a[0],
        seg_b[1] - seg_a[1],
        seg_b[2] - seg_a[2],
    ];
    let len_sq = delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2];
    if !len_sq.is_finite() || len_sq < 1e-12 {
        return None;
    }
    let orig = [
        seg_a[0] - f64::from(block[0]),
        seg_a[1] - f64::from(block[1]),
        seg_a[2] - f64::from(block[2]),
    ];
    let pad = if radius.is_finite() {
        radius.max(0.0)
    } else {
        0.0
    };

    let mut best: Option<RayOutlineHit> = None;
    'boxes: for b in boxes {
        if b[3] <= b[0] || b[4] <= b[1] || b[5] <= b[2] {
            continue;
        }
        let lo = [
            (b[0] - pad).max(0.0),
            (b[1] - pad).max(0.0),
            (b[2] - pad).max(0.0),
        ];
        let hi = [
            (b[3] + pad).min(1.0),
            (b[4] + pad).min(1.0),
            (b[5] + pad).min(1.0),
        ];

        let mut t_min = 0.0_f64;
        let mut t_max = 1.0_f64;
        let mut enter_face: Option<[i32; 3]> = None;

        for axis in 0..3 {
            if delta[axis].abs() < 1e-12 {
                if orig[axis] < lo[axis] || orig[axis] > hi[axis] {
                    continue 'boxes;
                }
            } else {
                let inv_d = 1.0 / delta[axis];
                let (t1, t2, n_enter) = if delta[axis] > 0.0 {
                    (
                        (lo[axis] - orig[axis]) * inv_d,
                        (hi[axis] - orig[axis]) * inv_d,
                        -1,
                    )
                } else {
                    (
                        (hi[axis] - orig[axis]) * inv_d,
                        (lo[axis] - orig[axis]) * inv_d,
                        1,
                    )
                };
                if t1 > t_min {
                    t_min = t1;
                    let mut f = [0; 3];
                    f[axis] = n_enter;
                    enter_face = Some(f);
                }
                if t2 < t_max {
                    t_max = t2;
                }
                if t_min > t_max + 1e-9 {
                    continue 'boxes;
                }
            }
        }

        let t_hit = t_min.clamp(0.0, 1.0);
        if best.is_some_and(|prev| t_hit >= prev.t) {
            continue;
        }
        let raw_local = [
            orig[0] + delta[0] * t_hit,
            orig[1] + delta[1] * t_hit,
            orig[2] + delta[2] * t_hit,
        ];
        let local_hit = [
            raw_local[0].clamp(b[0], b[3]).clamp(0.0, 1.0),
            raw_local[1].clamp(b[1], b[4]).clamp(0.0, 1.0),
            raw_local[2].clamp(b[2], b[5]).clamp(0.0, 1.0),
        ];
        let at = [
            f64::from(block[0]) + local_hit[0],
            f64::from(block[1]) + local_hit[1],
            f64::from(block[2]) + local_hit[2],
        ];
        let face = enter_face.unwrap_or_else(|| fallback_opposing_cardinal_face(delta));
        best = Some(RayOutlineHit {
            t: t_hit,
            at,
            local_hit,
            face,
        });
    }
    best
}

/// Returns all integer block cells pierced by the 3D segment `seg_a -> seg_b` in front-to-back
/// Amanatides & Woo order (up to `max_voxels`), so `noCollision` switches (`lever`, `*_button`,
/// `cobweb`) are evaluated strictly before any solid block behind them.
pub(crate) fn collect_segment_voxels(
    seg_a: [f64; 3],
    seg_b: [f64; 3],
    max_voxels: usize,
) -> Vec<[i32; 3]> {
    if max_voxels == 0
        || !seg_a.iter().all(|v| v.is_finite())
        || !seg_b.iter().all(|v| v.is_finite())
    {
        return Vec::new();
    }
    let delta = [
        seg_b[0] - seg_a[0],
        seg_b[1] - seg_a[1],
        seg_b[2] - seg_a[2],
    ];
    let mut voxel = [
        seg_a[0].floor() as i32,
        seg_a[1].floor() as i32,
        seg_a[2].floor() as i32,
    ];
    let mut step = [0_i32; 3];
    let mut t_max = [f64::INFINITY; 3];
    let mut t_delta = [f64::INFINITY; 3];

    for axis in 0..3 {
        let d = delta[axis];
        if d > 1e-12 {
            step[axis] = 1;
            let next_bound = f64::from(voxel[axis] + 1);
            t_max[axis] = (next_bound - seg_a[axis]) / d;
            t_delta[axis] = 1.0 / d;
        } else if d < -1e-12 {
            step[axis] = -1;
            let next_bound = f64::from(voxel[axis]);
            t_max[axis] = (next_bound - seg_a[axis]) / d;
            t_delta[axis] = -1.0 / d;
        }
    }

    let mut out = Vec::with_capacity(max_voxels.min(16));
    while out.len() < max_voxels {
        out.push(voxel);
        let (next_axis, next_t) = if t_max[0] <= t_max[1] && t_max[0] <= t_max[2] {
            (0, t_max[0])
        } else if t_max[1] <= t_max[2] {
            (1, t_max[1])
        } else {
            (2, t_max[2])
        };
        if next_t > 1.0 - 1e-9 {
            break;
        }
        voxel[next_axis] += step[next_axis];
        t_max[next_axis] += t_delta[next_axis];
    }
    out
}

/// Computes a single specular grazing ricochet velocity (`<= ~25°` incidence against a hard
/// `Metal` or `Stone` surface), returning `None` on steep impacts (`cos_in > RICOCHET_MAX_COS_NORMAL`)
/// or low-energy rounds (`speed < RICOCHET_MIN_SPEED_BPT`).
pub(crate) fn compute_grazing_ricochet(
    ray_dir: [f64; 3],
    face_normal: [i32; 3],
    jitter: f32,
) -> Option<[f64; 3]> {
    let speed_sq = ray_dir[0] * ray_dir[0] + ray_dir[1] * ray_dir[1] + ray_dir[2] * ray_dir[2];
    if !speed_sq.is_finite() {
        return None;
    }
    let speed = speed_sq.sqrt();
    if speed < RICOCHET_MIN_SPEED_BPT {
        return None;
    }
    let n_len_sq =
        f64::from(face_normal[0] * face_normal[0] + face_normal[1] * face_normal[1] + face_normal[2] * face_normal[2]);
    if n_len_sq < 0.5 {
        return None;
    }
    let inv_n = 1.0 / n_len_sq.sqrt();
    let n = [
        f64::from(face_normal[0]) * inv_n,
        f64::from(face_normal[1]) * inv_n,
        f64::from(face_normal[2]) * inv_n,
    ];
    let d = [ray_dir[0] / speed, ray_dir[1] / speed, ray_dir[2] / speed];
    let d_dot_n = d[0] * n[0] + d[1] * n[1] + d[2] * n[2];
    let cos_incidence = -d_dot_n;
    if cos_incidence <= 0.01 || cos_incidence > RICOCHET_MAX_COS_NORMAL {
        return None;
    }

    // Specular reflection R = D - 2(D·N)N plus subtle roughness scatter & guaranteed surface clearance.
    let mut rx = d[0] - 2.0 * d_dot_n * n[0];
    let mut ry = d[1] - 2.0 * d_dot_n * n[1];
    let mut rz = d[2] - 2.0 * d_dot_n * n[2];

    let j = f64::from(jitter.clamp(-1.0, 1.0)) * 0.035;
    let tang = [
        d[1] * n[2] - d[2] * n[1],
        d[2] * n[0] - d[0] * n[2],
        d[0] * n[1] - d[1] * n[0],
    ];
    rx += tang[0] * j + n[0] * 0.05;
    ry += tang[1] * j + n[1] * 0.05;
    rz += tang[2] * j + n[2] * 0.05;

    let r_len = (rx * rx + ry * ry + rz * rz).sqrt();
    if r_len < 1e-6 {
        return None;
    }
    let out_speed = speed * RICOCHET_SPEED_RETENTION;
    Some([
        rx / r_len * out_speed,
        ry / r_len * out_speed,
        rz / r_len * out_speed,
    ])
}

pub(crate) fn is_non_tnt_minecart(entity_kind: &str) -> bool {
    let id = entity_kind.strip_prefix("minecraft:").unwrap_or(entity_kind);
    id != "tnt_minecart" && (id == "minecart" || id.ends_with("_minecart"))
}

pub(crate) fn compute_cart_push_impulse(ray_dir: [f64; 3]) -> Option<[f64; 3]> {
    let horiz_sq = ray_dir[0] * ray_dir[0] + ray_dir[2] * ray_dir[2];
    if !horiz_sq.is_finite() || horiz_sq < 1e-8 {
        return None;
    }
    let inv = 1.0 / horiz_sq.sqrt();
    Some([
        ray_dir[0] * inv * MINECART_SHOT_PUSH,
        0.04,
        ray_dir[2] * inv * MINECART_SHOT_PUSH,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::{BULLET_SWITCH_OUTLINE_RADIUS, MAX_BULLET_RAY_VOXELS};

    const BASE_BULLET_DAMAGE: f32 = 14.0;

    #[test]
    fn flat_damage_plateau_within_forty_meters() {
        assert!((distance_damage_multiplier(0.0) - 1.0).abs() < 1e-6);
        assert!((distance_damage_multiplier(25.0) - 1.0).abs() < 1e-6);
        assert!((distance_damage_multiplier(40.0) - 1.0).abs() < 1e-6);

        let body_close = BASE_BULLET_DAMAGE * evaluate_ballistics(20.0, false).total_multiplier;
        let head_close = BASE_BULLET_DAMAGE * evaluate_ballistics(20.0, true).total_multiplier;
        assert!((body_close - 14.0).abs() < 1e-4);
        assert!((head_close - 21.0).abs() < 1e-4);
    }

    #[test]
    fn smooth_long_range_falloff_rewards_precision_headshots() {
        let m50 = evaluate_ballistics(50.0, true);
        let d50 = distance_damage_multiplier(50.0);
        let d75 = distance_damage_multiplier(75.0);
        let d110 = distance_damage_multiplier(110.0);
        let d200 = distance_damage_multiplier(200.0);

        // At 50m ("Long Shot" advancement threshold), a headshot still deals >20 HP (1-shot Skeleton!).
        assert!(BASE_BULLET_DAMAGE * m50.total_multiplier > 20.0);
        // Monotonically decreasing between 40m and 110m, then clamped cleanly at 0.72x.
        assert!(d50 > d75);
        assert!(d75 > d110);
        assert!((d110 - FALLOFF_FLOOR_MULTIPLIER).abs() < 1e-6);
        assert!((d200 - FALLOFF_FLOOR_MULTIPLIER).abs() < 1e-6);
    }

    #[test]
    fn sub_tick_fast_bullet_distinguishes_skull_from_torso_on_skeleton() {
        // Skeleton standing at Z = 20.0, feet at Y = 64.0, height = 1.99, eye_height = 1.74.
        let skeleton_aabb = [[-0.3, 64.0, 19.7], [0.3, 65.99, 20.3]];
        let eye_h = Some(1.74);

        // 15 blocks/tick round starting 11 blocks upstream aimed at eye level (Y = 65.72): HEADSHOT!
        assert!(is_ray_headshot_on_box(
            [0.0, 65.72, 9.0],
            [0.0, 0.0, 15.0],
            [0.0, 65.0, 19.7],
            skeleton_aabb,
            eye_h,
        ));

        // Same 15 blocks/tick round aimed center-mass at chest (Y = 65.05): BODY SHOT!
        assert!(!is_ray_headshot_on_box(
            [0.0, 65.05, 9.0],
            [0.0, 0.0, 15.0],
            [0.0, 65.05, 19.7],
            skeleton_aabb,
            eye_h,
        ));
    }

    #[test]
    fn enderman_tall_hitbox_and_tiny_silverfish_exclusion() {
        let enderman_aabb = [[-0.3, 70.0, 10.0], [0.3, 72.9, 10.6]];
        // Aiming at Enderman's chest (Y = 71.7, 1.7m above feet) is NOT a headshot:
        assert!(!is_ray_headshot_on_box(
            [0.0, 71.7, 0.0],
            [0.0, 0.0, 15.0],
            [0.0, 71.7, 10.0],
            enderman_aabb,
            Some(2.55),
        ));
        // Aiming at Enderman's eyes (Y = 72.55) IS a headshot:
        assert!(is_ray_headshot_on_box(
            [0.0, 72.55, 0.0],
            [0.0, 0.0, 15.0],
            [0.0, 72.55, 10.0],
            enderman_aabb,
            Some(2.55),
        ));

        // Silverfish (height = 0.3) never triggers cranial headshots:
        let silverfish_aabb = [[-0.2, 64.0, 5.0], [0.2, 64.3, 5.4]];
        assert!(!is_ray_headshot_on_box(
            [0.0, 64.28, 0.0],
            [0.0, 0.0, 15.0],
            [0.0, 64.28, 5.0],
            silverfish_aabb,
            Some(0.13),
        ));
    }

    #[test]
    fn shield_ballistics_and_leaf_voxel_exit_geometry() {
        assert_eq!(compute_shield_rifle_wear(14.0), 10);
        assert_eq!(compute_shield_rifle_wear(10.1), 8);
        assert_eq!(compute_shield_rifle_wear(3.0), SHIELD_MIN_RIFLE_WEAR);

        let kb = compute_shield_knockback_impulse([0.0, -1.5, 15.0]).unwrap();
        assert!(kb[0].abs() < 1e-9);
        assert!((kb[1] - 0.08).abs() < 1e-9);
        assert!((kb[2] - SHIELD_RIFLE_KNOCKBACK).abs() < 1e-9);
        assert_eq!(compute_shield_knockback_impulse([0.0, -15.0, 0.0]), None);

        // Straight +Z shot through leaf voxel `[5, 70, 10]` entering at `[5.5, 70.5, 10.0]`:
        // exits cleanly `2 mm` past `z = 11.0` (`~11.002`).
        let exit = compute_voxel_ray_exit([5, 70, 10], [5.5, 70.5, 10.0], [0.0, 0.0, 15.0])
            .expect("expected leaf exit");
        assert_eq!(exit[0].floor() as i32, 5);
        assert_eq!(exit[1].floor() as i32, 70);
        assert_eq!(exit[2].floor() as i32, 11);
        assert!((exit[2] - 11.002).abs() < 0.005, "exit={exit:?}");

        // Diagonal corner graze exits into the adjacent cell without getting stuck in `[5, 70, 10]`.
        let diag = compute_voxel_ray_exit([5, 70, 10], [5.85, 70.5, 10.0], [10.0, 0.0, 10.0])
            .expect("expected diagonal leaf exit");
        assert!(diag[0] > 6.0 && diag[2] > 10.15, "diag={diag:?}");
    }

    #[test]
    fn lever_shot_respects_both_hit_point_and_shot_direction() {
        // Wall lever facing South (`+Z`), attached to North wall (`z = 0..0.1875`), currently OFF (handle UP):
        // 1. Downward shot hitting the raised handle (`z = 0.35, y = 0.68`) flips it ON!
        assert!(evaluate_lever_shot(
            "wall",
            "south",
            false,
            [0.5, 0.68, 0.35],
            [0.0, -3.0, -14.0],
        ));
        // 2. Upward shot on an already-UP (`powered=false`) wall lever pushes into the stop -> NO flip!
        assert!(!evaluate_lever_shot(
            "wall",
            "south",
            false,
            [0.5, 0.68, 0.35],
            [0.0, 3.0, -14.0],
        ));
        // 3. Hitting the cobblestone mounting bracket (`z = 0.12 <= 0.19`) -> NO flip!
        assert!(!evaluate_lever_shot(
            "wall",
            "south",
            false,
            [0.5, 0.68, 0.12],
            [0.0, -4.0, -14.0],
        ));
        // 4. Once ON (`powered=true`, handle DOWN), only an UPWARD shot on the lower handle kicks it OFF!
        assert!(evaluate_lever_shot(
            "wall",
            "south",
            true,
            [0.5, 0.34, 0.35],
            [0.0, 3.5, -14.0],
        ));
        assert!(!evaluate_lever_shot(
            "wall",
            "south",
            true,
            [0.5, 0.34, 0.35],
            [0.0, -3.5, -14.0],
        ));

        // Floor lever facing North (`-Z`), OFF (leaning North):
        // Shot from North toward South (`+Z`) hitting shaft (`y = 0.42`) flips ON;
        // shot from South (`-Z`) or sideways (`+X`) or on cobblestone base (`y = 0.10`) does NOT!
        assert!(evaluate_lever_shot(
            "floor",
            "north",
            false,
            [0.5, 0.42, 0.38],
            [0.0, -1.0, 14.0],
        ));
        assert!(!evaluate_lever_shot(
            "floor",
            "north",
            false,
            [0.5, 0.42, 0.38],
            [0.0, -1.0, -14.0],
        ));
        assert!(!evaluate_lever_shot(
            "floor",
            "north",
            false,
            [0.5, 0.42, 0.38],
            [14.0, 0.0, 0.0],
        ));
        assert!(!evaluate_lever_shot(
            "floor",
            "north",
            false,
            [0.5, 0.10, 0.38],
            [0.0, -1.0, 14.0],
        ));
    }

    #[test]
    fn fragile_buttons_shatter_while_stone_buttons_press_only_on_inward_push() {
        // Frontal `-Z` shot on unpowered wooden wall button (`facing=south`, attached at `[0, 0, -1]`):
        // depresses inward for a single-use Redstone pulse before splintering!
        assert_eq!(
            classify_button_shot(
                "minecraft:oak_button",
                true,
                "wall",
                "south",
                false,
                [0.0, 0.0, -15.0]
            ),
            ButtonShotOutcome::PressAndShatterFragile
        );
        // Downward `-Y` shot onto unpowered floor bamboo button -> presses then splinters!
        assert_eq!(
            classify_button_shot(
                "minecraft:bamboo_button",
                false,
                "floor",
                "north",
                false,
                [0.0, -8.0, -12.0]
            ),
            ButtonShotOutcome::PressAndShatterFragile
        );
        // Pure sideways `+X` graze on floor bamboo button -> shears off WITHOUT pressing!
        assert_eq!(
            classify_button_shot(
                "minecraft:bamboo_button",
                false,
                "floor",
                "north",
                false,
                [15.0, 0.0, 0.0]
            ),
            ButtonShotOutcome::ShatterFragile
        );
        // Already-powered wooden button shot mid-press -> splinters immediately!
        assert_eq!(
            classify_button_shot(
                "minecraft:cherry_button",
                true,
                "wall",
                "south",
                true,
                [0.0, 0.0, -15.0]
            ),
            ButtonShotOutcome::ShatterFragile
        );

        // Stone button on North wall (`facing=south`, attached at `[0, 0, -1]`):
        // Frontal `-Z` shot presses it; pure sideways `+X` graze or already-powered ignores!
        assert_eq!(
            classify_button_shot(
                "minecraft:stone_button",
                false,
                "wall",
                "south",
                false,
                [0.0, 0.0, -15.0]
            ),
            ButtonShotOutcome::PressStone
        );
        assert_eq!(
            classify_button_shot(
                "minecraft:stone_button",
                false,
                "wall",
                "south",
                false,
                [15.0, 0.0, -1.0]
            ),
            ButtonShotOutcome::None
        );
        assert_eq!(
            classify_button_shot(
                "minecraft:polished_blackstone_button",
                false,
                "wall",
                "south",
                true,
                [0.0, 0.0, -15.0]
            ),
            ButtonShotOutcome::None
        );
    }

    #[test]
    fn grazing_ricochet_reflects_shallow_shots_and_rejects_head_on_impacts() {
        // Shallow ~12° floor graze (`[0, -3.1, 14.7]` hitting `+Y` top face `[0, 1, 0]`): bounces UP (`vy > 0`)!
        let ric = compute_grazing_ricochet([0.0, -3.1, 14.7], [0, 1, 0], 0.0)
            .expect("expected grazing ricochet");
        assert!(ric[1] > 0.8 && ric[2] > 5.0, "ric={ric:?}");

        // Direct head-on wall impact (`[0, 0, -15]` hitting `+Z` normal `[0, 0, 1]`): NO ricochet!
        assert_eq!(
            compute_grazing_ricochet([0.0, 0.0, -15.0], [0, 0, 1], 0.0),
            None
        );

        assert!(is_non_tnt_minecart("minecraft:minecart"));
        assert!(is_non_tnt_minecart("minecraft:chest_minecart"));
        assert!(!is_non_tnt_minecart("minecraft:tnt_minecart"));
        let push = compute_cart_push_impulse([15.0, -2.0, 0.0]).unwrap();
        assert!((push[0] - MINECART_SHOT_PUSH).abs() < 1e-9);
    }

    #[test]
    fn wall_lever_allows_natural_eye_level_frontal_shots_both_ways() {
        // Horizontal ADS shot (`d[1] = 0.0`) on dead-center `[0.5, 0.50, 0.375]` toggles both OFF->ON and ON->OFF!
        assert!(evaluate_lever_shot(
            "wall",
            "south",
            false,
            [0.5, 0.50, 0.375],
            [0.0, 0.0, -15.0],
        ));
        assert!(evaluate_lever_shot(
            "wall",
            "south",
            true,
            [0.5, 0.50, 0.375],
            [0.0, 0.0, -15.0],
        ));

        // Standing player (`eye = 65.62`) shooting slightly downward (`dy = -1.2 / 15`) at a chest-level
        // powered wall lever (`y_local = 0.36`) flips it OFF; slight upward shot (`dy = +1.5 / 15`) at an
        // above-door unpowered lever (`y_local = 0.55`) flips it ON!
        assert!(evaluate_lever_shot(
            "wall",
            "south",
            true,
            [0.5, 0.36, 0.375],
            [0.0, -1.2, -15.0],
        ));
        assert!(evaluate_lever_shot(
            "wall",
            "south",
            false,
            [0.5, 0.55, 0.375],
            [0.0, 1.5, -15.0],
        ));
    }

    #[test]
    fn outline_raycast_catches_no_collision_buttons_and_levers_before_wall() {
        // South-facing unpowered button in `[10, 64, 6]` mounted on wall `[10, 64, 5]`:
        let button_boxes = [[5.0 / 16.0, 6.0 / 16.0, 0.0, 11.0 / 16.0, 10.0 / 16.0, 2.0 / 16.0]];
        let seg_a = [10.50, 64.50, 12.0];
        let seg_b = [10.50, 64.50, 6.0]; // Engine `ProjWorld::clip` impact on wall behind button

        let voxels = collect_segment_voxels(seg_a, seg_b, MAX_BULLET_RAY_VOXELS);
        assert_eq!(voxels.first().copied(), Some([10, 64, 12]));
        assert_eq!(voxels.last().copied(), Some([10, 64, 6]));
        assert!(!voxels.contains(&[10, 64, 5]));

        let hit = intersect_segment_with_outline_boxes(
            [10, 64, 6],
            &button_boxes,
            seg_a,
            seg_b,
            BULLET_SWITCH_OUTLINE_RADIUS,
        )
        .expect("bullet must hit button outline before wall");
        assert!(hit.t < 1.0, "hit.t={}", hit.t);
        assert_eq!(hit.face, [0, 0, 1]);
        assert!((hit.local_hit[2] - 0.125).abs() < 1e-6);

        // Missing 3 pixels to the left of the button (`x = 10.15`) must NOT trigger the button!
        let miss = intersect_segment_with_outline_boxes(
            [10, 64, 6],
            &button_boxes,
            [10.15, 64.50, 12.0],
            [10.15, 64.50, 6.0],
            BULLET_SWITCH_OUTLINE_RADIUS,
        );
        assert_eq!(miss, None);

        // South-facing wall lever `[5/16, 4/16, 0.0, 11/16, 12/16, 6/16]`:
        let lever_boxes = [[5.0 / 16.0, 4.0 / 16.0, 0.0, 11.0 / 16.0, 12.0 / 16.0, 6.0 / 16.0]];
        let lhit = intersect_segment_with_outline_boxes(
            [10, 64, 6],
            &lever_boxes,
            [10.50, 64.60, 14.0],
            [10.50, 64.60, 6.0],
            BULLET_SWITCH_OUTLINE_RADIUS,
        )
        .expect("bullet must hit lever outline");
        assert_eq!(lhit.face, [0, 0, 1]);
        assert!((lhit.local_hit[2] - 0.375).abs() < 1e-6);
        assert!(evaluate_lever_shot(
            "wall",
            "south",
            false,
            lhit.local_hit,
            [0.0, 0.0, -8.0],
        ));

        // Mid-segment hit (`z = 16.375`) along a `15.0`-block bullet step `[10.5, 64.5, 20.0] -> [10.5, 64.5, 5.0]`
        // has zero distance to the segment!
        let d2 = point_to_segment_dist_sq(
            [10.5, 64.5, 16.375],
            [10.5, 64.5, 20.0],
            [10.5, 64.5, 5.0],
        );
        assert!(d2 < 1e-12, "d2={d2}");
    }

    #[test]
    fn lifted_projectile_zero_velocity_and_singleplayer_owner_zero_regressions() {
        let cached = [0.0, -0.35, -14.98];
        // Horizon's `entity_velocity` returns `Some([0.0, 0.0, 0.0])` when a `Thrown` projectile
        // is lifted into `removed` during `Hooks::projectile_impact`: must fall back to `cached`!
        assert_eq!(non_zero_velocity(Some([0.0, 0.0, 0.0]), cached), cached);
        assert_eq!(non_zero_velocity(None, cached), cached);
        assert_eq!(
            non_zero_velocity(Some([1.0, 2.0, -14.5]), cached),
            [1.0, 2.0, -14.5]
        );

        // Singleplayer integrated server: `ProjectileImpactEvent.owner` is `0` (`native_thrower(None) => 0`),
        // whereas `LivingDamagePreEvent.source.causing` carries the local player's `NonZeroU32` entity id (`7`).
        // Matching by `projectile_id` (`event.projectile == event.source.direct as u32 == 42`) preserves
        // the `1.5x` headshot evaluation!
        clear_all_pending_impacts();
        let hs = evaluate_ballistics(18.0, true);
        record_pending_impact(42, 0, 99, hs);
        assert_eq!(take_pending_impact(42, 7, 99), Some(hs));
        assert_eq!(take_pending_impact(42, 7, 99), None);

        record_pending_shield_block(43, 0, 99, 0.88);
        assert_eq!(take_pending_shield_block(43, 7, 99), Some(0.88));
        assert_eq!(take_pending_shield_block(43, 7, 99), None);
    }

    #[test]
    fn switch_hit_boxes_cover_lever_wooden_knob_and_fallback_button_shapes() {
        // Wall lever (`facing=south`, attached at `-Z`): Mojang's base `state_outline` stops at `y = 12/16 (0.75)`
        // and `z = 6/16 (0.375)`, whereas the 45° wooden lever knob reaches `y = 0.80`, `z = 0.59`.
        let base_outline = [[5.0 / 16.0, 4.0 / 16.0, 0.0, 11.0 / 16.0, 12.0 / 16.0, 6.0 / 16.0]];
        let boxes = switch_hit_boxes(true, false, "wall", "south", false, Some(&base_outline));
        assert_eq!(boxes.len(), 2);

        let knob_hit = intersect_segment_with_outline_boxes(
            [10, 64, 6],
            &boxes,
            [10.50, 64.80, 12.0],
            [10.50, 64.80, 6.0],
            BULLET_SWITCH_OUTLINE_RADIUS,
        )
        .expect("aiming at raised wooden lever knob must hit handle envelope");
        assert!(evaluate_lever_shot(
            "wall",
            "south",
            false,
            knob_hit.local_hit,
            [0.0, 0.0, -6.0],
        ));

        // Fallback button synthesis when `engine_boxes` is `None`:
        let fallback_btn = switch_hit_boxes(false, true, "floor", "north", false, None);
        assert_eq!(fallback_btn.len(), 1);
        let floor_hit = intersect_segment_with_outline_boxes(
            [4, 65, 4],
            &fallback_btn,
            [4.50, 66.40, 6.0],
            [4.50, 65.00, 4.50],
            BULLET_SWITCH_OUTLINE_RADIUS,
        );
        assert!(floor_hit.is_some());
    }
}
