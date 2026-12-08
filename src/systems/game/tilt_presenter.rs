use frontbox_core::prelude::*;
use frontbox_lighting::prelude::*;
use frontbox_gfx::prelude::Cycle;
use frontbox_pinball::{GameEnding, PlayerTilted, TiltWarned, TurnStarting, tags};
use frontbox_scene::{Completes, PlayableScene, ScenePlayer};
use frontbox_sound::SoundSystemExt;

use crate::systems::dmd::{ANNOUNCEMENT_DMD_LAYER, DmdScreen};
use crate::systems::{Callout, SayExt, sounds};

/// How long a tilt warning is shown
const WARNING_DURATION: Duration = Duration::from_millis(1500);
/// The playfield and speaker rings pulse red this many times for a warning
const WARNING_PULSES: u32 = 2;
/// And this many for the last warning
const LAST_WARNING_PULSES: u32 = 3;

/// Shows tilt warnings and tilts (DESIGN.md, Presentation). A warning pulses the playfield and the speaker rings red,
/// sounds an alarm, has the Steward say "Warning", and shows WARNING on the DMD. A tilt puts every playfield light out and shows TILT until the next turn starts or the game ends.
///
/// At the root, as it outlives the tilted turn: the playfield stays dark while the balls drain.
pub struct TiltPresenter {
  warning_scene: Option<ScenePlayer<Completes>>,
  warning_timer: Option<u64>,
  tilted: bool,
  screen: DmdScreen,
}

impl TiltPresenter {
  pub fn new() -> Self {
    Self {
      warning_scene: None,
      warning_timer: None,
      tilted: false,
      screen: DmdScreen::new("dmd/announcement.scene", ANNOUNCEMENT_DMD_LAYER),
    }
  }

  fn warned(&mut self, remaining: u8, ctx: &SystemContext) {
    let pulses = if remaining == 0 { LAST_WARNING_PULSES } else { WARNING_PULSES };
    let scene = ScenePlayer::started(warning_scene(pulses), ctx);
    if let Some(mut previous) = self.warning_scene.replace(scene) {
      previous.stop(ctx);
    }
    ctx.play_sfx(sounds::ERROR1);
    ctx.say(Callout::Warning);
    let label = match remaining {
      0 => "LAST WARNING".to_string(),
      _ => "WARNING".to_string(),
    };
    self.show(label, ctx);
    if let Some(timer) = self.warning_timer.take() {
      ctx.timers.cancel(timer);
    }
    self.warning_timer = Some(ctx.timers.start(WarningShown, WARNING_DURATION.once()));
  }

  fn tilted(&mut self, ctx: &SystemContext) {
    self.tilted = true;
    if let Some(timer) = self.warning_timer.take() {
      ctx.timers.cancel(timer);
    }
    ctx.declare_lights(&LightQ::tag::<tags::Playfield>(), 50, Rgba::black());
    self.show("TILT".to_string(), ctx);
    ctx.say(Callout::ThankYouForCooperation);
  }

  /// The tilt is over: the next turn starts, or the game ends
  fn clear(&mut self, ctx: &SystemContext) {
    if self.tilted {
      self.tilted = false;
      ctx.undeclare_lights(&LightQ::tag::<tags::Playfield>(), 50);
      self.remove_screen(ctx);
    }
  }

  fn show(&mut self, label: String, ctx: &SystemContext) {
    self
      .screen
      .show([("text", label.into()), ("color", Rgba::red().into())], ctx);
  }

  fn remove_screen(&mut self, ctx: &SystemContext) {
    self.screen.clear(ctx);
  }
}

impl System for TiltPresenter {
  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if let Some(TiltWarned { remaining }) = event.downcast_ref::<TiltWarned>() {
      self.warned(*remaining, ctx);
    } else if event.is::<PlayerTilted>() {
      self.tilted(ctx);
    } else if event.is::<WarningShown>() {
      self.warning_timer = None;
      if !self.tilted {
        self.remove_screen(ctx);
      }
    } else if event.is::<RoutineStarted<TurnStarting>>() || event.is::<RoutineStarted<GameEnding>>()
    {
      self.clear(ctx);
    }
  }
}

/// The warning's red pulses, `pulses` times
fn warning_scene(pulses: u32) -> PlayableScene<Completes> {
  let mut scene = crate::led_scenes::load!("tilt_warning.scene").expect("tilt_warning.scene");
  if let Some(timing) = scene.timing.as_mut() {
    timing.cycle = Cycle::Times(pulses);
  }
  PlayableScene::completing(scene).expect("tilt_warning.scene completes")
}

#[derive(serde::Serialize, Event)]
struct WarningShown;

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_warning_scene_loads() {
    warning_scene(LAST_WARNING_PULSES);
  }
}
