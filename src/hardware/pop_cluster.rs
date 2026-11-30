use frontbox_core::prelude::*;
use frontbox_pinball::tags::*;

use crate::hardware::colors;
use crate::hardware::more_tags::*;
use crate::hardware::planes;
use crate::hardware::vspinner;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PopBumper {
  Left,
  UpperRight,
  LowerRight,
}

impl PopBumper {
  pub const ALL: [PopBumper; 3] = [Self::Left, Self::UpperRight, Self::LowerRight];
}

pub mod left {
  use super::*;

  hardware_defs! {
    pub COIL: DriverDefinition = DriverDefinition::new("l_pop")
      .mode(
        DriverMode::pulse()
          .trigger_mode(DriverTriggerMode::Switch(SPOON_SWITCH.name))
          .initial_pwm_power(HardwareValue::config("Left Pop Power", "Power of the left pop bumper", Power::FULL, Ranges::full_power()))
          .initial_pwm_length(HardwareValue::Fixed(Duration::from_millis(30)))
          .build(),
      )
      .tag(Playfield);

    pub SPOON_SWITCH: SwitchDefinition = SwitchDefinition::new("l_spoon")
      .tag(Playfield)
      .location(Vec3::new(6.838, 18.822, 0.0).relative_to(&planes::PLAYFIELD));

    pub TARGET_SWITCH: SwitchDefinition = SwitchDefinition::new("l_target")
      .debounce_close(Duration::from_millis(50))
      .tag(Playfield)
      .location(Vec3::new(6.416, 20.377, 0.0).relative_to(&planes::PLAYFIELD));

    pub POP_LED: LedDefinition = LedDefinition::single("l_pop_led")
    .correction(&colors::FAST_SINGLES)
      .tag(Playfield)
      .tag(SmallArrow)
      .tag(Insert)
      .tag(Target)
      .location(Vec3::new(8.064, 21.215, 0.0).relative_to(&planes::PLAYFIELD));

    pub TARGET_LED: LedDefinition = LedDefinition::single("l_target_led")
    .correction(&colors::FAST_SINGLES)
      .tag(Playfield)
      .tag(Insert)
      .tag(SmallArrow)
      .tag(Target)
      .location(Vec3::new(6.955, 21.996, 0.0).relative_to(&planes::PLAYFIELD));
  }
}

pub mod upper_right {
  use super::*;

  hardware_defs! {
    pub COIL: DriverDefinition = DriverDefinition::new("ur_pop")
      .mode(
        DriverMode::pulse()
          .trigger_mode(DriverTriggerMode::Switch(SPOON_SWITCH.name))
          .initial_pwm_power(HardwareValue::config("Upper Right Pop Power", "Power of the upper right pop bumper", Power::FULL, Ranges::full_power()))
          .initial_pwm_length(HardwareValue::Fixed(Duration::from_millis(30)))
          .build(),
      )
      .tag(Playfield);

    pub SPOON_SWITCH: SwitchDefinition = SwitchDefinition::new("ur_spoon")
      .debounce_close(Duration::from_millis(8))
      .tag(Playfield)
      .location(Vec3::new(16.676, 12.576, 0.0).relative_to(&planes::PLAYFIELD));

    pub TARGET_SWITCH: SwitchDefinition = SwitchDefinition::new("ur_target")
      .tag(Playfield)
      .location(Vec3::new(15.127, 12.698, 0.0).relative_to(&planes::PLAYFIELD));

    pub POP_LED: LedDefinition = LedDefinition::single("ur_pop_led")
    .correction(&colors::FAST_SINGLES)
      .tag(Playfield)
      .tag(Insert)
      .tag(SmallArrow)
      .tag(Target)
      .location(Vec3::new(16.743, 15.376, 0.0).relative_to(&planes::PLAYFIELD));

    pub TARGET_LED: LedDefinition = LedDefinition::single("ur_target_led")
    .correction(&colors::FAST_SINGLES)
      .tag(Playfield)
      .tag(Insert)
      .tag(SmallArrow)
      .tag(Target)
      .location(Vec3::new(14.771, 14.393, 0.0).relative_to(&planes::PLAYFIELD));
  }
}

pub mod lower_right {
  use super::*;

  hardware_defs! {
    pub COIL: DriverDefinition = DriverDefinition::new("lr_pop")
      .mode(
        DriverMode::pulse()
          .trigger_mode(DriverTriggerMode::Switch(SPOON_SWITCH.name))
          .initial_pwm_power(HardwareValue::config("Lower Right Pop Power", "Power of the lower right pop bumper", Power::FULL, Ranges::full_power()))
          .initial_pwm_length(HardwareValue::Fixed(Duration::from_millis(30)))
          .build(),
      )
      .tag(Playfield);

    pub SPOON_SWITCH: SwitchDefinition = SwitchDefinition::new("lr_spoon")
      .tag(Playfield)
      .location(Vec3::new(16.93, 23.608, 0.0).relative_to(&planes::PLAYFIELD));

    pub TARGET_SWITCH: SwitchDefinition = SwitchDefinition::new("lr_target")
      .tag(Playfield)
      .location(Vec3::new(15.99, 25.497, 0.0).relative_to(&planes::PLAYFIELD));

    pub POP_LED: LedDefinition = LedDefinition::single("lr_pop_led")
    .correction(&colors::FAST_SINGLES)
      .tag(Playfield)
      .tag(Insert)
      .tag(SmallArrow)
      .tag(Target)
      .location(Vec3::new(14.376, 24.787, 0.0).relative_to(&planes::PLAYFIELD));

    pub TARGET_LED: LedDefinition = LedDefinition::single("lr_target_led")
    .correction(&colors::FAST_SINGLES)
      .tag(Playfield)
      .tag(Insert)
      .tag(SmallArrow)
      .tag(Target)
      .location(Vec3::new(14.446, 26.397, 0.0).relative_to(&planes::PLAYFIELD));
  }
}

pub fn led_for_pop(pop: &PopBumper) -> &'static LedDefinition {
  match pop {
    PopBumper::Left => &left::POP_LED,
    PopBumper::UpperRight => &upper_right::POP_LED,
    PopBumper::LowerRight => &lower_right::POP_LED,
  }
}

pub fn target_led_for_pop(pop: &PopBumper) -> &'static LedDefinition {
  match pop {
    PopBumper::Left => &left::TARGET_LED,
    PopBumper::UpperRight => &upper_right::TARGET_LED,
    PopBumper::LowerRight => &lower_right::TARGET_LED,
  }
}

pub fn led_ray_for_pop(pop: &PopBumper) -> &'static LightQ {
  match pop {
    PopBumper::Left => &vspinner::left_ray::Q,
    PopBumper::UpperRight => &vspinner::upper_right_ray::Q,
    PopBumper::LowerRight => &vspinner::lower_right_ray::Q,
  }
}

pub fn match_switch(switch: &Switch) -> Option<PopBumper> {
  if switch.name == left::SPOON_SWITCH.name {
    Some(PopBumper::Left)
  } else if switch.name == upper_right::SPOON_SWITCH.name {
    Some(PopBumper::UpperRight)
  } else if switch.name == lower_right::SPOON_SWITCH.name {
    Some(PopBumper::LowerRight)
  } else {
    None
  }
}

pub fn match_target_switch(switch: &Switch) -> Option<PopBumper> {
  if switch.name == left::TARGET_SWITCH.name {
    Some(PopBumper::Left)
  } else if switch.name == upper_right::TARGET_SWITCH.name {
    Some(PopBumper::UpperRight)
  } else if switch.name == lower_right::TARGET_SWITCH.name {
    Some(PopBumper::LowerRight)
  } else {
    None
  }
}
