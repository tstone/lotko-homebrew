use std::sync::LazyLock;

use frontbox_core::prelude::*;
use frontbox_pinball::ShotSystem;
use frontbox_pinball::tags::*;
use frontbox_sound::SoundSystemExt;

use crate::hardware::colors;
use crate::hardware::more_tags::*;
use crate::hardware::planes;

pub const NAME: &'static str = "center_orbit";

hardware_defs! {
  pub SWITCH: SwitchDefinition = SwitchDefinition::new(NAME)
    .tag(Lane)
    .tag(Playfield)
    .location(Vec3::new(11.843, 3.715, 0.0).relative_to(&planes::PLAYFIELD));

  pub SPINNER_OPTO: SwitchDefinition = SwitchDefinition::new("center_spinner")
    .inverted()
    .debounce_close(Duration::from_millis(10))
    .tag(Spinner)
    .tag(Playfield)
    .location(Vec3::new(11.4, 5.354, 0.0).relative_to(&planes::PLAYFIELD));

  pub SPINNER_LED: LedDefinition = LedDefinition::single("center_spinner")
    .correction(&colors::FAST_SINGLES)
    .tag(Circle)
    .tag(Insert)
    .tag(Playfield)
    .location(Vec3::new(12.69, 5.652, 0.0).relative_to(&planes::PLAYFIELD));

  pub HEX_LEDS: LedDefinition = LedDefinition::multi(NAME).correction(&colors::PCB_LEDS)
    .locations(LedLayout::ring(6, Vec3::new(11.772, 10.203, 0.0), 0.5, 40.0f32.to_radians(), LedLayoutDirection::Clockwise).relative_to(&planes::PLAYFIELD))
    .locations([Vec3::new(11.772, 10.203, 0.0).relative_to(&planes::PLAYFIELD)])
    .tag(Playfield)
    .tag(Insert)
    .tag(Hex)
    .tag(Lane);
}

pub static HEX_CENTER_LED: LazyLock<LightQ> = LazyLock::new(|| HEX_LEDS.child(6).unwrap().q());

pub static HEX_LINE_LEDS: LazyLock<LightQ> = LazyLock::new(|| {
  LightQ::names(vec![
    HEX_LEDS.child(5).unwrap().name(),
    HEX_LEDS.child(6).unwrap().name(),
    HEX_LEDS.child(2).unwrap().name(),
  ])
});

pub static HEX_CIRCLE_LEDS: LazyLock<LightQ> = LazyLock::new(|| {
  LightQ::names(vec![
    HEX_LEDS.child(2).unwrap().name(),
    HEX_LEDS.child(1).unwrap().name(),
    HEX_LEDS.child(0).unwrap().name(),
    HEX_LEDS.child(5).unwrap().name(),
    HEX_LEDS.child(4).unwrap().name(),
    HEX_LEDS.child(3).unwrap().name(),
  ])
});

pub const CENTER_SPINNER_CLANG: &'static str = "center_spinner_clang";

/// Names the center orbit, for `ShotSystem<CenterOrbit>` and its events
pub struct CenterOrbit;

pub fn system() -> ShotSystem<CenterOrbit> {
  ShotSystem::new(SWITCH.name)
}

/// Plays the spinner's sound and emits `CenterSpinnerHit` on each spin
pub struct CenterSpinnerSystem;

impl System for CenterSpinnerSystem {
  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if let Some(event) = event.downcast_ref::<SwitchClosed>()
      && event.switch.name == SPINNER_OPTO.name
    {
      ctx.play_sfx(CENTER_SPINNER_CLANG);
      ctx.emit(CenterSpinnerHit);
    }
  }
}

#[derive(serde::Serialize, Event)]
pub struct CenterSpinnerHit;
