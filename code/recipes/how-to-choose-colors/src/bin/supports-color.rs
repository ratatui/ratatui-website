use std::io;

use how_to_choose_colors::{run, Theme};
use supports_color::Stream;

// ANCHOR: main
fn main() -> io::Result<()> {
    let level = supports_color::on(Stream::Stdout);
    let theme = Theme::from(level);
    run(&theme)
}
// ANCHOR_END: main
