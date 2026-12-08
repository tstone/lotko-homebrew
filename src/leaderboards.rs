//! The game's leaderboards, kept by `LeaderboardsSystem`. See `frontbox_pinball`'s leaderboards for how they work.

use std::sync::LazyLock;

use frontbox_core::prelude::*;
use frontbox_pinball::{GameManagerExt, Leaderboard, LeaderboardValue, LeaderboardsSystem};

/// The bits of an [`OkayScore`] that hold the score, below how far off it was
const OKAY_SCORE_BITS: u32 = 40;

use crate::systems::game::Mode;

/// Each player's score at the end of a game, filled in by `LeaderboardsSystem`
pub static HIGH_SCORES: LazyLock<Leaderboard<u64>> = LazyLock::new(|| {
  Leaderboard::highest("High Scores", 5)
    .key("high_scores")
    .rank_titles(["Grand Champion"])
    .defaults([
      ("AAA", 400_000_000),
      ("BBB", 300_000_000),
      ("CCC", 200_000_000),
      ("DDD", 150_000_000),
      ("EEE", 100_000_000),
    ])
});

/// The biggest end-of-ball bonus
pub static BONUS_CHAMPION: LazyLock<Leaderboard<u64>> =
  LazyLock::new(|| Leaderboard::highest("Bonus Champ", 1).key("bonus_champion"));

/// The longest ball, from when it's in play to when its turn ends (`BallTimeSystem`)
pub static STAYIN_ALIVE: LazyLock<Leaderboard<Duration>> =
  LazyLock::new(|| Leaderboard::highest("Stayin' Alive", 1).key("longest_ball"));

/// The lowest final score of a game played to its last ball without a tilt, filled in by `FinalScoreBoardsSystem`. It starts at
/// 100M, to see how low it goes.
pub static LOW_SCORE_CHAMPION: LazyLock<Leaderboard<u64>> = LazyLock::new(|| {
  Leaderboard::lowest("Low Score Champ", 1)
    .key("low_score_champion")
    .defaults([("LOW", 100_000_000)])
});

/// A final score within 1,000 of the middle of the top high score and Low Score Champ, filled in by
/// `FinalScoreBoardsSystem`. Whoever got closest to the middle holds it.
pub static OKAYEST_PLAYER: LazyLock<Leaderboard<OkayScore>> =
  LazyLock::new(|| Leaderboard::lowest("Okayest Player", 1).key("okayest_player"));

/// The most Helix Vaults has scored in a game
pub static BIGGEST_FLOOD: LazyLock<Leaderboard<u64>> =
  LazyLock::new(|| Leaderboard::highest("Biggest Flood", 1).key("biggest_flood"));

/// The most Halcyon Vents has scored in a game
pub static HALCYON_VENTS_CHAMPION: LazyLock<Leaderboard<u64>> =
  LazyLock::new(|| Leaderboard::highest("Halcyon Champ", 1).key("halcyon_vents_champion"));

/// The most one Groundswell has scored
pub static GROUNDSWELL_CHAMPION: LazyLock<Leaderboard<u64>> =
  LazyLock::new(|| Leaderboard::highest("Groundswell Champ", 1).key("groundswell_champion"));

/// The quickest Caldera Generator, from the dark coming down to the super jackpot, counting only the time it was running
pub static FASTEST_CALDERA: LazyLock<Leaderboard<Duration>> =
  LazyLock::new(|| Leaderboard::lowest("Fastest Caldera", 1).key("fastest_caldera"));

/// The most one Heartwood multiball has scored
pub static HEARTWOOD_CHAMPION: LazyLock<Leaderboard<u64>> =
  LazyLock::new(|| Leaderboard::highest("Heartwood Champ", 1).key("heartwood_champion"));

/// The most times the roots were spread in a game
pub static DEEP_ROOTS: LazyLock<Leaderboard<u32>> =
  LazyLock::new(|| Leaderboard::highest("Deep Roots", 1).key("deep_roots"));

/// The most spores applied in a game
pub static SPORE_CHAMPION: LazyLock<Leaderboard<u32>> =
  LazyLock::new(|| Leaderboard::highest("Spore Champ", 1).key("spore_champion"));

/// The most times around one loop without leaving it. Kept under the key it had when only the reflex shot counted.
pub static LOOP_CHAMPION: LazyLock<Leaderboard<u32>> =
  LazyLock::new(|| Leaderboard::highest("Loop Champ", 1).key("arc_streak_champion"));

/// The most center spinner spins in a game
pub static SPINNER_CHAMPION: LazyLock<Leaderboard<u32>> =
  LazyLock::new(|| Leaderboard::highest("Spinner Champ", 1).key("spinner_champion"));

/// The most ramps made in a game (`RampCountSystem`)
pub static WAMPS_CHAMPION: LazyLock<Leaderboard<u32>> =
  LazyLock::new(|| Leaderboard::highest("Wamps Champion", 1).key("wamps_champion"));

/// The most sets of cameras blinded in a game
pub static BLIND_SPOT: LazyLock<Leaderboard<u32>> =
  LazyLock::new(|| Leaderboard::highest("Blind Spot", 1).key("blind_spot"));

/// Every board, in the order they're shown
pub fn system(path: &str) -> LeaderboardsSystem {
  LeaderboardsSystem::new(path)
    .final_scores(&HIGH_SCORES)
    .board(&BIGGEST_FLOOD)
    .board(&HALCYON_VENTS_CHAMPION)
    .board(&GROUNDSWELL_CHAMPION)
    .board(&FASTEST_CALDERA)
    .board(&HEARTWOOD_CHAMPION)
    .board(&DEEP_ROOTS)
    .board(&SPORE_CHAMPION)
    .board(&LOOP_CHAMPION)
    .board(&SPINNER_CHAMPION)
    .board(&WAMPS_CHAMPION)
    .board(&BLIND_SPOT)
    .board(&BONUS_CHAMPION)
    .board(&STAYIN_ALIVE)
    .board(&LOW_SCORE_CHAMPION)
    .board(&OKAYEST_PLAYER)
}

/// The board for what a mini-wizard scores. `None` for one without a board: Caldera Generator scores much the same
/// every time, so its board is for the fastest ([`FASTEST_CALDERA`]).
pub fn mini_wizard_total(mode: Mode) -> Option<&'static Leaderboard<u64>> {
  match mode {
    Mode::HelixVaults => Some(&BIGGEST_FLOOD),
    Mode::HalcyonVents => Some(&HALCYON_VENTS_CHAMPION),
    Mode::Groundswell => Some(&GROUNDSWELL_CHAMPION),
    _ => None,
  }
}

/// The best on `board` as it stands, its defaults included, for players on their own
pub fn best<T: LeaderboardValue>(boards: &LeaderboardsSystem, board: &Leaderboard<T>) -> Option<T> {
  boards.entries(board).into_iter().next().map(|entry| entry.value)
}

/// Offer `value` for `board` from the player whose turn it is. Only their best is kept, so a running count or total
/// can be submitted each time it goes up.
pub fn submit<T: LeaderboardValue>(board: &Leaderboard<T>, value: T, ctx: &SystemContext) {
  let player = ctx
    .game_manager()
    .and_then(|game| Some(game.session()?.current_player()));
  let Some(player) = player else {
    return;
  };
  ctx
    .systems
    .with::<LeaderboardsSystem, _>(|leaderboards| leaderboards.submit(board, player, value));
}

/// A final score for Okayest Player, with how far it was from the middle. It's ranked by how far off it was, closest
/// first, and shown as the score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OkayScore {
  pub off_by: u64,
  pub score: u64,
}

impl LeaderboardValue for OkayScore {
  fn to_raw(&self) -> u64 {
    (self.off_by << OKAY_SCORE_BITS) | self.score
  }

  fn from_raw(raw: u64) -> Self {
    Self {
      off_by: raw >> OKAY_SCORE_BITS,
      score: raw & ((1 << OKAY_SCORE_BITS) - 1),
    }
  }

  fn format(raw: u64) -> String {
    <u64 as LeaderboardValue>::format(Self::from_raw(raw).score)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_closest_okay_score_ranks_first_and_shows_the_score() {
    let close = OkayScore { off_by: 20, score: 250_000_020 };
    let far = OkayScore { off_by: 400, score: 249_999_600 };
    assert!(close.to_raw() < far.to_raw());
    assert_eq!(OkayScore::from_raw(far.to_raw()), far);
    assert_eq!(OkayScore::format(close.to_raw()), <u64 as LeaderboardValue>::format(250_000_020));
  }
}
