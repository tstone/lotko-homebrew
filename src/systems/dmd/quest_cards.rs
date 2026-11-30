//! What the quest strip (`dmd/status/strip.scene`), the quest cards and the status pages show of each quest. A pip is a
//! variable named for its row and its place in it, from 1, such as `roots_2_3`, set to one of its scene's named colors.

use frontbox_gfx::scene::Value;

use crate::systems::game::{LashStatus, OutlaneStatus, RootsStatus, StatusPage};

/// Pips on each side's row of outlane saves, as on its sling post rings
const SAVE_PIPS: usize = 8;

/// The card for a page's quest, which also pops up in the flavor panel
pub fn card(page: StatusPage) -> &'static str {
  match page {
    StatusPage::Roots => ROOTS_CARD,
    StatusPage::OutlaneSaves => SAVES_CARD,
  }
}

pub const ROOTS_CARD: &str = "dmd/status/roots_card.scene";
pub const SAVES_CARD: &str = "dmd/status/saves_card.scene";

/// The strip: each orbit's roots and each side's outlane save
pub fn strip(roots: &RootsStatus, saves: &[OutlaneStatus; 2]) -> Vec<(String, Value)> {
  let icon = match roots.lash {
    LashStatus::Armed => "armed",
    _ => "growing",
  };
  let mut variables = vec![("roots_icon".to_string(), Value::named(icon))];
  variables.extend(roots_pips(roots));
  variables.extend(save_pips(saves));
  variables
}

pub fn roots_card(roots: &RootsStatus) -> Vec<(String, Value)> {
  let title = match roots.lash {
    LashStatus::Armed => "armed",
    _ => "title",
  };
  let mut variables = vec![
    ("title_color".to_string(), Value::named(title)),
    (ROOT_GROWTH.to_string(), Value::Float(root_growth(roots))),
  ];
  variables.extend(roots_pips(roots));
  variables
}

pub fn saves_card(saves: &[OutlaneStatus; 2]) -> Vec<(String, Value)> {
  save_pips(saves)
}

/// The roots card's variable for how long its root has grown
pub const ROOT_GROWTH: &str = "root_growth";

/// How far the roots are toward lighting Groundswell, from 0 to 1, which is how long the roots card's root grows: each
/// orbit's spreads, and the ring it's filling toward the next, of the spreads each one needs. A sprout at least, so
/// there's always a root to see.
pub fn root_growth(roots: &RootsStatus) -> f32 {
  const SPROUT: f32 = 0.1;
  let needs = roots.groundswell_needs.max(1) as f32;
  let orbits = roots.toward_groundswell.iter().zip(roots.grown);
  let toward: f32 = orbits
    .map(|(spreads, grown)| {
      let filling = grown as f32 / roots.segments.max(1) as f32;
      (*spreads as f32 + filling).min(needs) / needs
    })
    .sum();
  (toward / 3.0).clamp(SPROUT, 1.0)
}

/// A status page's title and two lines
pub fn roots_page(roots: &RootsStatus) -> [String; 3] {
  let [left, center, right] = roots.toward_groundswell;
  let lash = match roots.lash {
    LashStatus::Growing => "SPREAD TO ARM LASH".to_string(),
    LashStatus::Armed => "LASH ARMED".to_string(),
    LashStatus::Resting { hits_left } => format!("LASH RESTS: {hits_left} HITS"),
  };
  [
    "ROOTS".to_string(),
    format!(
      "GROUNDSWELL: {left} {center} {right} OF {}",
      roots.groundswell_needs
    ),
    lash,
  ]
}

pub fn saves_page(saves: &[OutlaneStatus; 2]) -> [String; 3] {
  let side = |name: &str, save: &OutlaneStatus| match save.lit {
    true => format!("{name}: LIT"),
    false => format!("{name}: {} OF {} HITS", save.hits, save.required),
  };
  [
    "OUTLANE SAVES".to_string(),
    side("LEFT", &saves[0]),
    side("RIGHT", &saves[1]),
  ]
}

/// `roots_1_1` to `roots_3_6`: lit as far as each orbit's ring has grown
fn roots_pips(roots: &RootsStatus) -> Vec<(String, Value)> {
  let rows = roots.grown.iter().map(|grown| (*grown as usize, "lit"));
  pips("roots", rows, roots.segments as usize)
}

/// `save_1_1` to `save_2_8`: grown as far as each side's sling hits have come, and all of a lit side
fn save_pips(saves: &[OutlaneStatus; 2]) -> Vec<(String, Value)> {
  let rows = saves.iter().map(|save| match save.lit {
    true => (SAVE_PIPS, "saved"),
    false => (
      save.hits as usize * SAVE_PIPS / (save.required as usize).max(1),
      "grown",
    ),
  });
  pips("save", rows, SAVE_PIPS)
}

/// A pip variable for each of `count` in each row, the first `lit` of a row in its color and the rest dim
fn pips(
  prefix: &str,
  rows: impl Iterator<Item = (usize, &'static str)>,
  count: usize,
) -> Vec<(String, Value)> {
  rows
    .enumerate()
    .flat_map(|(row, (lit, color))| {
      (1..=count).map(move |n| {
        let value = if n <= lit { color } else { "dim" };
        (format!("{prefix}_{}_{n}", row + 1), Value::named(value))
      })
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  fn roots(grown: [u8; 3], lash: LashStatus) -> RootsStatus {
    RootsStatus {
      grown,
      segments: 6,
      toward_groundswell: [1, 0, 2],
      groundswell_needs: 2,
      lash,
    }
  }

  fn value<'a>(variables: &'a [(String, Value)], name: &str) -> &'a Value {
    &variables.iter().find(|(n, _)| n == name).unwrap().1
  }

  #[test]
  fn a_ring_lights_as_many_pips_as_it_has_grown() {
    let variables = roots_card(&roots([2, 0, 6], LashStatus::Growing));
    assert_eq!(value(&variables, "roots_1_2"), &Value::named("lit"));
    assert_eq!(value(&variables, "roots_1_3"), &Value::named("dim"));
    assert_eq!(value(&variables, "roots_3_6"), &Value::named("lit"));
    assert_eq!(value(&variables, "title_color"), &Value::named("title"));
  }

  #[test]
  fn an_outlane_grows_toward_its_hits_and_fills_once_lit() {
    let saves = [
      OutlaneStatus {
        hits: 6,
        required: 12,
        lit: false,
      },
      OutlaneStatus {
        hits: 0,
        required: 18,
        lit: true,
      },
    ];
    let variables = saves_card(&saves);
    assert_eq!(value(&variables, "save_1_4"), &Value::named("grown"));
    assert_eq!(value(&variables, "save_1_5"), &Value::named("dim"));
    assert_eq!(value(&variables, "save_2_8"), &Value::named("saved"));
    assert_eq!(saves_page(&saves)[2], "RIGHT: LIT");
  }

  #[test]
  fn the_root_grows_with_the_spreads_and_the_rings_toward_groundswell() {
    // spreads 1, 0 and 2 of 2, with half of the first ring grown
    let growth = root_growth(&roots([3, 0, 0], LashStatus::Growing));
    assert!(
      (growth - (0.75 + 0.0 + 1.0) / 3.0).abs() < 0.001,
      "{growth}"
    );
    let none = RootsStatus {
      toward_groundswell: [0; 3],
      ..roots([0; 3], LashStatus::Growing)
    };
    assert_eq!(root_growth(&none), 0.1);
  }

  #[test]
  fn the_roots_page_says_where_the_lash_is() {
    let page = roots_page(&roots([0; 3], LashStatus::Resting { hits_left: 32 }));
    assert_eq!(page[1], "GROUNDSWELL: 1 0 2 OF 2");
    assert_eq!(page[2], "LASH RESTS: 32 HITS");
  }
}
