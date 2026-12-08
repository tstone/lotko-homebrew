mod apex_terraces;
mod ball_time;
mod bonus;
mod cargo_quay;
mod center_spinner;
mod colors;
mod combos;
mod end_of_ball;
mod extra_ball;
mod final_score_boards;
mod game_greeting;
mod heartwood_multiball;
mod hydro_core;
mod loops;
mod meridian_basins;
mod mini_wizards;
mod mode;
mod mode_manager;
mod mode_run;
mod mode_select;
mod nimbus_promenade;
mod outlane_save;
mod playfield_illumination;
mod progression;
mod ramp_count;
mod scenes;
mod scoop_qualifier;
mod side_quests;
mod skill_shots;
mod skyrail_station;
mod solarium_atrium;
mod spores;
mod status_pages;
mod tilt_presenter;

pub use apex_terraces::*;
pub use ball_time::*;
pub use bonus::*;
pub use cargo_quay::*;
pub use center_spinner::*;
pub use colors::*;
pub use combos::*;
pub use end_of_ball::*;
pub use extra_ball::*;
pub use final_score_boards::*;
pub use game_greeting::*;
pub use heartwood_multiball::*;
pub use hydro_core::*;
pub use loops::*;
pub use meridian_basins::*;
pub use mini_wizards::*;
pub use mode::*;
pub use mode_manager::*;
pub use mode_run::*;
pub use mode_select::*;
pub use nimbus_promenade::*;
pub use outlane_save::*;
pub use playfield_illumination::*;
pub use progression::*;
pub use ramp_count::*;
pub use scenes::*;
pub use scoop_qualifier::*;
pub use side_quests::*;
pub use skill_shots::*;
pub use skyrail_station::*;
pub use solarium_atrium::*;
pub use spores::*;
pub use status_pages::*;
pub use tilt_presenter::*;

/// How long a multiball saves drains once its balls are in play
pub const MULTIBALL_BALL_SAVE: std::time::Duration = std::time::Duration::from_secs(12);

mod points {
  use super::Mode;

  /// A district shot, by the district's step (DESIGN.md, Scoring)
  pub fn mode_hit(mode: Mode) -> u64 {
    match mode.step() {
      1 => 1_500_000,
      2 => 2_250_000,
      3 => 3_500_000,
      4 => 4_250_000,
      _ => 5_000_000,
    }
  }

  /// Completing a district or a mini-wizard, by its step (DESIGN.md, Scoring)
  pub fn mode_completion(mode: Mode) -> u64 {
    if mode.is_mini_wizard() {
      return match mode.step() {
        3 => 110_000_000,
        4 => 150_000_000,
        _ => 175_000_000,
      };
    }
    match mode.step() {
      1 => 35_000_000,
      2 => 50_000_000,
      3 => 70_000_000,
      4 => 80_000_000,
      _ => 90_000_000,
    }
  }

  pub static EXCL_QUAL_HIT: u64 = 50_250;
  pub static EXCL_START: u64 = 350_000;
  pub static BONUS_PER_CITY_MODE: u64 = 5_000_000;
  pub static BONUS_PER_SPORE: u64 = 15_000;
  /// Each spin of the center spinner, doubled by the Apex perk
  pub static CENTER_SPIN: u64 = 10_000;
  pub static SKILL_SHOT: u64 = 500_000;
  /// The drop bank skill shot's consolation for hitting the bank but missing the lit target
  pub static SKILL_SHOT_MISSED: u64 = 50_000;
  /// Apex's setup shot, opening a climb
  pub static APEX_HIT: u64 = 2_000_000;
  /// Taking a terrace, times how many have been taken
  pub static APEX_TERRACE: u64 = 4_000_000;
  /// The ball that took a terrace going on into the subway
  pub static APEX_SUMMIT: u64 = 8_000_000;
  /// Each orbit hit draining the Helix Vaults' vat
  pub static HELIX_DRAIN: u64 = 1_000_000;
  /// A rupture, times how many there have been
  pub static HELIX_RUPTURE: u64 = 20_000_000;
  /// Each shot Caldera Generator puts out
  pub static CALDERA_HIT: u64 = 4_000_000;
  pub static CALDERA_SUPER_JACKPOT: u64 = 120_000_000;
  /// Each drop target in Groundswell, times the bank clears so far plus one
  pub static GROUNDSWELL_JACKPOT: u64 = 3_000_000;
  /// Each bank clear in Groundswell, times how many there have been
  pub static GROUNDSWELL_SUPER_JACKPOT: u64 = 16_000_000;
  /// Breaking one of Halcyon Vents' fan blades, times how many are broken
  pub static HALCYON_BLADE: u64 = 10_000_000;
  pub static HEARTWOOD_JACKPOT: u64 = 5_000_000;
  pub static HEARTWOOD_SUPER_JACKPOT: u64 = 25_000_000;
  /// Each captive ball hit toward the multiball
  pub static HEARTWOOD_CHARGE: u64 = 50_000;
  /// A spore burst with no mode running for it to double
  pub static BURST: u64 = 2_500_000;
  pub static SURVEILLANCE_HIT: u64 = 25_000;
  pub static SURVEILLANCE_SET: u64 = 500_000;
  pub static DRONE_DOWN: u64 = 250_000;
  /// Each drop target while the Sentinels aren't out
  pub static DROP_TARGET_UNDEPLOYED: u64 = 10_000;
  /// A bank clear while the Sentinels aren't out
  pub static BANK_CLEAR_UNDEPLOYED: u64 = 100_000;
  /// The whole bank down within the sweep window, on top of the clear
  pub static DROP_SWEEP: u64 = 3_000_000;
  /// 5 drones down
  pub static SENTINELS_FIRST_AWARD: u64 = 5_000_000;
  /// 15 drones down, until DESIGN.md settles what it is
  pub static SENTINELS_THIRD_AWARD: u64 = 15_000_000;
  pub static ROOT_SEGMENT: u64 = 25_000;
  pub static ROOTS_SPREAD: u64 = 1_000_000;
  /// A 2 shot route
  pub static COMBO: u64 = 1_000_000;
  /// A 3 shot route
  pub static COMBO_LONG: u64 = 2_500_000;
  pub static GRIDLOCK: u64 = 25_000_000;
  /// Times around a loop without leaving it: the first, the second, and each after
  pub static LOOP_AWARDS: [u64; 3] = [2_000_000, 3_000_000, 5_000_000];
}
