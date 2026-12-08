use frontbox_core::prelude::*;
use frontbox_lighting::prelude::*;
use frontbox_pinball::{ScoopBallEntered, ScoopEjected, tags};
use frontbox_sound::SoundSystemExt;
use rand::prelude::IndexedRandom;

use crate::hardware::lower_scoop::{self, Lower};
use crate::hardware::main_shot::{MainShot, MainShotHit};
use crate::hardware::vspinner;
use crate::leaderboards;
use crate::systems::game::mini_wizards::MiniWizardRun;
use crate::systems::game::{Mode, ModeManager, RootLashed, points};
use crate::systems::{Callout, SayExt, sounds};

/// Over everything on the playfield, so it all goes dark
const DARK_Z: i8 = 40;

/// What the dark leaves lit: the roots and the lit shots
const LIT_Z: i8 = 41;

/// Dark shots at which the Steward starts to break up
const STEWARD_FRAGMENTS: u8 = 3;

/// The geothermal plant, gate 2 (design/city/caldera-generator.md), 2-ball. The playfield goes dark but for the roots and the lit shots,
/// and each lit shot hit goes dark too. Once they're all dark the left scoop is the super jackpot, which completes it.
///
/// The time from the start to the super jackpot is Fastest Caldera Generator, counting only the time it was running.
pub struct CalderaGeneratorMode {
  wizard: MiniWizardRun,
  /// By shot, in [`MainShot::ALL`] order
  dark: [bool; 6],
  /// The lit shots, or the scoop once they're all dark
  lit_scene: Option<ScenePlayer>,
  /// The dark is down, which it is from the ball leaving the scoop to the end of the run
  darkened: bool,
  elapsed: Duration,
}

impl CalderaGeneratorMode {
  pub fn new() -> Self {
    Self {
      wizard: MiniWizardRun::new(Mode::CalderaGenerator, MainShot::ALL.len() as u8 + 1),
      dark: [false; 6],
      lit_scene: None,
      darkened: false,
      elapsed: Duration::ZERO,
    }
  }

  fn lit_scene(leds: LightQ) -> PlayableScene {
    scene!("caldera_generator/lit.scene", leds).variable("color", Rgba::white())
  }

  fn lit_shots(&self) -> Vec<MainShot> {
    MainShot::ALL
      .into_iter()
      .filter(|shot| !self.dark[*shot as usize])
      .collect()
  }

  fn super_jackpot_lit(&self) -> bool {
    self.lit_shots().is_empty()
  }

  fn on_shot_hit(&mut self, shot: MainShot, ctx: &SystemContext) {
    if !self.dark[shot as usize] {
      self.darken(shot, ctx);
    }
  }

  fn darken(&mut self, shot: MainShot, ctx: &SystemContext) {
    self.dark[shot as usize] = true;
    let dark = self.dark.iter().filter(|dark| **dark).count() as u8;
    log::info!("CalderaGenerator: {shot:?} dark, {dark} of 6");
    self.wizard.score(points::CALDERA_HIT, ctx);
    self.wizard.progress(dark);
    ctx.play_sfx(sounds::rnd_latch());
    if dark == STEWARD_FRAGMENTS {
      ctx.say(Callout::System67Invalid);
    }
    if self.super_jackpot_lit() {
      ctx.play_sfx(sounds::ARP_HIT1);
    }
    self.render(ctx);
  }

  fn super_jackpot(&mut self, ctx: &SystemContext) {
    log::info!(
      "CalderaGenerator: super jackpot, Fastest Caldera Generator {:?}",
      self.elapsed
    );
    leaderboards::submit(&leaderboards::FASTEST_CALDERA, self.elapsed, ctx);
    self.wizard.score(points::CALDERA_SUPER_JACKPOT, ctx);
    self.lift_dark(ctx);
    self.wizard.complete(
      completing_scene!("startable/hit.scene").variable("color", Rgba::white()),
      ctx,
    );
  }

  fn render(&mut self, ctx: &SystemContext) {
    ctx.declare_lights(&LightQ::tag::<tags::Playfield>(), DARK_Z, Rgba::black());
    ctx.declare_lights(&roots(), LIT_Z, Rgba::green().mix_with(Rgba::black(), 0.6));

    if let Some(mut scene) = self.lit_scene.take() {
      scene.stop(ctx);
    }
    let leds = if self.super_jackpot_lit() {
      lower_scoop::BOLTS_Q.clone()
    } else {
      let qs: Vec<&LightQ> = self
        .lit_shots()
        .into_iter()
        .map(|shot| shot.hex_center())
        .collect();
      LightQ::any(qs)
    };
    self.lit_scene = Some(ScenePlayer::started(Self::lit_scene(leds), ctx));
    self.darkened = true;
  }

  fn lift_dark(&mut self, ctx: &SystemContext) {
    if let Some(mut scene) = self.lit_scene.take() {
      scene.stop(ctx);
    }
    ctx.undeclare_lights(&LightQ::tag::<tags::Playfield>(), DARK_Z);
    ctx.undeclare_lights(&roots(), LIT_Z);
    self.darkened = false;
  }
}

impl System for CalderaGeneratorMode {
  fn is_active(&self, ctx: &SystemContext) -> bool {
    ctx.systems.expect::<ModeManager>().current_mode() == Some(Mode::CalderaGenerator)
  }

  fn on_spawn(&mut self, ctx: &SystemContext) {
    self.wizard.begin(ctx);
  }

  /// A resume keeps the dark shots and the time so far
  fn on_reactivate(&mut self, ctx: &SystemContext) {
    ctx.activate_light_declarations();
    self.wizard.begin(ctx);
  }

  fn on_deactivate(&mut self, ctx: &SystemContext) {
    self.lift_dark(ctx);
    self.wizard.interrupt(ctx);
    ctx.deactivate_light_declarations();
  }

  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    self.wizard.on_event(event, ctx);

    if event.is::<ScoopEjected<Lower>>() && !self.darkened {
      // the lights go out as the ball leaves the scoop
      self.render(ctx);
    } else if let Some(hit) = event.downcast_ref::<MainShotHit>() {
      self.on_shot_hit(hit.shot, ctx);
    } else if let Some(lash) = event.downcast_ref::<RootLashed>() {
      for _ in 0..lash.hits {
        if let Some(shot) = self.lit_shots().choose(&mut rand::rng()).copied() {
          self.darken(shot, ctx);
        }
      }
    } else if event.is::<ScoopBallEntered<Lower>>() && self.super_jackpot_lit() {
      self.super_jackpot(ctx);
    }
  }

  fn on_tick(&mut self, delta: Duration, ctx: &SystemContext) {
    if self.wizard.apply(ctx) {
      return;
    }

    if self.darkened {
      self.elapsed += delta;
    }
  }
}

/// The roots around the vertical spinner, with the pop rays running into them
fn roots() -> LightQ {
  LightQ::Or(vec![
    vspinner::LEDS.q(),
    vspinner::left_ray::Q.clone(),
    vspinner::upper_right_ray::Q.clone(),
    vspinner::lower_right_ray::Q.clone(),
  ])
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_scenes_load() {
    CalderaGeneratorMode::lit_scene(lower_scoop::BOLTS_Q.clone());
  }

  #[test]
  fn the_scoop_is_lit_once_every_shot_is_dark() {
    let mut mode = CalderaGeneratorMode::new();
    mode.dark = [true, true, true, true, true, false];
    assert!(!mode.super_jackpot_lit());
    mode.dark[5] = true;
    assert!(mode.super_jackpot_lit());
  }
}
