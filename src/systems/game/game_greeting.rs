use chrono::Datelike;
use frontbox_core::prelude::*;
use frontbox_lighting::prelude::*;
use frontbox_pinball::{GameStarting, TurnActive, TurnStartReason, TurnStarting};

use crate::systems::dmd::play_display_layers;
use crate::systems::{Callout, SayExt};

/// The attract intro, whose display plays again as a game starts
const INTRO_SCENE: &str = "attract/intro.scene";

/// Opens the game with the attract intro on the DMD, and each player's first turn with a scene as their ball is served. At the root, as no player is up
/// yet when it starts.
pub struct GameGreeting {
  first_turn_scene: ScenePlayer,
}

impl GameGreeting {
  pub fn new() -> Self {
    Self {
      first_turn_scene: ScenePlayer::new(scene!("first_turn.scene")),
    }
  }
}

impl System for GameGreeting {
  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    if event.is::<RoutineStarted<GameStarting>>() {
      ctx.say(Callout::GameStart);
      if is_almost_may() {
        ctx.say(Callout::ItsGonnaBeMe);
      }
      ctx.say(Callout::OakWake);
      // once a game, not for each player, and nothing waits for it: the ball is served and the lines play over it
      play_display_layers(INTRO_SCENE, ctx);
    } else if let Some(RoutineCompleted { routine, .. }) =
      event.downcast_ref::<RoutineCompleted<TurnStarting>>()
    {
      // an extra ball keeps the turn it's played on, so only a turn in order can be the first
      if routine.turn == 0 && routine.reason == TurnStartReason::Ordered {
        self.first_turn_scene.restart(ctx);
      }
    } else if event.is::<TurnActive>() {
      self.first_turn_scene.stop(ctx);
    }
  }
}

/// April 30th on the machine's clock, the day before May
fn is_almost_may() -> bool {
  let today = chrono::Local::now().date_naive();
  today.month() == 4 && today.day() == 30
}
