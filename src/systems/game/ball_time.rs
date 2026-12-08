use std::time::Instant;

use frontbox_core::prelude::*;
use frontbox_pinball::{TurnActive, TurnEnding};

use crate::leaderboards;

/// Times each ball, from when it's in play to when its turn ends, for Stayin' Alive. At the root: one turn is timed at
/// a time, whoever's it is.
#[derive(Default)]
pub struct BallTimeSystem {
  /// When the ball in play became active
  active_at: Option<Instant>,
}

impl BallTimeSystem {
  pub fn new() -> Self {
    Self::default()
  }
}

impl System for BallTimeSystem {
  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if event.is::<TurnActive>() {
      self.active_at = Some(Instant::now());
    } else if event.is::<RoutineStarted<TurnEnding>>()
      && let Some(active_at) = self.active_at.take()
    {
      leaderboards::submit(&leaderboards::STAYIN_ALIVE, active_at.elapsed(), ctx);
    }
  }
}
