use std::sync::LazyLock;

use crate::hardware::*;
use frontbox_core::prelude::*;
use frontbox_pinball::{SwitchTestSystem, configs};

pub static MENU: LazyLock<MenuSection> = LazyLock::new(|| {
  let menu = MenuSection::root()
    .section(
      MenuSection::new("Hardware")
        .section(
          MenuSection::new("Flippers")
            .section(MenuSection::new("Left Flipper").configs(left_flipper::MAIN_COIL.configs()))
            .section(MenuSection::new("Right Flipper").configs(right_flipper::MAIN_COIL.configs()))
            .section(MenuSection::new("Upper Flipper").configs(upper_flipper::MAIN_COIL.configs())),
        )
        .section(
          MenuSection::new("Slingshots")
            .configs(slingshots::LEFT_COIL.configs())
            .configs(slingshots::RIGHT_COIL.configs()),
        )
        .section(
          MenuSection::new("Pop Bumpers")
            .configs(pop_cluster::left::COIL.configs())
            .configs(pop_cluster::upper_right::COIL.configs())
            .configs(pop_cluster::lower_right::COIL.configs()),
        )
        .section(
          MenuSection::new("Trough")
            .configs(trough::COIL.configs())
            .configs(vec![configs::TROUGH_EJECT_RETRIES.display()]),
        )
        .section(MenuSection::new("Autoplunger").configs(plunge_lane::COIL.configs()))
        .section(MenuSection::new("Lower Scoop").configs(lower_scoop::COIL.configs()))
        .section(MenuSection::new("Lift Ramp").configs(lift_ramp::RAMP_COIL.configs()))
        .section(MenuSection::new("Rear Scoop").configs(rear_scoop::COIL.configs()))
        .section(MenuSection::new("Drop Targets").configs(drop_bank::COIL.configs())),
    )
    .section(MenuSection::new("Game").configs(vec![
      configs::TURN_COUNT.display(),
      configs::BALL_SAVE_TIME.display(),
      configs::MAX_EXTRA_BALLS.display(),
      crate::configs::EXTRA_BALL_POINTS.display(),
      configs::TILT_WARNINGS.display(),
      configs::TILT_WARNINGS_PER_TURN.display(),
      configs::INITIALS_ENTRY_TIMEOUT.display(),
    ]));
  // for testing, so only where it does anything
  let menu = if cfg!(debug_assertions) {
    menu
      .section(MenuSection::new("Modes").configs(vec![crate::configs::ALL_MODES_OPEN.display()]))
      .section(MenuSection::new("Scenes").configs(vec![frontbox_console::EDITOR_PREVIEW.display()]))
  } else {
    menu
  };
  menu
    .section(
      MenuSection::new("Tests").action("Switch Test", |ctx| {
        ctx
          .systems
          .with::<SwitchTestSystem, _>(|test| test.start(ctx.into()));
      }),
    )
    .section(MenuSection::new("Stats"))
    .about()
    .terminate()
    .shutdown()
});
