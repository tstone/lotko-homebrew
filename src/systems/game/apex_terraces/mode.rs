use frontbox_core::prelude::*;
use frontbox_lighting::prelude::*;
use frontbox_pinball::{ScoreExt, ShotHit};
use frontbox_sound::SoundSystemExt;

use crate::hardware::arc_ramp::{self, ArcSubway};
use crate::hardware::main_shot::{MainShot, MainShotHit};
use crate::hardware::right_pass_lane::{self, RightPassLaneHit};
use crate::systems::game::{
  Mode, ModeManager, ModeRun, RootLashed, SporesSystem, flash_scene, glow_scene, points,
};
use crate::systems::speaker_rings::RingCountdown;
use crate::systems::{Callout, SayExt, sounds};

/// Terraces to take to complete the mode, with the time each climb gives: less the higher it goes (start values)
const CLIMB_TIMES: [Duration; 4] = [
  Duration::from_secs(8),
  Duration::from_secs(7),
  Duration::from_secs(6),
  Duration::from_secs(5),
];

/// How long after a terrace is taken the ball can still reach the subway for the summit bonus
const SUMMIT_TIME: Duration = Duration::from_secs(3);

/// The climb (design/city/apex-terraces.md). The arc ramp is the road up the cliff. A setup shot, the right pass lane
/// and the lift ramp in turn, opens a climb, and the arc ramp in time takes a terrace. The arc's LEDs run down as the
/// climb's time, and each climb is shorter than the last. A ball that goes on into the subway reaches the summit for a
/// bonus. Running out of time costs nothing but the climb: the setup shot lights again.
pub struct ApexTerracesMode {
  run: ModeRun,
  /// Terraces taken, which a resume keeps
  terraces: u8,
  /// The open climb's timer, while the arc ramp is lit
  climb_timer: Option<u64>,
  /// The open climb's time draining on the speaker rings
  rings: RingCountdown,
  /// While set, the ball that took the last terrace can still reach the subway for the summit
  summit_timer: Option<u64>,
  /// The lit setup shot, or the arc ramp and its timer while a climb is open
  target_scene: ScenePlayer,
  climb_scene: Option<ScenePlayer>,
}

impl ApexTerracesMode {
  pub fn new() -> Self {
    Self {
      run: ModeRun::new(Mode::ApexTerraces, CLIMB_TIMES.len() as u8),
      terraces: 0,
      climb_timer: None,
      rings: RingCountdown::new(),
      summit_timer: None,
      target_scene: ScenePlayer::new(Self::setup_scene(Setup::PassLane)),
      climb_scene: None,
    }
  }

  /// The setup shot, glowing gold
  fn setup_scene(setup: Setup) -> PlayableScene {
    glow_scene(setup.leds(), Mode::ApexTerraces.color())
  }

  /// The arc ramp's hex while a climb is open
  fn arc_scene() -> PlayableScene {
    glow_scene(MainShot::ArcRamp.hex_center(), Mode::ApexTerraces.color())
  }

  /// The arc's LEDs lit gold, going out toward the subway over `time`
  fn timer_scene(time: Duration) -> PlayableScene {
    scene!("apex_terraces/climb.scene", arc_ramp::ARC_LEDS.q())
      .variable("color", Mode::ApexTerraces.color())
      .over(time)
  }

  /// The setup shot for the next terrace: the pass lane, then the lift ramp, in turn
  fn setup(&self) -> Setup {
    if self.terraces % 2 == 0 {
      Setup::PassLane
    } else {
      Setup::LiftRamp
    }
  }

  fn is_climbing(&self) -> bool {
    self.climb_timer.is_some()
  }

  /// The setup shot was made: the arc ramp lights, with the time this terrace gives
  fn open_climb(&mut self, ctx: &SystemContext) {
    if self.terraces == 0 {
      ctx.say(Callout::ThisIsAnExclusiveArea);
    }
    ctx.add_points(points::APEX_HIT);
    let time = ctx
      .systems
      .expect::<ModeManager>()
      .mode_timer(CLIMB_TIMES[self.terraces as usize]);
    log::info!(
      "ApexTerraces: climb {} open for {:?}",
      self.terraces + 1,
      time
    );
    ctx.play_sfx(sounds::city_hit(0.3));
    ctx.play_scene(&flash_scene(self.setup().leds(), Rgba::white()));
    self.climb_timer = Some(ctx.timers.start(ClimbTimeUp, time.once()));
    self.rings.start(time, Mode::ApexTerraces.color(), ctx);
    self.target_scene.replace_scene(Self::arc_scene(), ctx);
    if let Some(mut previous) = self
      .climb_scene
      .replace(ScenePlayer::started(Self::timer_scene(time), ctx))
    {
      previous.stop(ctx);
    }
  }

  /// The arc ramp was made while the climb was open, taking `terraces`: two in a spore burst
  fn take_terraces(&mut self, terraces: u8, ctx: &SystemContext) {
    self.close_climb(ctx);
    let before = self.terraces;
    self.terraces = (self.terraces + terraces).min(CLIMB_TIMES.len() as u8);
    for taken in before + 1..=self.terraces {
      ctx.add_points(points::APEX_TERRACE * taken as u64);
    }
    log::info!("ApexTerraces: terrace {} taken", self.terraces);
    ctx.play_scene(&flash_scene(&arc_ramp::ARC_LEDS.q(), Rgba::green()));

    if self.terraces as usize == CLIMB_TIMES.len() {
      self.target_scene.stop(ctx);
      self
        .run
        .complete(completing_scene!("apex_terraces/start.scene"), ctx);
      return;
    }

    ctx.play_sfx(sounds::IMPACT_DIRT);
    ctx.say(if Callout::now_and_then() {
      Callout::LePriceDropping
    } else {
      Callout::WarningStructuralConcern
    });
    self.run.progress(self.terraces);
    self.summit_timer = Some(ctx.timers.start(SummitMissed, SUMMIT_TIME.once()));
    self.show_setup(ctx);
  }

  /// The ball that took the terrace went all the way into the subway
  fn summit(&mut self, ctx: &SystemContext) {
    if let Some(timer) = self.summit_timer.take() {
      ctx.timers.cancel(timer);
    }
    log::info!("ApexTerraces: summit");
    ctx.add_points(points::APEX_SUMMIT);
    ctx.play_sfx(sounds::city_hit(1.0));
    ctx.play_scene(&flash_scene(&arc_ramp::SUBWAY_LEDS.q(), Mode::ApexTerraces.color()));
  }

  fn climb_time_up(&mut self, ctx: &SystemContext) {
    self.climb_timer = None;
    log::info!("ApexTerraces: climb {} ran out", self.terraces + 1);
    ctx.play_sfx(sounds::HIT_ORGANIC_LOW3);
    self.close_climb(ctx);
    self.show_setup(ctx);
  }

  fn close_climb(&mut self, ctx: &SystemContext) {
    if let Some(timer) = self.climb_timer.take() {
      ctx.timers.cancel(timer);
    }
    self.rings.stop(ctx);
    if let Some(mut scene) = self.climb_scene.take() {
      scene.stop(ctx);
    }
  }

  fn show_setup(&mut self, ctx: &SystemContext) {
    self
      .target_scene
      .replace_scene(Self::setup_scene(self.setup()), ctx);
  }

  /// A setup shot was made, which opens a climb if it's the lit one
  fn on_setup(&mut self, setup: Setup, ctx: &SystemContext) {
    if !self.is_climbing() && setup == self.setup() {
      self.open_climb(ctx);
    }
  }

  fn on_arc_ramp(&mut self, ctx: &SystemContext) {
    if self.is_climbing() {
      let terraces = ctx.systems.expect::<SporesSystem>().mode_shot(ctx.into());
      self.take_terraces(terraces, ctx);
    }
  }

  /// Each hit of a Root Lash makes the shot the climb is waiting on: the arc ramp if it's open, or else the setup shot
  fn on_lash(&mut self, hits: u8, ctx: &SystemContext) {
    for _ in 0..hits {
      if self.run.is_starting() || self.terraces as usize == CLIMB_TIMES.len() {
        return;
      }
      if self.is_climbing() {
        self.take_terraces(1, ctx);
      } else {
        self.open_climb(ctx);
      }
    }
  }
}

impl System for ApexTerracesMode {
  fn is_active(&self, ctx: &SystemContext) -> bool {
    ctx.systems.expect::<ModeManager>().current_mode() == Some(Mode::ApexTerraces)
  }

  fn on_spawn(&mut self, ctx: &SystemContext) {
    self.run.begin(ctx);
  }

  /// A resume keeps the terraces taken, and lights the next setup shot
  fn on_reactivate(&mut self, ctx: &SystemContext) {
    ctx.activate_light_declarations();
    self.run.begin(ctx);
    if self.run.is_starting() {
      self.run.reset_progress();
    }
    self.show_setup(ctx);
  }

  fn on_deactivate(&mut self, ctx: &SystemContext) {
    self.close_climb(ctx);
    if let Some(timer) = self.summit_timer.take() {
      ctx.timers.cancel(timer);
    }
    self.run.interrupt(ctx);
    ctx.deactivate_light_declarations();
  }

  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    self.run.on_event(event, ctx);

    if event.is::<ClimbTimeUp>() {
      self.climb_time_up(ctx);
    } else if event.is::<SummitMissed>() {
      self.summit_timer = None;
    } else if event.is::<RightPassLaneHit>() {
      self.on_setup(Setup::PassLane, ctx);
    } else if let Some(hit) = event.downcast_ref::<MainShotHit>() {
      match hit.shot {
        MainShot::LiftRamp => self.on_setup(Setup::LiftRamp, ctx),
        MainShot::ArcRamp => self.on_arc_ramp(ctx),
        _ => {}
      }
    } else if event.is::<ShotHit<ArcSubway>>() && self.summit_timer.is_some() {
      self.summit(ctx);
    } else if let Some(lash) = event.downcast_ref::<RootLashed>() {
      self.on_lash(lash.hits, ctx);
    }
  }

  fn on_tick(&mut self, _delta: Duration, ctx: &SystemContext) {
    if self.run.apply(ctx) {
      return;
    }

    self.target_scene.start(ctx);
  }
}

/// The shots that open a climb
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Setup {
  PassLane,
  LiftRamp,
}

impl Setup {
  fn leds(self) -> &'static LightQ {
    match self {
      Self::PassLane => &right_pass_lane::ARROW_LED_Q,
      Self::LiftRamp => MainShot::LiftRamp.hex_center(),
    }
  }
}

#[derive(serde::Serialize, Event)]
struct ClimbTimeUp;

#[derive(serde::Serialize, Event)]
struct SummitMissed;

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_scenes_load() {
    ApexTerracesMode::setup_scene(Setup::PassLane);
    ApexTerracesMode::setup_scene(Setup::LiftRamp);
    ApexTerracesMode::arc_scene();
    ApexTerracesMode::timer_scene(Duration::from_secs(5));
  }

  #[test]
  fn the_setup_takes_turns() {
    let mut mode = ApexTerracesMode::new();
    let setups: Vec<Setup> = (0..4)
      .map(|terraces| {
        mode.terraces = terraces;
        mode.setup()
      })
      .collect();
    assert_eq!(
      setups,
      [
        Setup::PassLane,
        Setup::LiftRamp,
        Setup::PassLane,
        Setup::LiftRamp
      ]
    );
  }

  #[test]
  fn each_climb_is_shorter_than_the_last() {
    assert!(CLIMB_TIMES.windows(2).all(|pair| pair[1] < pair[0]));
  }
}
