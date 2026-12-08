use frontbox_core::prelude::*;
use frontbox_pinball::{DropBankSwept, ScoreExt};

use crate::hardware::drop_bank::Bank;
use crate::systems::dmd::play_announcement;
use crate::systems::game::points;

/// A drop sweep (DESIGN.md, Drop sweep): the whole bank down within `DropBankSystem`'s sweep window scores
/// [`points::DROP_SWEEP`], with a scene that says the award. It's on top of whatever the clear does. Belongs in the
/// player template.
#[derive(Clone)]
pub struct DropSweepSystem;

impl System for DropSweepSystem {
  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if event.is::<DropBankSwept<Bank>>() {
      log::info!("DropSweep: swept");
      ctx.add_points(points::DROP_SWEEP);
      play_announcement("dmd/drop_sweep.scene", ctx);
    }
  }
}
