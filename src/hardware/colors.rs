//! A color correction for each make of LED, so they all show a color alike. Tuned in the console's Color tab, against
//! frontbox's built-in "Lights" correction, which every LED given none takes (the cabinet's).

use frontbox_core::prelude::*;

hardware_defs! {
  /// FAST's single LEDs: the inserts and the 3-pin GI
  pub FAST_SINGLES: ColorCorrection = ColorCorrection::new("FAST Singles");

  /// The LEDs on PCBs: the 4x and 8x strip boards (drop targets, plunge lane, spore count bar) and the hex inserts
  pub PCB_LEDS: ColorCorrection = ColorCorrection::new("PCB LEDs");

  /// The flexible strips: the backbox speaker rings, the arc, and the subway under it
  pub FLEXIBLE_STRIPS: ColorCorrection = ColorCorrection::new("Flexible Strips");

  /// CobraPin's boards: the flashers and the sling posts
  pub COBRAPIN: ColorCorrection = ColorCorrection::new("CobraPin");

  /// The ring around the vertical spinner
  pub VSPINNER_RING: ColorCorrection = ColorCorrection::new("VSpinner Ring");
}
