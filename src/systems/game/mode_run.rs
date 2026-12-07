use frontbox_core::prelude::*;
use frontbox_lighting::prelude::*;
use frontbox_pinball::{BallSaveExt, ScoopEjected, ScoopSystem, ScoreExt};
use frontbox_scene::Images;
use frontbox_sound::{CalloutCompleted, MusicSystemExt, SoundSystemExt};

use crate::hardware::lower_scoop::Lower;
use crate::systems::dmd::{ANNOUNCEMENT_DMD_LAYER, completing_dmd_scene};
use crate::systems::game::{Mode, ModeManager, points};
use crate::systems::{SayExt, sounds};

/// The ball save a mode starts with, as the scoop eject is a common drain
const START_BALL_SAVE: Duration = Duration::from_secs(8);

/// The parts every mode shares, from the phases in DESIGN.md: the start, the intensity stages and the completion. Each
/// mode's system owns one and passes it what it needs to.
///
/// A mode is started by [`ModeManager::start_mode`], which spawns its system. When the turn ends the slot empties and
/// the system goes inactive, keeping its progress, and with it its timers and scenes, which don't tick while it's
/// inactive. Resuming makes it active again. So a mode's lifecycle comes down to:
///
/// - `on_spawn` and `on_reactivate`: [`ModeRun::begin`]
/// - `on_deactivate`: [`ModeRun::interrupt`]
/// - `on_tick`: [`ModeRun::apply`], and nothing else while it says the mode is starting
/// - `on_event`: [`ModeRun::on_event`]
#[derive(Clone)]
pub struct ModeRun {
  mode: Mode,
  /// Hits to the end of the mode
  required: u8,
  /// The highest intensity stage reached
  stage: u8,
  /// The intro, while it's playing with the ball held in the scoop
  intro: Option<ScenePlayer>,
  /// The mode's DMD intro, for one that has it, playing alongside `intro`
  dmd_intro: Option<ScenePlayer<Completes>>,
  /// The start line the intro is still waiting on, by key
  intro_line: Option<&'static str>,
  /// The ball was let go and hasn't left the scoop yet
  awaiting_eject: bool,
}

impl ModeRun {
  pub fn new(mode: Mode, required: u8) -> Self {
    Self {
      mode,
      required,
      stage: 0,
      intro: None,
      dmd_intro: None,
      intro_line: None,
      awaiting_eject: false,
    }
  }

  /// The start phase: the ball waits in the scoop through the intro and the Steward's announcement. A district the
  /// Sentinels give back skips it, picking up in play where it left off.
  pub fn begin(&mut self, ctx: &SystemContext) {
    // held by the mode's system, so it goes quiet while the mode's inactive and is dropped once it's completed
    if let Some(track) = self.mode.music() {
      ctx.request_music(track, self.mode.music_priority());
    }
    if ctx
      .systems
      .expect::<ModeManager>()
      .take_returning(self.mode)
    {
      log::info!("ModeRun: {:?} picks up again in play", self.mode);
      return;
    }
    log::info!("ModeRun: {:?} begins", self.mode);
    ctx
      .systems
      .expect::<ScoopSystem<Lower>>()
      .hold(ctx.id(), ctx.into());
    if let Some(sound) = self.mode.start_sound() {
      ctx.play_sfx(sound);
    }
    for line in self.mode.start_lines() {
      ctx.say(*line);
    }
    self.intro_line = self.mode.start_lines().last().map(|line| line.key());
    let mut intro =
      ScenePlayer::new(scene!("startable/hit.scene").variable("color", self.mode.color()));
    intro.start(ctx);
    if let Some(mut previous) = self.intro.replace(intro) {
      previous.stop(ctx);
    }
    let dmd_intro = self
      .mode
      .intro()
      .filter(|intro| {
        intro.plate_names().iter().any(|plate| ctx.resources.find::<Images>(plate).is_ok())
      })
      .and_then(|intro| completing_dmd_scene(&ctx.resources, &intro.scene, ANNOUNCEMENT_DMD_LAYER))
      .map(|scene| ScenePlayer::started(scene, ctx));
    if let Some(mut previous) = std::mem::replace(&mut self.dmd_intro, dmd_intro) {
      previous.stop(ctx);
    }
  }

  /// Plays the intro until it, the DMD intro and the start lines are all done, then lets the ball go. Returns whether
  /// the mode is still starting.
  pub fn apply(&mut self, ctx: &SystemContext) -> bool {
    let Some(intro) = self.intro.as_mut() else {
      return false;
    };
    let dmd_complete = self
      .dmd_intro
      .as_ref()
      .is_none_or(|dmd_intro| dmd_intro.is_complete(ctx));
    if intro.is_complete(ctx) && dmd_complete && self.intro_line.is_none() {
      intro.stop(ctx);
      self.intro = None;
      self.stop_dmd_intro(ctx);
      self.awaiting_eject = true;
      self.release_ball(ctx);
      return false;
    }
    true
  }

  /// The intro is playing or the ball hasn't left the scoop yet. False once the mode is in play, including right after
  /// [`ModeRun::begin`] for a district picking up again in play.
  pub fn is_starting(&self) -> bool {
    self.intro.is_some() || self.awaiting_eject
  }

  pub fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if self.awaiting_eject && event.is::<ScoopEjected<Lower>>() {
      self.awaiting_eject = false;
      ctx.request_ball_save(START_BALL_SAVE);
    } else if let Some(line) = event.downcast_ref::<CalloutCompleted>() {
      self.line_completed(line.key);
    }
  }

  fn stop_dmd_intro(&mut self, ctx: &SystemContext) {
    if let Some(mut dmd_intro) = self.dmd_intro.take() {
      dmd_intro.stop(ctx);
    }
  }

  fn line_completed(&mut self, key: &'static str) {
    if self.intro_line == Some(key) {
      self.intro_line = None;
    }
  }

  /// The mode has stopped running part way through, e.g. the turn ended during the intro
  pub fn interrupt(&mut self, ctx: &SystemContext) {
    if let Some(mut intro) = self.intro.take() {
      intro.stop(ctx);
      self.release_ball(ctx);
    }
    self.stop_dmd_intro(ctx);
    self.intro_line = None;
    self.awaiting_eject = false;
  }

  /// Report how many of the mode's hits are done. Returns the intensity stage, of 25, 50 or 75 percent, if this
  /// reached a new one.
  pub fn progress(&mut self, done: u8) -> Option<u8> {
    let percent = done as u32 * 100 / self.required.max(1) as u32;
    let stage = [75, 50, 25]
      .into_iter()
      .find(|stage| percent >= *stage as u32)?;
    (stage > self.stage).then(|| {
      self.stage = stage;
      stage
    })
  }

  /// Start the intensity stages over, for a mode whose progress can go back
  pub fn reset_progress(&mut self) {
    self.stage = 0;
  }

  /// Score a shot in the mode at its step's value, `times` over for a burst or a Root Lash
  pub fn score_hit(&self, times: u8, ctx: &SystemContext) {
    self.score_hit_percent(times, 100, ctx);
  }

  /// [`ModeRun::score_hit`] at `percent` of the step's value, for a shot worth more or less than usual
  pub fn score_hit_percent(&self, times: u8, percent: u64, ctx: &SystemContext) {
    ctx.add_points(points::mode_hit(self.mode) * times as u64 * percent / 100);
  }

  /// The completion phase: the mode ends here, and the takeover plays on without it, so a drain during `scene` can't
  /// take the completion back. It's worth its step's completion value.
  pub fn complete(&self, scene: PlayableScene<Completes>, ctx: &SystemContext) {
    ctx.add_points(points::mode_completion(self.mode));
    ctx.play_sfx(sounds::city_hit(1.0));
    for line in self.mode.completion_lines() {
      ctx.say(*line);
    }
    ctx.play_scene(&scene);
    ctx
      .systems
      .expect::<ModeManager>()
      .complete(self.mode, ctx.into());
    // a city mode can only be completed once per game
    ctx.systems.despawn_self();
  }

  fn release_ball(&self, ctx: &SystemContext) {
    ctx
      .systems
      .expect::<ScoopSystem<Lower>>()
      .release(ctx.id(), ctx.into());
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn only_the_last_start_line_ends_the_wait() {
    let mut run = ModeRun::new(Mode::NimbusPromenade, 8);
    let lines = Mode::NimbusPromenade.start_lines();
    run.intro_line = lines.last().map(|line| line.key());

    run.line_completed(lines[0].key());
    assert!(run.intro_line.is_some());

    run.line_completed(lines[1].key());
    assert!(run.intro_line.is_none());
  }

  #[test]
  fn each_stage_is_reported_once_as_it_is_reached() {
    let mut run = ModeRun::new(Mode::SolariumAtrium, 8);
    let stages: Vec<_> = (1..=8).map(|done| run.progress(done)).collect();
    assert_eq!(
      stages,
      vec![None, Some(25), None, Some(50), None, Some(75), None, None]
    );
  }

  #[test]
  fn a_jump_reports_the_stage_it_lands_on() {
    let mut run = ModeRun::new(Mode::MeridianBasins, 6);
    assert_eq!(run.progress(5), Some(75));
    assert_eq!(run.progress(6), None);
  }

  #[test]
  fn progress_can_go_back_and_be_reached_again_after_a_reset() {
    let mut run = ModeRun::new(Mode::HydroCore, 4);
    assert_eq!(run.progress(2), Some(50));
    assert_eq!(run.progress(1), None);
    assert_eq!(run.progress(2), None);
    run.reset_progress();
    assert_eq!(run.progress(1), Some(25));
    assert_eq!(run.progress(2), Some(50));
  }
}
