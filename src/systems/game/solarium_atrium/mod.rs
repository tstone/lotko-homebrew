use std::sync::LazyLock;

use frontbox_lighting::prelude::*;

mod mode;

pub use mode::*;

use crate::systems::game::Mode;

pub static MODE_COLOR: LazyLock<Rgba<u8>> = LazyLock::new(|| Mode::SolariumAtrium.color());
