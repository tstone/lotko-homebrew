use frontbox_core::prelude::*;
use frontbox_gfx::scene::Value;
use frontbox_pinball::TurnPhase;
use frontbox_scene::prelude::*;

use crate::systems::dmd::quest_cards;
use crate::systems::dmd::{STATUS_PAGES_DMD_LAYER, dmd_scene};
use crate::systems::game::{OutlaneSaveSystem, SpreadRootsSystem, StatusPage, StatusPagesSystem};

const PAGE: &str = "dmd/status/page.scene";

/// Shows the status page `StatusPagesSystem` has open over the whole DMD: the quest's card on the left
/// (`dmd/status/roots_card.scene` and the like), with a title and two lines beside it (`dmd/status/page.scene`). It
/// reads the quests, and changes nothing.
///
/// Belongs in the player template, beside the quests it shows.
#[derive(Clone)]
pub struct DmdStatusPagesSystem {
  /// The page showing, with what's drawn for it
  showing: Option<(StatusPage, ScenePlayer, ScenePlayer)>,
}

impl DmdStatusPagesSystem {
  pub fn new() -> Self {
    Self { showing: None }
  }

  fn close(&mut self, ctx: &SystemContext) {
    if let Some((_, mut page, mut card)) = self.showing.take() {
      page.stop(ctx);
      card.stop(ctx);
    }
  }

  /// The page's text and its card's variables, from its quest
  fn read(page: StatusPage, ctx: &SystemContext) -> Option<([String; 3], Vec<(String, Value)>)> {
    match page {
      StatusPage::Roots => {
        let roots = ctx.systems.get::<SpreadRootsSystem>()?.status();
        Some((
          quest_cards::roots_page(&roots),
          quest_cards::roots_card(&roots),
        ))
      }
      StatusPage::OutlaneSaves => {
        let saves = ctx.systems.get::<OutlaneSaveSystem>()?.status();
        Some((
          quest_cards::saves_page(&saves),
          quest_cards::saves_card(&saves),
        ))
      }
    }
  }
}

impl Default for DmdStatusPagesSystem {
  fn default() -> Self {
    Self::new()
  }
}

impl System for DmdStatusPagesSystem {
  fn is_active(&self, ctx: &SystemContext) -> bool {
    ctx.states.is(TurnPhase::Active)
  }

  fn on_tick(&mut self, _delta: Duration, ctx: &SystemContext) {
    let open = ctx
      .systems
      .get::<StatusPagesSystem>()
      .and_then(|pages| pages.page());
    let Some(page) = open else {
      self.close(ctx);
      return;
    };
    if self
      .showing
      .as_ref()
      .is_some_and(|(showing, ..)| *showing == page)
    {
      return;
    }
    self.close(ctx);
    let Some(([title, line_1, line_2], card)) = Self::read(page, ctx) else {
      return;
    };
    let number = StatusPage::ALL
      .iter()
      .position(|each| *each == page)
      .unwrap_or(0)
      + 1;
    let text = vec![
      ("title".to_string(), Value::Text(title)),
      ("line_1".to_string(), Value::Text(line_1)),
      ("line_2".to_string(), Value::Text(line_2)),
      (
        "page".to_string(),
        Value::Text(format!("{number}/{}", StatusPage::ALL.len())),
      ),
    ];
    let z = STATUS_PAGES_DMD_LAYER;
    let page_scene = dmd_scene(&ctx.resources, PAGE, z, text);
    let card_scene = dmd_scene(&ctx.resources, quest_cards::card(page), z, card);
    if let (Some(page_scene), Some(card_scene)) = (page_scene, card_scene) {
      // the card after the page, so it's drawn over the page's background
      let shown_page = ScenePlayer::started(page_scene, ctx);
      let shown_card = ScenePlayer::started(card_scene, ctx);
      self.showing = Some((page, shown_page, shown_card));
    }
  }

  fn on_deactivate(&mut self, ctx: &SystemContext) {
    self.close(ctx);
  }
}
