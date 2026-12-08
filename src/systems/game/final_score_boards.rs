use frontbox_core::prelude::*;
use frontbox_pinball::{
  GameEndReason, GameEnding, GameStarting, LeaderboardsSystem, TurnEndReason, TurnEnding,
};

use crate::leaderboards::{self, HIGH_SCORES, LOW_SCORE_CHAMPION, OKAYEST_PLAYER, OkayScore};

/// How far a final score can be from the middle of the high and low scores to be the Okayest Player
const OKAYEST_WITHIN: u64 = 1000;

/// A participant in `GameEnding`, ahead of `LeaderboardsSystem`: offers each player's final score to the boards that
/// judge it against the others, Low Score Champ and Okayest Player. Only a game played to its last ball counts, and not
/// for a team that tilted a ball, as tilting each ball away (or quitting at the right score) would make them easy.
#[derive(Default)]
pub struct FinalScoreBoardsSystem {
  /// Teams that tilted a ball in the game in progress
  tilted: Vec<u8>,
}

impl FinalScoreBoardsSystem {
  pub fn new() -> Self {
    Self::default()
  }

  fn submit(&self, game: &GameEnding, ctx: &SystemContext) {
    if game.reason != GameEndReason::Completed {
      return;
    }
    ctx.systems.with::<LeaderboardsSystem, _>(|boards| {
      // the boards as they stood before this game, which isn't on them until initials are entered
      let middle = leaderboards::best(boards, &HIGH_SCORES)
        .zip(leaderboards::best(boards, &LOW_SCORE_CHAMPION))
        .map(|(high, low)| (high + low) / 2);
      for (player, score) in game.scores.iter().enumerate() {
        if self.tilted.contains(&score.team) {
          continue;
        }
        boards.submit(&LOW_SCORE_CHAMPION, player as u8, score.score);
        if let Some(middle) = middle
          && let Some(okay) = okayest(score.score, middle)
        {
          log::info!(
            "FinalScoreBoards: player {} is {} off the middle, {middle}",
            player + 1,
            okay.off_by
          );
          boards.submit(&OKAYEST_PLAYER, player as u8, okay);
        }
      }
    });
  }
}

impl System for FinalScoreBoardsSystem {
  fn on_event(&mut self, event: &dyn Event, _ctx: &SystemContext) {
    if event.is::<RoutineStarted<GameStarting>>() {
      self.tilted.clear();
    } else if let Some(started) = event.downcast_ref::<RoutineStarted<TurnEnding>>()
      && started.routine.reason == TurnEndReason::Tilted
    {
      log::info!(
        "FinalScoreBoards: team {} tilted, so its final score counts for no board",
        started.routine.team
      );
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

/// `score` for Okayest Player, if it's within [`OKAYEST_WITHIN`] of `middle`
fn okayest(score: u64, middle: u64) -> Option<OkayScore> {
  let off_by = score.abs_diff(middle);
  (off_by <= OKAYEST_WITHIN).then_some(OkayScore { off_by, score })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn okayest_is_within_1000_either_side() {
    assert_eq!(okayest(250_001_000, 250_000_000).map(|okay| okay.off_by), Some(1000));
    assert_eq!(okayest(249_999_000, 250_000_000).map(|okay| okay.off_by), Some(1000));
    assert_eq!(okayest(250_001_001, 250_000_000), None);
  }
}
