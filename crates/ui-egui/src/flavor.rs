//! Stable application names and the version embedded by the build script.

/// The main display name used by windows, launchers, and general UI messages.
pub const fn app_name() -> &'static str {
    "ppt4Me"
}

/// The product name displayed in the About dialog and product information page.
pub const fn about_name() -> &'static str {
    "ppt4Me (Based on DeckCraft)"
}

pub const fn version() -> &'static str {
    env!("DECKCRAFT_BUILT_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn product_names_and_build_version_are_stable() {
        assert_eq!(super::app_name(), "ppt4Me");
        assert_eq!(super::about_name(), "ppt4Me (Based on DeckCraft)");
        assert!(super::version().starts_with(env!("CARGO_PKG_VERSION").split('-').next().unwrap_or_default()));
    }
}
