//! Asks the terminal to tell modified keys apart, the first level of the
//! kitty keyboard protocol, so `shift+enter` reaches a text box as its own key
//! instead of a plain `enter`, and `alt` and `cmd` arrive with the arrows. A
//! terminal without the protocol keeps sending the old codes, so the boxes
//! also take `alt+enter` and `ctrl+j`, and the hints name `alt+enter` there.
//!
//! The views that hold a text box call `enhance` after `ratatui::init` and
//! `restore` before `ratatui::restore`. The terminal keeps the setting per
//! screen, so leaving the alternate screen on a crash drops it too.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

use crossterm::event::{
    KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::execute;

static ENHANCED: AtomicBool = AtomicBool::new(false);

/// Turns the protocol on when the terminal says it has it.
pub fn enhance() -> io::Result<()> {
    if crossterm::terminal::supports_keyboard_enhancement().unwrap_or(false) {
        execute!(
            io::stdout(),
            PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
        )?;
        ENHANCED.store(true, Ordering::Relaxed);
    }
    Ok(())
}

pub fn restore() {
    if ENHANCED.swap(false, Ordering::Relaxed) {
        let _ = execute!(io::stdout(), PopKeyboardEnhancementFlags);
    }
}

/// The key a hint names for a new line in a text box.
pub fn newline() -> &'static str {
    if ENHANCED.load(Ordering::Relaxed) {
        "shift+enter"
    } else {
        "alt+enter"
    }
}
