use std::{env, io};

use how_to_choose_colors::{run, Theme};

// ANCHOR: main
fn main() -> io::Result<()> {
    // detect-terminal leaves user preferences to the app.
    let no_color = env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty());
    let theme = if no_color {
        Theme::NO_COLOR
    } else {
        Theme::from(detect_terminal::detect().color.support)
    };
    run(&theme)
}
// ANCHOR_END: main
