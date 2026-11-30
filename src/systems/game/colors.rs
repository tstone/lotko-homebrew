//! Colors with one job across the playfield (DESIGN.md, Lighting language), each on lotko's palette (palette.hex).
//! A mode's own color is `Mode::color`.

use frontbox_lighting::prelude::*;

/// The Steward, and nothing else: whatever it does to the playfield, such as a blocked walkway or a watching camera
pub const STEWARD_COLOR: Rgba<u8> = Rgba([255, 0, 0, 255]);

/// What saves a ball: ball save, outlane saves and extra balls. Turquoise, so it reads apart from the forest's green.
pub const SAVE_COLOR: Rgba<u8> = Rgba([23, 207, 168, 255]);

/// Combos: the shots that continue a route, and a route made. Pink, which no mode uses.
pub const COMBO_COLOR: Rgba<u8> = Rgba([227, 60, 135, 255]);
