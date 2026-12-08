//! The game's leaderboards, kept by `LeaderboardsSystem`. See `frontbox_pinball`'s leaderboards for how they work.

use std::sync::LazyLock;

use frontbox_core::prelude::*;
use frontbox_pinball::{GameManagerExt, Leaderboard, LeaderboardValue, LeaderboardsSystem};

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

/// The lowest final score of a game played to its last ball without a tilt, filled in by `LowScoreSystem`. It starts at
/// 100M, to see how low it goes.
pub static LOW_SCORE_CHAMPION: LazyLock<Leaderboard<u64>> = LazyLock::new(|| {
  Leaderboard::lowest("Low Score Champ", 1)
    .key("low_score_champion")
    .defaults([("LOW", 100_000_000)])
});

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
    .board(&BLIND_SPOT)
    .board(&BONUS_CHAMPION)
    .board(&STAYIN_ALIVE)
    .board(&LOW_SCORE_CHAMPION)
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
