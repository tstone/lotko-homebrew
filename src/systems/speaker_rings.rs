use frontbox_core::prelude::*;
use frontbox_gfx::prelude::Cycle;
use frontbox_lighting::prelude::*;
use frontbox_pinball::{
  BallDraining, BallSaved, GameSession, TurnStartReason, TurnStarting,
};
use frontbox_scene::{Completes, PlayableScene, ScenePlayer, SceneSystemExt};

use crate::hardware::backbox;
use crate::hardware::more_tags::Speaker;
use crate::systems::game::{ModeManager, ModeSlotsChanged};

// What shows on the backbox speaker rings (design/moments.md, Speaker rings), from the bottom up. The scenes in
// `leds/speakers` carry their own z, and these are what they're at.
//
// - The running mode's color, at half brightness: `SpeakerRingsSystem`, at `MODE_Z`
// - Countdowns, a ring draining for anything on a clock: `RingCountdown`, at 5
// - Moments: a drain, a save, the player up: `SpeakerRingsSystem`, at 8
// - The Steward's voice: `SpeakingScene`, at 9
// - The tilt warning, at 10

/// The z of the running mode's color, under everything else on the rings
const MODE_Z: i8 = 0;

/// How bright the running mode's color is on the rings
const MODE_BRIGHTNESS: f32 = 0.5;

/// Each speaker ring on its own, for a scene drawn around one ring
fn rings() -> [LightQ; 2] {
  [
    backbox::LEFT_SPEAKER_LEDS.q(),
    backbox::RIGHT_SPEAKER_LEDS.q(),
  ]
}

/// Plays `scene` around each ring, as made for that ring by `scene`
fn play_on_rings(scene: impl Fn(LightQ) -> PlayableScene<Completes>, ctx: &SystemContext) {
  for ring in rings() {
    ctx.play_scene(&scene(ring));
  }
}

/// Both speaker rings draining for something on a clock, so a player can read the time without looking down. A
/// system with a timer owns one, starts it with the timer and stops it when the timer ends some other way. One that
/// runs out on its own goes dark by itself.
#[derive(Clone, Default)]
pub struct RingCountdown {
  playing: Vec<ScenePlayer>,
}

impl RingCountdown {
  pub fn new() -> Self {
    Self::default()
  }

  /// Fills both rings in `color` and drains them over `duration`, replacing any countdown this one is showing
  pub fn start(&mut self, duration: Duration, color: Rgba<u8>, ctx: &SystemContext) {
    self.stop(ctx);
    self.playing = rings()
      .into_iter()
      .map(|ring| {
        let scene = scene!("speakers/countdown.scene", ring)
          .variable("color", color)
          .over(duration);
        ScenePlayer::started(scene, ctx)
      })
      .collect();
  }

  pub fn stop(&mut self, ctx: &SystemContext) {
    for mut playing in self.playing.drain(..) {
      playing.stop(ctx);
    }
  }
}

/// The speaker rings' own jobs during a game: the running mode's color under everything, at half brightness, so a
/// glance up says what's running, and the moments of a turn played over it. A drain that ends the ball falls away down
/// each ring, a saved drain bursts turquoise, and with more than one player, the rings blink once for each player up to
/// the one who's up as their turn starts. Belongs in the team template, as the mode's color is the team's.
#[derive(Clone)]
pub struct SpeakerRingsSystem;

impl SpeakerRingsSystem {
  /// The rings in the running mode's color, or the multiball's, or dark with nothing running
  fn show_mode(&self, ctx: &SystemContext) {
    let speakers = LightQ::tag::<Speaker>();
    let running = {
      let modes = ctx.systems.expect::<ModeManager>();
      (modes.current_mode().is_some() || modes.current_multiball().is_some())
        .then(|| modes.illumination())
    };
    match running {
      Some(color) => ctx.declare_lights(&speakers, MODE_Z, dimmed(color, MODE_BRIGHTNESS)),
      None => ctx.undeclare_lights(&speakers, MODE_Z),
    }
  }

  fn player_up(&self, turn: &TurnStarting, ctx: &SystemContext) {
    if turn.reason != TurnStartReason::Ordered || ctx.states.get::<GameSession>().player_count() < 2 {
      return;
    }
    ctx.play_scene(&player_up_scene(turn.player + 1));
  }
}

impl System for SpeakerRingsSystem {
  fn description() -> Option<&'static str> {
    Some("The speaker rings: the running mode's color, drains, saves and the player up")
  }

  fn on_spawn(&mut self, ctx: &SystemContext) {
    self.show_mode(ctx);
  }

  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if event.is::<ModeSlotsChanged>() {
      self.show_mode(ctx);
    } else if let Some(started) = event.downcast_ref::<RoutineStarted<TurnStarting>>() {
      self.player_up(&started.routine, ctx);
    } else if let Some(done) = event.downcast_ref::<RoutineCompleted<BallDraining>>()
      && done.completion == RoutineCompletion::AllSteps
      && done.routine.in_play == 0
    {
      play_on_rings(|ring| completing_scene!("speakers/drain.scene", ring), ctx);
    } else if event.is::<BallSaved>() {
      ctx.play_scene(&completing_scene!("speakers/save.scene"));
    }
  }
}

/// `color` at `brightness`, from 0 to 1
fn dimmed(color: Rgba<u8>, brightness: f32) -> Rgba<u8> {
  let [red, green, blue, alpha] = color.0;
  let dim = |channel: u8| (channel as f32 * brightness).round() as u8;
  Rgba([dim(red), dim(green), dim(blue), alpha])
}

/// The rings blinking `blinks` times
fn player_up_scene(blinks: u8) -> PlayableScene<Completes> {
  let mut scene = crate::led_scenes::load!("speakers/player_up.scene").expect("speakers/player_up.scene");
  if let Some(timing) = scene.timing.as_mut() {
    timing.cycle = Cycle::Times(blinks.max(1) as u32);
  }
  PlayableScene::completing(scene).expect("speakers/player_up.scene completes")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_scenes_load() {
    for ring in rings() {
      scene!("speakers/countdown.scene", ring.clone());
      completing_scene!("speakers/drain.scene", ring);
    }
    completing_scene!("speakers/save.scene");
    for player in 1..=4 {
      player_up_scene(player);
    }
  }

  #[test]
  fn the_player_up_blinks_once_for_each_player() {
    let scene = player_up_scene(3);
    let timing = scene.scene().timing.unwrap();
    assert_eq!(timing.cycle, Cycle::Times(3));
  }

  #[test]
  fn the_mode_color_is_dimmed_by_half() {
    assert_eq!(
      dimmed(Rgba([200, 100, 0, 255]), MODE_BRIGHTNESS),
      Rgba([100, 50, 0, 255])
    );
  }
}
