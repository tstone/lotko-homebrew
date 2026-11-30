use std::sync::LazyLock;

use frontbox_core::prelude::*;
use frontbox_pinball::tags::*;

use crate::hardware::center_orbit::CenterOrbitHit;
use crate::hardware::colors;
use crate::hardware::left_orbit::State::*;
use crate::hardware::more_tags::*;
use crate::hardware::planes;

const NAME: &'static str = "l_orbit";

hardware_defs! {
  pub SWITCH: SwitchDefinition = SwitchDefinition::new(NAME)
    .debounce(Duration::from_millis(20))
    .tag(Playfield)
    .location(Vec3::new(1.486, 14.724, 1.0).relative_to(&planes::PLAYFIELD));

  pub UPPER_SWITCH: SwitchDefinition = SwitchDefinition::new("l_orbit_upper")
    .tag(Playfield)
    .location(Vec3::new(15.015, 3.959, 0.0).relative_to(&planes::PLAYFIELD));

  pub HEX_LEDS: LedDefinition = LedDefinition::multi(NAME).correction(&colors::PCB_LEDS)
    .locations(LedLayout::ring(6, Vec3::new(3.507, 25.016, 0.0), 0.5, 190.0f32.to_radians(), LedLayoutDirection::Clockwise).relative_to(&planes::PLAYFIELD))
    .locations([Vec3::new(3.507, 25.016, 0.0).relative_to(&planes::PLAYFIELD)])
    .tag(Playfield)
    .tag(Insert)
    .tag(Hex)
    .tag(Lane);
}

pub static HEX_CENTER_LED: LazyLock<LightQ> = LazyLock::new(|| HEX_LEDS.child(6).unwrap().q());

pub static HEX_LINE_LEDS: LazyLock<LightQ> = LazyLock::new(|| {
  LightQ::names(vec![
    HEX_LEDS.child(2).unwrap().name(),
    HEX_LEDS.child(6).unwrap().name(),
    HEX_LEDS.child(5).unwrap().name(),
  ])
});

pub static HEX_CIRCLE_LEDS: LazyLock<LightQ> = LazyLock::new(|| {
  LightQ::names(vec![
    HEX_LEDS.child(5).unwrap().name(),
    HEX_LEDS.child(4).unwrap().name(),
    HEX_LEDS.child(3).unwrap().name(),
    HEX_LEDS.child(2).unwrap().name(),
    HEX_LEDS.child(1).unwrap().name(),
    HEX_LEDS.child(0).unwrap().name(),
  ])
});

#[derive(Clone)]
pub struct LeftOrbitSystem {
  state: State,
}

impl LeftOrbitSystem {
  pub fn new() -> Self {
    Self { state: AwaitingHit }
  }

  fn reset(&mut self, ctx: &SystemContext) {
    match self.state {
      IgnoringCenterOrbit(timer_id) => {
        ctx.timers.cancel(timer_id);
        self.state = AwaitingHit;
      }
      LongDebouncing(timer_id) => {
        ctx.timers.cancel(timer_id);
        self.state = AwaitingHit;
      }
      AwaitingHit => {}
    }
  }

  fn transition_to_ignore_center_orbit(&mut self, ctx: &SystemContext) {
    let timer_id = ctx.timers.start(Reset, Duration::from_millis(800).once());
    self.state = IgnoringCenterOrbit(timer_id);
  }

  fn transition_to_long_debounce(&mut self, ctx: &SystemContext) {
    let timer_id = ctx.timers.start(Reset, Duration::from_millis(250).once());
    self.state = LongDebouncing(timer_id);
  }
}

impl System for LeftOrbitSystem {
  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if event.is::<CenterOrbitHit>() {
      self.transition_to_ignore_center_orbit(ctx);
    } else if event.is::<Reset>() {
      self.reset(ctx);
    } else if let Some(event) = event.downcast_ref::<SwitchClosed>()
      && event.switch.name == SWITCH.name
      && self.state == AwaitingHit
    {
      ctx.emit(LeftOrbitHit);
      self.transition_to_long_debounce(ctx);
    }
  }

  fn on_reactivate(&mut self, ctx: &SystemContext) {
    self.reset(ctx);
  }
}

#[derive(serde::Serialize, Event)]
pub struct LeftOrbitHit;

#[derive(serde::Serialize, Event)]
struct Reset;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum State {
  AwaitingHit,
  IgnoringCenterOrbit(u64),
  LongDebouncing(u64),
}
