use std::io::{self, stdout};

use how_to_choose_colors::{run, Theme};
use termprofile::{DetectorSettings, TermProfile};

// ANCHOR: main
fn main() -> io::Result<()> {
    let profile = TermProfile::detect(&stdout(), DetectorSettings::default());
    let theme = Theme::from(profile);
    run(&theme)
}
// ANCHOR_END: main
