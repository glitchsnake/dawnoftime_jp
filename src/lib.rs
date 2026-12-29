//! Dawn of Time: Japanese Blocks — smart vanilla-style placement (pure `api = "0.2"`, 0 mixins).
//! - Clicking a vertical wall face (N/S/E/W) snaps the block flush onto THAT exact clicked face.
//! - Clicking a floor or ceiling (or open window frame) places freely facing the player's yaw.
//! - Zero trapdoor click sounds, zero ladder climbability, zero solid-backing requirement.
use mod_api::{
    self, BlockPart, BlockState, Direction, Hooks, LevelHost, Registrar, RegistrationContext,
    StateForPlacementEvent,
};

const SMART_WALL_BLOCKS: &[&str] = &[
    "dawnoftime_jp:bamboo_lattice",
    "dawnoftime_jp:charred_spruce_lattice",
    "dawnoftime_jp:red_painted_lattice",
    "dawnoftime_jp:japanese_emblem",
    "dawnoftime_jp:bamboo_planks_plate",
    "dawnoftime_jp:charred_spruce_boards_plate",
    "dawnoftime_jp:charred_spruce_planks_plate",
    "dawnoftime_jp:gray_roof_tiles_plate",
    "dawnoftime_jp:red_painted_oak_planks_plate",
    "dawnoftime_jp:thatch_bamboo_plate",
    "dawnoftime_jp:charred_spruce_roof_support",
    "dawnoftime_jp:red_painted_roof_support",
    "dawnoftime_jp:spruce_roof_support",
    "dawnoftime_jp:charred_spruce_shutters",
    "dawnoftime_jp:charred_spruce_tall_shutters",
    "dawnoftime_jp:red_painted_oak_shutters",
    "dawnoftime_jp:red_painted_shutters",
    "dawnoftime_jp:red_painted_small_shutters",
];

fn facing_from_yaw(yaw_deg: f32) -> &'static str {
    // Match carved_pumpkin: block faces back toward the player.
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
            Direction::Up | Direction::Down => facing_from_yaw(event.context.yaw),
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
