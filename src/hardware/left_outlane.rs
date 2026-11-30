use frontbox_core::prelude::*;
use frontbox_pinball::tags::*;

use crate::hardware::colors;
use crate::hardware::more_tags::Circle;
use crate::hardware::planes;

const NAME: &'static str = "l_outlane";

hardware_defs! {
  pub SWITCH: SwitchDefinition = SwitchDefinition::new(NAME)
    .tag(Playfield)
    .tag(Circle)
    .tag(Lane)
    .location(Vec3::new(1.204, 32.915, 0.0).relative_to(&planes::PLAYFIELD));

  pub LED: LedDefinition = LedDefinition::single(NAME)
    .correction(&colors::FAST_SINGLES)
    .tag(Playfield)
    .tag(Insert)
    .tag(Circle)
    .tag(Lane)
    .location(Vec3::new(1.156, 30.715, 0.0).relative_to(&planes::PLAYFIELD));
}

pub struct LeftOutlaneSystem;

impl LeftOutlaneSystem {
  pub fn new() -> Self {
    Self
  }
}

impl System for LeftOutlaneSystem {
  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if let Some(event) = event.downcast_ref::<SwitchClosed>()
      && event.switch.name == SWITCH.name
    {
      ctx.emit(LeftOutlaneRollover);
    }
  }
}

#[derive(serde::Serialize, Event)]
pub struct LeftOutlaneRollover;
