use frontbox_core::prelude::*;
use frontbox_gfx::animation::Curve;
use frontbox_gfx::scene::Value;
use frontbox_pinball::GamePhase;
use frontbox_scene::prelude::*;

use crate::systems::dmd::{FLAVOR_DMD_LAYER, dmd_scene};

/// How long a card pops up for
const POP_UP: Duration = Duration::from_millis(1500);

/// The 32 x 32 panel at the left of the DMD during a game, beside the score. A mode shows its art there, such as Helix
/// Vaults' vats, and a quest pops up a card for a moment when it moves along, over whatever art is up. With neither,
/// the panel shows its idle scene, or nothing.
///
/// A scene for the panel draws in its left 32 pixels, over black, so it hides what's under it. A system's art goes when
/// that system is deactivated or despawned, as its own scenes do.
///
/// ```rust,ignore
/// ctx.systems.with::<DmdFlavorPanel, _>(|panel| {
///   panel.show_art(ctx.id(), "dmd/flavor/helix_vaults.scene", vec![], ctx.into())
/// });
/// ```
pub struct DmdFlavorPanel {
  handle: SystemHandle,
  /// Shown with no art up, once named
  idle: Option<&'static str>,
  idle_scene: Option<ScenePlayer>,
  /// Each system's art, by its id, the latest asked for on top. Only the top one shows.
  art: Vec<(u64, ScenePlayer)>,
  /// A card shown over the art, with the time it has left
  pop_up: Option<(ScenePlayer, Duration)>,
}

impl DmdFlavorPanel {
  pub fn new() -> Self {
    Self {
      handle: SystemHandle::default(),
      idle: None,
      idle_scene: None,
      art: Vec::new(),
      pop_up: None,
    }
  }

  /// A scene for the panel while there's no art up, which loops
  #[allow(dead_code, reason = "for the idle art to come")]
  pub fn idle_scene(mut self, name: &'static str) -> Self {
    self.idle = Some(name);
    self
  }

  /// Shows the scene `name` as `owner`'s art, in place of any it showed before, until it's cleared. `owner` is the
  /// caller's id.
  pub fn show_art(
    &mut self,
    owner: u64,
    name: &str,
    variables: Vec<(String, Value)>,
    ctx: &ServiceContext,
  ) {
    let ctx = &ctx.for_system(self.handle);
    self.clear_art(owner, ctx.into());
    if let Some(scene) = dmd_scene(&ctx.resources, name, FLAVOR_DMD_LAYER, variables) {
      self.art.push((owner, ScenePlayer::new(scene)));
    }
    self.render(ctx);
  }

  /// Changes a variable of `owner`'s art, such as how full the vats are
  pub fn set_art_variable(
    &mut self,
    owner: u64,
    name: &str,
    value: impl Into<Value>,
    ctx: &ServiceContext,
  ) {
    let ctx = &ctx.for_system(self.handle);
    if let Some((_, art)) = self.art.iter_mut().find(|(id, _)| *id == owner) {
      art.set_variable(name, value, ctx);
    }
  }

  /// Takes `owner`'s art off the panel
  pub fn clear_art(&mut self, owner: u64, ctx: &ServiceContext) {
    let ctx = &ctx.for_system(self.handle);
    self.art.retain_mut(|(id, art)| {
      let keep = *id != owner;
      if !keep {
        art.stop(ctx);
      }
      keep
    });
    self.render(ctx);
  }

  /// Shows the scene `name` over the art for a moment ([`POP_UP`]), in place of any card already up
  pub fn pop_up(&mut self, name: &str, variables: Vec<(String, Value)>, ctx: &ServiceContext) {
    let ctx = &ctx.for_system(self.handle);
    if let Some((mut card, _)) = self.pop_up.take() {
      card.stop(ctx);
    }
    if let Some(scene) = dmd_scene(&ctx.resources, name, FLAVOR_DMD_LAYER, variables) {
      self.pop_up = Some((ScenePlayer::started(scene, ctx), POP_UP));
    }
    self.render(ctx);
  }

  /// Moves a variable of the card that's up to `to` over `duration`, from what it was set to, such as a root growing
  pub fn ease_pop_up_variable(
    &mut self,
    name: &str,
    to: impl Into<Value>,
    duration: Duration,
    ctx: &ServiceContext,
  ) {
    let ctx = &ctx.for_system(self.handle);
    if let Some((card, _)) = &mut self.pop_up {
      card.ease_variable(name, to, duration, Curve::EaseOut, ctx);
    }
  }

  /// The card, or else the top art, or else the idle scene
  fn render(&mut self, ctx: &SystemContext) {
    if self.pop_up.as_ref().is_some_and(|(_, left)| left.is_zero()) {
      if let Some((mut card, _)) = self.pop_up.take() {
        card.stop(ctx);
      }
    }
    let popped_up = self.pop_up.is_some();
    let top = self.art.len().checked_sub(1);
    for (index, (_, art)) in self.art.iter_mut().enumerate() {
      if Some(index) == top && !popped_up {
        art.start(ctx);
      } else {
        art.stop(ctx);
      }
    }
    if self.idle_scene.is_none()
      && let Some(name) = self.idle
    {
      self.idle_scene =
        dmd_scene(&ctx.resources, name, FLAVOR_DMD_LAYER, vec![]).map(ScenePlayer::new);
    }
    if let Some(idle) = &mut self.idle_scene {
      if top.is_none() && !popped_up {
        idle.start(ctx);
      } else {
        idle.stop(ctx);
      }
    }
  }
}

impl Default for DmdFlavorPanel {
  fn default() -> Self {
    Self::new()
  }
}

impl System for DmdFlavorPanel {
  fn description() -> Option<&'static str> {
    Some("Shows a mode's art at the left of the DMD during a game, and quest cards over it")
  }

  fn is_active(&self, ctx: &SystemContext) -> bool {
    !ctx.states.is(GamePhase::None)
  }

  fn on_spawn(&mut self, ctx: &SystemContext) {
    self.handle = ctx.handle();
  }

  fn on_event(&mut self, event: &dyn Event, ctx: &SystemContext) {
    let gone = if let Some(SystemDeactivated { id, .. }) = event.downcast_ref::<SystemDeactivated>()
    {
      Some(*id)
    } else if let Some(SystemDespawned { id, .. }) = event.downcast_ref::<SystemDespawned>() {
      Some(*id)
    } else {
      None
    };
    if let Some(owner) = gone
      && self.art.iter().any(|(id, _)| *id == owner)
    {
      self.clear_art(owner, ctx.into());
    }
  }

  fn on_tick(&mut self, delta: Duration, ctx: &SystemContext) {
    if let Some((_, left)) = &mut self.pop_up {
      *left = left.saturating_sub(delta);
    }
    self.render(ctx);
  }

  /// The game is over, and the next starts with an empty panel
  fn on_deactivate(&mut self, ctx: &SystemContext) {
    for (_, mut art) in self.art.drain(..) {
      art.stop(ctx);
    }
    if let Some((mut card, _)) = self.pop_up.take() {
      card.stop(ctx);
    }
  }
}

/// Shows the scene `name` as the calling system's art in the flavor panel. See [`DmdFlavorPanel::show_art`].
pub fn show_flavor_art(name: &str, variables: Vec<(String, Value)>, ctx: &SystemContext) {
  ctx
    .systems
    .with::<DmdFlavorPanel, _>(|panel| panel.show_art(ctx.id(), name, variables, ctx.into()));
}

/// Changes a variable of the calling system's art in the flavor panel
pub fn set_flavor_art_variable(name: &str, value: impl Into<Value>, ctx: &SystemContext) {
  ctx
    .systems
    .with::<DmdFlavorPanel, _>(|panel| panel.set_art_variable(ctx.id(), name, value, ctx.into()));
}

/// Takes the calling system's art off the flavor panel
pub fn clear_flavor_art(ctx: &SystemContext) {
  ctx
    .systems
    .with::<DmdFlavorPanel, _>(|panel| panel.clear_art(ctx.id(), ctx.into()));
}
