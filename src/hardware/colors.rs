//! A color correction for each make of LED, so they all show a color alike. Tuned in the console's Color tab, against
//! the FAST insert LEDs, which (with the cabinet's) take frontbox's built-in "Lights" correction, as every LED given
//! none does.

use frontbox_core::prelude::*;

hardware_defs! {
  /// FAST's 3-pin GI LEDs
  pub FAST_GI: ColorCorrection = ColorCorrection::new("FAST GI");

  /// The 4x and 8x strip boards: the drop targets, the plunge lane, and the spore count bar
  pub STRIPS: ColorCorrection = ColorCorrection::new("Strips");

  /// CobraPin's boards: the flashers and the sling posts
  pub COBRAPIN: ColorCorrection = ColorCorrection::new("CobraPin");

  /// The hex inserts at each shot
  pub HEXES: ColorCorrection = ColorCorrection::new("Hexes");

  /// One make: the backbox speaker rings, the arc, and the subway under it
  pub SPEAKERS_AND_ARC: ColorCorrection = ColorCorrection::new("Speakers and Arc");

  /// The ring around the vertical spinner
  pub VSPINNER_RING: ColorCorrection = ColorCorrection::new("VSpinner Ring");
}
