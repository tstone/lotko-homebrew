mod mode;

pub use mode::*;

use frontbox_core::prelude::*;

use crate::hardware::main_shot::MainShot;

/// The shots the Steward has blocked, which can't be hit while they are, set by `NimbusPromenadeMode`. Empty while
/// none are. Combos leave them out.
#[derive(State, serde::Serialize, Debug, Default, Clone, PartialEq, Eq)]
pub struct BlockedShots(pub Vec<MainShot>);
