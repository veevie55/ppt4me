//! Thai translations shared by the app's own labels and Craft UI components.

use std::borrow::Cow;
use std::cell::Cell;
use std::sync::{Arc, OnceLock};

thread_local! {
    /// Language for the few egui-only labels that are drawn outside Craft's `Word` components.
    static THAI: Cell<bool> = const { Cell::new(false) };
}

/// The application's Thai catalog, built once for every host.
fn shared_catalog() -> &'static Arc<craft::i18n::I18n> {
    static CATALOG: OnceLock<Arc<craft::i18n::I18n>> = OnceLock::new();
    CATALOG
        .get_or_init(|| {
            let (i18n, problems) = craft::i18n::I18n::from_owned(
                [("th".to_owned(), String::new(), include_str!("i18n/th.tsv").to_owned())],
                &["th"],
            );
            for problem in problems {
                log::warn!("interface catalog: {problem}");
            }
            Arc::new(i18n)
        })
}

/// A shared handle for the host and its framework labels.
pub fn catalog() -> Arc<craft::i18n::I18n> {
    Arc::clone(shared_catalog())
}

/// Keeps egui-only text in step with the host language set for this frame.
pub(crate) fn set_current(language: &str) {
    THAI.with(|current| current.set(language.eq_ignore_ascii_case("th")));
}

/// Translates a static label without allocating; the catalog lives for the process lifetime.
pub fn t(source: &'static str) -> &'static str {
    if !THAI.with(Cell::get) {
        return source;
    }
    let i18n = shared_catalog().as_ref();
    let Some(lang) = i18n.from_code("th") else { return source };
    i18n.t(lang, source)
}

/// Translation for text supplied at runtime, where a catalog match may borrow from either input.
pub fn translate(source: &str) -> Cow<'_, str> {
    if !THAI.with(Cell::get) {
        return Cow::Borrowed(source);
    }
    let i18n = shared_catalog().as_ref();
    let Some(lang) = i18n.from_code("th") else { return Cow::Borrowed(source) };
    Cow::Borrowed(i18n.t(lang, source))
}

/// Returns a host in the saved interface language, or the system language for `auto`.
pub(crate) fn host_for_preference(host: &craft::host::Host, preference: &str) -> craft::host::Host {
    let Some(i18n) = host.i18n() else { return host.clone() };
    let lang = match preference {
        "en" => i18n.from_code("en"),
        "th" => i18n.from_code("th"),
        _ => Some(i18n.system_lang()),
    };
    match lang {
        Some(lang) => host.with_lang(lang),
        None => host.clone(),
    }
}
