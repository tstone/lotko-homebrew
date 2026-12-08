use frontbox_core::prelude::*;
use frontbox_pinball::TurnPhase;

use crate::hardware::main_shot::{MainShot, MainShotHit};
use crate::leaderboards;

/// Counts the ramps made in a game for Wamps Champion: the dome, arc and lift ramps, the lift ramp up or down. Belongs
/// in the team template, so the count is the team's.
#[derive(Clone, Default)]
pub struct RampCountSystem {
  /// Ramps made this game
  ramps: u32,
}

impl RampCountSystem {
  pub fn new() -> Self {
    Self::default()
  }
}

impl System for RampCountSystem {
  fn is_active(&self, ctx: &SystemContext) -> bool {
    ctx.states.is(TurnPhase::Active)
  }

  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if let Some(hit) = event.downcast_ref::<MainShotHit>()
      && is_ramp(hit.shot)
    {
      self.ramps += 1;
      leaderboards::submit(&leaderboards::WAMPS_CHAMPION, self.ramps, ctx);
    }
  }
}

fn is_ramp(shot: MainShot) -> bool {
  matches!(shot, MainShot::DomeRamp | MainShot::ArcRamp | MainShot::LiftRamp)
}
