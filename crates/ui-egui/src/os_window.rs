//! The app identity every DeckCraft OS window carries, so docks and compositors can match it.

/// Matches the `.desktop` file and hicolor icon name, so Wayland docks pick up the icon.
pub const APP_ID: &str = "ai.storyteller.deckcraft";

pub const fn app_id() -> &'static str {
    APP_ID
}

pub const fn name() -> &'static str {
    "ppt4Me"
}
