use frontbox_core::prelude::*;
use frontbox_pinball::tags::*;

use crate::hardware::captive_ball::State::*;
use crate::hardware::colors;
use crate::hardware::more_tags::*;
use crate::hardware::planes;

hardware_defs! {
  pub TARGET_SWITCH: SwitchDefinition = SwitchDefinition::new("cap_ball_target")
    .tag(Playfield)
    .location(Vec3::new(10.311, 6.034, 0.0).relative_to(&planes::PLAYFIELD));

  pub REST_SWITCH: SwitchDefinition = SwitchDefinition::new("cap_ball_rest")
    .initially_closed()
    .debounce(Duration::from_millis(50))
    .tag(DoesNotCancelSkillshot)
    .location(Vec3::new(10.304, 8.47, 0.0).relative_to(&planes::PLAYFIELD));

  pub LEFT_BOLT: LedDefinition = LedDefinition::single("l_cap_ball_bolt")
    .correction(&colors::FAST_SINGLES)
    .tag(Bolt)
    .tag(Insert)
    .tag(Playfield)
    .location(Vec3::new(9.724, 11.797, 0.0).relative_to(&planes::PLAYFIELD));

  pub RIGHT_BOLT: LedDefinition = LedDefinition::single("r_cap_ball_bolt")
    .correction(&colors::FAST_SINGLES)
    .tag(Bolt)
    .tag(Insert)
    .tag(Playfield)
    .location(Vec3::new(10.509, 12.933, 0.0).relative_to(&planes::PLAYFIELD));
}

#[derive(Clone)]
pub struct CaptiveBallSystem {
  state: State,
}

impl CaptiveBallSystem {
  pub fn new() -> Self {
    Self { state: AwaitingHit }
  }

  fn reset(&mut self, ctx: &SystemContext) {
    match self.state {
      LongDebouncing(timer_id) => {
        ctx.timers.cancel(timer_id);
        self.state = AwaitingHit;
      }
      AwaitingHit => {}
    }
  }

  fn transition_to_long_debounce(&mut self, ctx: &SystemContext) {
    let timer_id = ctx.timers.start(Reset, Duration::from_millis(250).once());
    self.state = LongDebouncing(timer_id);
  }
}

impl System for CaptiveBallSystem {
  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if event.is::<Reset>() {
      self.reset(ctx);
    } else if let Some(event) = event.downcast_ref::<SwitchClosed>()
      && event.switch.name == TARGET_SWITCH.name
      && self.state == AwaitingHit
    {
      ctx.emit(CaptiveBallHit);
      self.transition_to_long_debounce(ctx);
    }
  }

  fn on_reactivate(&mut self, ctx: &SystemContext) {
    self.reset(ctx);
  }
}

#[derive(serde::Serialize, Event)]
pub struct CaptiveBallHit;

#[derive(serde::Serialize, Event)]
struct Reset;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum State {
  AwaitingHit,
  LongDebouncing(u64),
}
