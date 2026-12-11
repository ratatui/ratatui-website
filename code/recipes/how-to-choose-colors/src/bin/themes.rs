//! Compares the hand-picked themes with termprofile's automatic conversion of the RGB theme.
//!
//! Run this in a truecolor terminal, as it ignores the detected color support.

use std::io;

use how_to_choose_colors::{render, Theme};
use ratatui::{
    crossterm::event,
    layout::{Constraint, Layout, Margin},
    Frame,
};
use termprofile::TermProfile;

fn main() -> io::Result<()> {
    ratatui::run(|terminal| loop {
        terminal.draw(draw)?;
        if event::read()?.is_key_press() {
            return Ok(());
        }
    })
}

fn draw(frame: &mut Frame) {
    let [picked, converted] = Layout::vertical([Constraint::Length(5); 2])
        .spacing(2)
        .areas(frame.area().inner(Margin::new(2, 1)));
    let hand_picked = [
        ("RGB", Theme::TRUE_COLOR),
        ("256, picked", Theme::ANSI_256),
        ("16, picked", Theme::ANSI_16),
        ("No color", Theme::NO_COLOR),
    ];
    let columns = Layout::horizontal([Constraint::Length(14); 4]).spacing(3);
    for ((heading, theme), area) in hand_picked.iter().zip(columns.split(picked).iter()) {
        render(frame, *area, theme, heading);
    }

    let profiles = [
        ("256, converted", TermProfile::Ansi256),
        ("16, converted", TermProfile::Ansi16),
    ];
    for ((heading, profile), area) in profiles.iter().zip(columns.split(converted).iter().skip(1)) {
        render(frame, *area, &Theme::from(*profile), heading);
    }
}
