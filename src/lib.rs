//! Dawn of Time: Japanese Blocks — TRUE smart placement (pure `api = "0.2"`, 0 mixins).
//! - Clicking a vertical wall face (N/S/E/W) snaps flush onto THAT exact clicked wall face.
//! - Clicking a floor or ceiling snaps to the edge closest to your crosshair (hit point within the block):
//!   front/back/left/right edge of the block!
//! - Clicking the center of a floor / open window falls back to your look direction (yaw).
//! - Zero trapdoor click sounds, zero ladder climbability, zero solid-backing requirement.
use mod_api::{
    self, BlockPart, BlockState, Direction, Hooks, LevelHost, Registrar, RegistrationContext,
    StateForPlacementEvent,
};

const SMART_WALL_BLOCKS: &[&str] = &[
    "dawnoftime_jp:bamboo_lattice",
    "dawnoftime_jp:bamboo_planks_plate",
    "dawnoftime_jp:charred_spruce_boards_plate",
    "dawnoftime_jp:charred_spruce_lattice",
    "dawnoftime_jp:charred_spruce_planks_plate",
    "dawnoftime_jp:charred_spruce_roof_support",
    "dawnoftime_jp:charred_spruce_shutters",
    "dawnoftime_jp:charred_spruce_tall_shutters",
    "dawnoftime_jp:gray_roof_tiles_plate",
    "dawnoftime_jp:ikebana_flower_pot",
    "dawnoftime_jp:japanese_emblem",
    "dawnoftime_jp:paper_decorated_window",
    "dawnoftime_jp:paper_folding_screen",
    "dawnoftime_jp:red_painted_lattice",
    "dawnoftime_jp:red_painted_oak_planks_plate",
    "dawnoftime_jp:red_painted_oak_shutters",
    "dawnoftime_jp:red_painted_roof_support",
    "dawnoftime_jp:red_painted_shutters",
    "dawnoftime_jp:red_painted_small_shutters",
    "dawnoftime_jp:spruce_legless_chair",
    "dawnoftime_jp:spruce_roof_support",
    "dawnoftime_jp:stone_lantern",
    "dawnoftime_jp:tatami_mat",
    "dawnoftime_jp:thatch_bamboo_plate",
];

fn facing_from_yaw(yaw_deg: f32) -> &'static str {
    let yaw = yaw_deg.rem_euclid(360.0);
    if (45.0..135.0).contains(&yaw) {
        "east"
    } else if (135.0..225.0).contains(&yaw) {
        "south"
    } else if (225.0..315.0).contains(&yaw) {
        "west"
    } else {
        "north"
    }
}

fn facing_from_hit(dx: f64, dz: f64, yaw_deg: f32) -> &'static str {
    // Remember v0.2.14 orientation:
    //   facing=south sits at z=0 (NORTH edge)
    //   facing=north sits at z=1 (SOUTH edge)
    //   facing=east  sits at x=0 (WEST edge)
    //   facing=west  sits at x=1 (EAST edge)
    let cx = dx - 0.5;
    let cz = dz - 0.5;
    if cx.abs() < 0.15 && cz.abs() < 0.15 {
        return facing_from_yaw(yaw_deg);
    }
    if cx.abs() > cz.abs() {
        if cx < 0.0 { "east" } else { "west" }
    } else if cz < 0.0 {
        "south"
    } else {
        "north"
    }
}

struct SmartWallPlacement;

#[mod_api::horizon_part]
impl BlockPart for SmartWallPlacement {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = match event.context.face {
            Direction::North => "north",
            Direction::South => "south",
            Direction::East => "east",
            Direction::West => "west",
            Direction::Up | Direction::Down => {
                let dx = (event.context.hit[0] - f64::from(event.context.pos.x)).clamp(0.0, 1.0);
                let dz = (event.context.hit[2] - f64::from(event.context.pos.z)).clamp(0.0, 1.0);
                facing_from_hit(dx, dz, event.context.yaw)
            }
        };
        let next = level.state_with_property(event.state, "facing", facing)?;
        Some(Some(next))
    }
}

#[derive(Default)]
struct DawnOfTimeJpMod;

#[mod_api::horizon_mod]
impl Hooks for DawnOfTimeJpMod {
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        for &block_id in SMART_WALL_BLOCKS {
            let key = registrar.block_key(block_id);
            registrar.block_part(key, SmartWallPlacement);
        }
    }
}
