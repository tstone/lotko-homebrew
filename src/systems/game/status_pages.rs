use frontbox_core::prelude::*;
use frontbox_core::provided::SwitchCombo;
use frontbox_pinball::TurnPhase;

/// How long a flipper is held before the status pages open
const HOLD: Duration = Duration::from_secs(3);

/// Holding a flipper for [`HOLD`] while a ball is in play opens the status pages, one page for each side quest. Tapping
/// the other flipper turns to the next, and letting go closes them. It draws nothing: `DmdStatusPagesSystem` shows
/// [`StatusPagesSystem::page`].
///
/// ```rust,ignore
/// app.system(StatusPagesSystem::new(&LEFT_FLIPPER_SWITCH1, &RIGHT_FLIPPER_SWITCH1));
/// ```
pub struct StatusPagesSystem {
  /// Each flipper's hold, with the flipper that turns the pages while it's held
  holds: [(SwitchCombo, Flippers); 2],
  /// The flippers while the pages are open
  held: Option<Flippers>,
  page: usize,
}

impl StatusPagesSystem {
  pub fn new(left_flipper: &SwitchDefinition, right_flipper: &SwitchDefinition) -> Self {
    let hold = |holder: &SwitchDefinition, turner: &SwitchDefinition| {
      let flippers = Flippers {
        holder: holder.name,
        turner: turner.name,
      };
      (SwitchCombo::new(holder.q()).held_for(HOLD), flippers)
    };
    Self {
      holds: [
        hold(left_flipper, right_flipper),
        hold(right_flipper, left_flipper),
      ],
      held: None,
      page: 0,
    }
  }

  /// The page showing, or `None` while they're closed
  pub fn page(&self) -> Option<StatusPage> {
    self.held.map(|_| StatusPage::ALL[self.page])
  }

  fn close(&mut self) {
    if self.held.take().is_some() {
      log::info!("StatusPages: closed");
    }
  }
}

impl System for StatusPagesSystem {
  fn description() -> Option<&'static str> {
    Some("Opens the status pages while a flipper is held, and turns them with the other")
  }

  fn is_active(&self, ctx: &SystemContext) -> bool {
    ctx.states.is(TurnPhase::Active)
  }

  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    for (hold, flippers) in self.holds.iter_mut() {
      if hold.on_event(event, ctx) && self.held.is_none() {
        log::info!("StatusPages: opened");
        self.held = Some(*flippers);
        self.page = 0;
      }
    }
    let Some(held) = self.held else {
      return;
    };
    if let Some(closed) = event.downcast_ref::<SwitchClosed>()
      && closed.switch.name == held.turner
    {
      self.page = (self.page + 1) % StatusPage::ALL.len();
    } else if let Some(opened) = event.downcast_ref::<SwitchOpened>()
      && opened.switch.name == held.holder
    {
      self.close();
    }
  }

  fn on_deactivate(&mut self, _ctx: &SystemContext) {
    self.close();
  }
}

/// A page of the status pages, in the order they turn
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusPage {
  Roots,
  OutlaneSaves,
}

impl StatusPage {
  pub const ALL: [StatusPage; 2] = [Self::Roots, Self::OutlaneSaves];
}

/// The flipper held to open the pages, and the other, which turns them
#[derive(Debug, Clone, Copy)]
struct Flippers {
  holder: &'static str,
  turner: &'static str,
}
