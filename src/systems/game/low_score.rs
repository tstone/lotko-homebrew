use frontbox_core::prelude::*;
use frontbox_pinball::{
  GameEndReason, GameEnding, GameStarting, LeaderboardsSystem, TurnEndReason, TurnEnding,
};

use crate::leaderboards::LOW_SCORE_CHAMPION;

/// A participant in `GameEnding`, ahead of `LeaderboardsSystem`: offers each player's final score to Low Score Champ.
/// Only a game played to its last ball counts, and not for a team that tilted a ball, as tilting each ball away would
/// make it easy.
#[derive(Default)]
pub struct LowScoreSystem {
  /// Teams that tilted a ball in the game in progress
  tilted: Vec<u8>,
}

impl LowScoreSystem {
  pub fn new() -> Self {
    Self::default()
  }

  fn submit(&self, game: &GameEnding, ctx: &SystemContext) {
    if game.reason != GameEndReason::Completed {
      return;
    }
    ctx.systems.with::<LeaderboardsSystem, _>(|leaderboards| {
      for (player, score) in game.scores.iter().enumerate() {
        if !self.tilted.contains(&score.team) {
          leaderboards.submit(&LOW_SCORE_CHAMPION, player as u8, score.score);
        }
      }
    });
  }
}

impl System for LowScoreSystem {
  fn on_event(&mut self, event: &dyn Event, _ctx: &SystemContext) {
    if event.is::<RoutineStarted<GameStarting>>() {
      self.tilted.clear();
    } else if let Some(started) = event.downcast_ref::<RoutineStarted<TurnEnding>>()
      && started.routine.reason == TurnEndReason::Tilted
    {
      log::info!("LowScore: team {} tilted, so it can't take Low Score Champ", started.routine.team);
      self.tilted.push(started.routine.team);
    }
  }

  fn on_routine(&mut self, routine: &dyn Event, ctx: &SystemContext) {
    if let Some(game) = routine.downcast_ref::<GameEnding>() {
      self.submit(game, ctx);
      ctx.routines.complete_step::<GameEnding>();
    }
  }
}
