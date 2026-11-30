use frontbox_core::prelude::*;
use frontbox_pinball::{GameManagerExt, TurnPhase};
use frontbox_scene::prelude::*;

use crate::systems::dmd::quest_cards::{self, ROOT_GROWTH, ROOTS_CARD, SAVES_CARD};
use crate::systems::dmd::{DmdFlavorPanel, FLAVOR_DMD_LAYER, dmd_scene};
use crate::systems::game::{OutlaneSaveSystem, OutlaneStatus, RootsStatus, SpreadRootsSystem};

const STRIP: &str = "dmd/status/strip.scene";

/// How long the roots card's root takes to grow to where the roots are now
const ROOT_GROWS: Duration = Duration::from_millis(800);

/// With more than one player, how long the strip shows before the other players' scores take its place
const STRIP_SHOWN: Duration = Duration::from_secs(6);

/// With more than one player, how long the other players' scores show before the strip comes back
const SCORES_SHOWN: Duration = Duration::from_secs(4);

/// Shows the side quests along the bottom of the score on the DMD (`dmd/status/strip.scene`), and pops up a quest's
/// card in the flavor panel when it moves along. With more than one player, the strip takes turns with the other
/// players' scores, which are under it. It reads `SpreadRootsSystem` and `OutlaneSaveSystem`, and changes nothing.
///
/// Belongs in the player template, beside the quests it shows.
#[derive(Clone)]
pub struct DmdQuestStatusSystem {
  strip: Option<ScenePlayer>,
  /// What was shown last, so only a change is sent and pops up a card. `None` at the start of a ball.
  shown: Option<Shown>,
  /// Time into the strip and the scores taking turns
  turns: Duration,
}

impl DmdQuestStatusSystem {
  pub fn new() -> Self {
    Self {
      strip: None,
      shown: None,
      turns: Duration::ZERO,
    }
  }

  /// The quests now, or `None` without them
  fn read(ctx: &SystemContext) -> Option<Shown> {
    let roots = ctx.systems.get::<SpreadRootsSystem>()?.status();
    let saves = ctx.systems.get::<OutlaneSaveSystem>()?.status();
    Some(Shown { roots, saves })
  }

  /// Pops up the card of the quest that moved along since `before`. The roots card's root grows from where it was to
  /// where it is now.
  fn pop_up(before: &Shown, now: &Shown, ctx: &SystemContext) {
    if before.roots != now.roots {
      let mut variables = quest_cards::roots_card(&now.roots);
      let (from, to) = (
        quest_cards::root_growth(&before.roots),
        quest_cards::root_growth(&now.roots),
      );
      for (name, value) in variables.iter_mut() {
        if name == ROOT_GROWTH {
          *value = from.into();
        }
      }
      ctx.systems.with::<DmdFlavorPanel, _>(|panel| {
        panel.pop_up(ROOTS_CARD, variables, ctx.into());
        panel.ease_pop_up_variable(ROOT_GROWTH, to, ROOT_GROWS, ctx.into());
      });
    } else if before.saves != now.saves {
      let variables = quest_cards::saves_card(&now.saves);
      ctx
        .systems
        .with::<DmdFlavorPanel, _>(|panel| panel.pop_up(SAVES_CARD, variables, ctx.into()));
    }
  }

  /// Whether the strip is up, rather than the other players' scores
  fn strip_up(&self, ctx: &SystemContext) -> bool {
    let players = ctx
      .game_manager()
      .and_then(|game| Some(game.session()?.player_count()))
      .unwrap_or(1);
    let cycle = STRIP_SHOWN + SCORES_SHOWN;
    players <= 1 || self.turns.as_secs_f32() % cycle.as_secs_f32() < STRIP_SHOWN.as_secs_f32()
  }
}

impl Default for DmdQuestStatusSystem {
  fn default() -> Self {
    Self::new()
  }
}

impl System for DmdQuestStatusSystem {
  fn is_active(&self, ctx: &SystemContext) -> bool {
    ctx.states.is(TurnPhase::Active)
  }

  fn on_tick(&mut self, delta: Duration, ctx: &SystemContext) {
    let Some(now) = Self::read(ctx) else {
      return;
    };
    if self.strip.is_none() {
      self.strip = dmd_scene(&ctx.resources, STRIP, FLAVOR_DMD_LAYER, vec![]).map(ScenePlayer::new);
    }
    let Some(strip) = &mut self.strip else {
      return;
    };
    if self.shown.as_ref() != Some(&now) {
      for (name, value) in quest_cards::strip(&now.roots, &now.saves) {
        strip.set_variable(name, value, ctx);
      }
      if let Some(before) = &self.shown {
        Self::pop_up(before, &now, ctx);
      }
      self.shown = Some(now);
    }

    self.turns += delta;
    let up = self.strip_up(ctx);
    let Some(strip) = &mut self.strip else {
      return;
    };
    if up {
      strip.start(ctx);
    } else {
      strip.stop(ctx);
    }
  }

  /// The next ball starts with the strip, and doesn't pop up what changed in between
  fn on_deactivate(&mut self, ctx: &SystemContext) {
    if let Some(strip) = &mut self.strip {
      strip.stop(ctx);
    }
    self.shown = None;
    self.turns = Duration::ZERO;
  }
}

/// The quests as they were shown
#[derive(Debug, Clone, PartialEq, Eq)]
struct Shown {
  roots: RootsStatus,
  saves: [OutlaneStatus; 2],
}
