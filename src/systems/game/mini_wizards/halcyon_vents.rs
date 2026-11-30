use frontbox_core::prelude::*;
use frontbox_gfx::scene::Value;
use frontbox_lighting::prelude::*;
use frontbox_sound::SoundSystemExt;

use crate::hardware::main_shot::{MainShot, MainShotHit};
use crate::hardware::pop_cluster::{self, PopBumper};
use crate::systems::dmd::{set_flavor_art_variable, show_flavor_art};
use crate::systems::game::mini_wizards::MiniWizardRun;
use crate::systems::game::{Mode, ModeManager, RootLashed, flash_scene, glow_scene, points};
use crate::systems::sounds;

const FAN_ART: &str = "dmd/flavor/halcyon_vents.scene";

/// The orbits, any of which starts the fan again
const ORBITS: [MainShot; 3] = [
  MainShot::LeftOrbit,
  MainShot::CenterOrbit,
  MainShot::RightOrbit,
];

/// Degrees a second the fan turns at, before any blade is broken
const SPIN_SPEED: f32 = 200.0;

/// How much faster the fan turns for each blade broken
const SPEED_PER_BLADE: f32 = 0.3;

/// Seconds for the fan's speed to close most of the way on where it's going: up to speed, or down to a stop
const SPEED_CHANGE: f32 = 0.45;

/// Below this many degrees a second a stopping fan has stopped
const STOPPED_SPEED: f32 = 2.0;

/// The air plant, in tier 3 (design/city/halcyon-vents.md). A fan turns over the playfield, around the pop cluster, a
/// blade for each pop. A lit pop, or its target, breaks its blade and jams the fan, which slows to a stop. An orbit
/// then starts it again, faster, and the next blade can be broken. Breaking every blade completes it.
///
/// It starts on one ball, and the second comes in when one blade is left.
pub struct HalcyonVentsMode {
  wizard: MiniWizardRun,
  /// By pop, in [`PopBumper::ALL`] order
  broken: [bool; 3],
  fan: Fan,
  /// Degrees the fan has turned, from its first blade pointing up
  angle: f32,
  /// Degrees a second
  speed: f32,
  fan_scene: ScenePlayer,
  /// On the arrows of the pops whose blades are whole, while the fan turns
  pops_scene: ScenePlayer,
  /// On the orbits, while the fan is stopped
  orbits_scene: ScenePlayer,
}

impl HalcyonVentsMode {
  pub fn new() -> Self {
    Self {
      wizard: MiniWizardRun::new(Mode::HalcyonVents, PopBumper::ALL.len() as u8)
        .second_ball_later(),
      broken: [false; 3],
      fan: Fan::Turning,
      angle: 0.0,
      speed: 0.0,
      fan_scene: ScenePlayer::new(Self::fan_scene()),
      pops_scene: ScenePlayer::new(Self::pops_scene(&[false; 3])),
      orbits_scene: ScenePlayer::new(Self::orbits_scene()),
    }
  }

  fn fan_scene() -> PlayableScene {
    scene!("halcyon_vents/fan.scene").variable("color", Mode::HalcyonVents.color())
  }

  /// The arrows of the pops whose blades aren't `broken`
  fn pops_scene(broken: &[bool; 3]) -> PlayableScene {
    let arrows: Vec<LightQ> = PopBumper::ALL
      .iter()
      .zip(broken)
      .filter(|(_, broken)| !**broken)
      .map(|(pop, _)| Self::arrows(pop))
      .collect();
    glow_scene(
      &LightQ::any(arrows.iter().collect()),
      Mode::HalcyonVents.color(),
    )
  }

  /// The pop's two arrows, on the pop and its target
  fn arrows(pop: &PopBumper) -> LightQ {
    LightQ::any(vec![
      &pop_cluster::led_for_pop(pop).q(),
      &pop_cluster::target_led_for_pop(pop).q(),
    ])
  }

  fn orbits_scene() -> PlayableScene {
    let centers: Vec<&LightQ> = ORBITS.iter().map(|shot| shot.hex_center()).collect();
    glow_scene(&LightQ::any(centers), Mode::HalcyonVents.color())
  }

  fn broken_count(&self) -> u8 {
    self.broken.iter().filter(|broken| **broken).count() as u8
  }

  /// The speed the fan turns at, for the blades broken
  fn full_speed(&self) -> f32 {
    SPIN_SPEED * (1.0 + SPEED_PER_BLADE * self.broken_count() as f32)
  }

  /// Breaks the blade of `pop`, which jams the fan, if the fan is turning and the blade is whole
  fn break_blade(&mut self, pop: PopBumper, ctx: &SystemContext) {
    let Some(index) = PopBumper::ALL.iter().position(|each| *each == pop) else {
      return;
    };
    if self.fan != Fan::Turning || self.broken[index] {
      return;
    }
    self.broken[index] = true;
    let broken = self.broken_count();
    log::info!("HalcyonVents: {pop:?} blade broken ({broken} of 3)");
    self
      .wizard
      .score(points::HALCYON_BLADE * broken as u64, ctx);
    self.wizard.progress(broken);
    ctx.play_sfx(sounds::METAL_HIT);
    ctx.play_scene(&flash_scene(&Self::arrows(&pop), Rgba::white()));
    self.fan = Fan::Jammed;
    self
      .pops_scene
      .replace_scene(Self::pops_scene(&self.broken), ctx);

    if broken as usize == PopBumper::ALL.len() {
      self.orbits_scene.stop(ctx);
      self.wizard.complete(
        completing_scene!("startable/hit.scene").variable("color", Rgba::green()),
        ctx,
      );
      return;
    }
    if broken as usize == PopBumper::ALL.len() - 1 {
      log::info!("HalcyonVents: one blade left, second ball");
      self.wizard.add_second_ball(ctx);
    }
  }

  /// Starts the jammed fan turning again
  fn restart(&mut self, shot: Option<MainShot>, ctx: &SystemContext) {
    if self.fan != Fan::Jammed {
      return;
    }
    log::info!("HalcyonVents: fan restarted");
    self.fan = Fan::Turning;
    self.wizard.score(points::mode_hit(Mode::HalcyonVents), ctx);
    ctx.play_sfx(sounds::rnd_wind_gust());
    if let Some(shot) = shot {
      ctx.play_scene(&flash_scene(shot.hex_ring(), Mode::HalcyonVents.color()));
    }
  }

  /// A Root Lash does what the next shot would: breaks a blade while the fan turns, or starts it while it's jammed
  fn on_lash(&mut self, ctx: &SystemContext) {
    match self.fan {
      Fan::Turning => {
        let whole = PopBumper::ALL
          .iter()
          .zip(self.broken)
          .find(|(_, broken)| !broken)
          .map(|(pop, _)| *pop);
        if let Some(pop) = whole {
          self.break_blade(pop, ctx);
        }
      }
      Fan::Jammed => self.restart(None, ctx),
    }
  }

  /// Turns the fan by `delta`, its speed moving toward full speed, or toward a stop while it's jammed
  fn turn(&mut self, delta: Duration) {
    let target = match self.fan {
      Fan::Turning => self.full_speed(),
      Fan::Jammed => 0.0,
    };
    let seconds = delta.as_secs_f32();
    self.speed += (target - self.speed) * (seconds / SPEED_CHANGE).min(1.0);
    if self.fan == Fan::Jammed && self.speed < STOPPED_SPEED {
      self.speed = 0.0;
    }
    self.angle = (self.angle + self.speed * seconds) % 360.0;
  }

  fn blade_angle(&self, index: usize) -> f32 {
    self.angle + index as f32 * 360.0 / PopBumper::ALL.len() as f32
  }

  /// Where each blade has turned to, and whether it's whole or broken, for the fan's scenes
  fn blade_variables(&self) -> Vec<(String, Value)> {
    (0..PopBumper::ALL.len())
      .flat_map(|index| {
        let name = format!("blade_{}", index + 1);
        [
          (name.clone(), self.blade_angle(index).into()),
          (format!("{name}_visible"), (!self.broken[index]).into()),
          (format!("{name}_broken"), self.broken[index].into()),
        ]
      })
      .collect()
  }

  fn show_fan(&self, ctx: &SystemContext) {
    show_flavor_art(FAN_ART, self.blade_variables(), ctx);
  }

  /// The fan's blades where they've turned to, on the playfield and the flavor panel, and the shots lit for the fan
  fn render(&mut self, ctx: &SystemContext) {
    for (name, value) in self.blade_variables() {
      set_flavor_art_variable(&name, value.clone(), ctx);
      self.fan_scene.set_variable(name, value, ctx);
    }
    self.fan_scene.start(ctx);
    match self.fan {
      Fan::Turning => {
        self.pops_scene.start(ctx);
        self.orbits_scene.stop(ctx);
      }
      Fan::Jammed => {
        self.pops_scene.stop(ctx);
        self.orbits_scene.start(ctx);
      }
    }
  }
}

impl System for HalcyonVentsMode {
  fn is_active(&self, ctx: &SystemContext) -> bool {
    ctx.systems.expect::<ModeManager>().current_mode() == Some(Mode::HalcyonVents)
  }

  fn on_spawn(&mut self, ctx: &SystemContext) {
    self.wizard.begin(ctx);
    self.show_fan(ctx);
  }

  /// A resume keeps the broken blades, and with one left brings in the second ball
  fn on_reactivate(&mut self, ctx: &SystemContext) {
    ctx.activate_light_declarations();
    self.wizard.begin(ctx);
    self
      .pops_scene
      .replace_scene(Self::pops_scene(&self.broken), ctx);
    self.show_fan(ctx);
    if self.broken_count() as usize == PopBumper::ALL.len() - 1 {
      self.wizard.add_second_ball(ctx);
    }
  }

  fn on_deactivate(&mut self, ctx: &SystemContext) {
    self.wizard.interrupt(ctx);
    ctx.deactivate_light_declarations();
  }

  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    self.wizard.on_event(event, ctx);

    if let Some(closed) = event.downcast_ref::<SwitchClosed>() {
      let pop = pop_cluster::match_switch(&closed.switch)
        .or_else(|| pop_cluster::match_target_switch(&closed.switch));
      if let Some(pop) = pop {
        self.break_blade(pop, ctx);
      }
    } else if event.is::<RootLashed>() {
      self.on_lash(ctx);
    } else if let Some(hit) = event.downcast_ref::<MainShotHit>()
      && ORBITS.contains(&hit.shot)
    {
      self.restart(Some(hit.shot), ctx);
    }
  }

  fn on_tick(&mut self, delta: Duration, ctx: &SystemContext) {
    if self.wizard.apply(ctx) {
      return;
    }

    self.turn(delta);
    self.render(ctx);
  }
}

/// Whether the fan is turning, or jammed by a broken blade until an orbit starts it again
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fan {
  Turning,
  Jammed,
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_scenes_load() {
    HalcyonVentsMode::fan_scene();
    HalcyonVentsMode::pops_scene(&[true, false, false]);
    HalcyonVentsMode::orbits_scene();
  }

  #[test]
  fn a_jammed_fan_slows_to_a_stop() {
    let mut mode = HalcyonVentsMode::new();
    mode.speed = mode.full_speed();
    mode.fan = Fan::Jammed;
    for _ in 0..200 {
      mode.turn(Duration::from_millis(16));
    }
    assert_eq!(mode.speed, 0.0);
  }

  #[test]
  fn the_fan_turns_faster_for_each_broken_blade() {
    let mut mode = HalcyonVentsMode::new();
    let whole = mode.full_speed();
    mode.broken[0] = true;
    assert!(mode.full_speed() > whole);
  }

  #[test]
  fn a_broken_blade_is_hidden_and_its_stub_shown() {
    let mut mode = HalcyonVentsMode::new();
    mode.broken[1] = true;
    let variables = mode.blade_variables();
    let value = |name: &str| {
      variables
        .iter()
        .find(|(each, _)| each == name)
        .map(|(_, value)| value.clone())
    };
    assert_eq!(value("blade_1_visible"), Some(Value::Bool(true)));
    assert_eq!(value("blade_2_visible"), Some(Value::Bool(false)));
    assert_eq!(value("blade_2_broken"), Some(Value::Bool(true)));
  }
}
