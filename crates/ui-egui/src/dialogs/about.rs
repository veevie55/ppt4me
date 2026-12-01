use craft::ui::buttons::Link;
use craft::ui::contract::Show as _;
use craft::ui::dialog::{DialogHost, DialogId, DialogResult, DialogStack, StackDialog, dialog_id};
use craft::ui::display::{Picture, PictureSize, Text};
use craft::ui::list::ThumbSize;
use craft::ui::patterns::form_dialogs::{FormButtons, FormDialog};
use craft::ui::runtime::env::Word;
use craft::ui::style::TypeRole;
use deckcraft_engine::links;
use egui::{Context, Ui};
use serde_json::Value;

use crate::SlideApp;

/// Product information, with one compact About page and no credit sections.
pub(super) struct AppAbout;

impl StackDialog for AppAbout {
    type Result = ();

    fn id(&self) -> DialogId {
        dialog_id("about")
    }

    fn key(&self) -> Option<&str> {
        Some("about")
    }

    fn show(&mut self, ui: &mut Ui, _: &DialogStack) -> Option<DialogResult<()>> {
        let shown = FormDialog::<bool>::own(Word::plain("About"))
            .buttons(FormButtons::Close)
            .show(ui, |ui, _, _| {
                let _ = Picture::svg(
                    crate::flavor::app_name(),
                    include_bytes!("../../../../assets/app-icon/deckcraft-mark.svg"),
                )
                .extent(PictureSize::Thumb(ThumbSize::Medium))
                .show(ui);
                let _ = Text::new(Word::plain(crate::flavor::app_name()))
                    .role(TypeRole::Display)
                    .show(ui);
                if let Some(line) = version_line() {
                    let _ = Text::new(line).show(ui);
                }
                let _ = Text::new(Word::plain(
                    "Presentations and slide shows, rebuilt from scratch in pure Rust.",
                ))
                .show(ui);
                let _ = Text::new(Word::plain(
                    "Open-source software under MIT OR Apache-2.0. Not affiliated with Microsoft.",
                ))
                .show(ui);
                let _ = Link::new(Word::plain("Join our community on Discord"))
                    .url(links::DISCORD)
                    .show(ui);
                let _ = Link::new(Word::plain("Source on GitHub"))
                    .url(links::GITHUB)
                    .show(ui);
                true
            });
        shown.closed.map(|_| DialogResult::Ok(()))
    }
}

/// "Version X.Y.Z", with the build of [`build_version`].
pub fn version_line() -> Option<String> {
    let mode = option_env!("DECKCRAFT_ABOUT").unwrap_or("version-commit");
    let version = build_version();
    let sha = option_env!("DECKCRAFT_BUILD_SHA").map(|s| s.get(..9).unwrap_or(s)).filter(|s| !s.is_empty());
    let date = option_env!("DECKCRAFT_BUILD_DATE").filter(|s| !s.is_empty());
    match mode {
        "none" => None,
        "commit" => sha.map(|sha| format!("Commit {sha}")),
        "version" => Some(format!("Version {version}")),
        _ => {
            let detail = match (sha, date) {
                (Some(sha), Some(date)) => Some(format!("{sha}, {date}")),
                (Some(value), None) | (None, Some(value)) => Some(value.to_owned()),
                (None, None) => None,
            };
            Some(match detail {
                Some(detail) => format!("Version {version} ({detail})"),
                None => format!("Version {version}"),
            })
        }
    }
}

/// "X.Y.Z" plus, for release builds, the short commit and build date. The version comes from
/// `[workspace.package] version` (the single source of truth, `cargo xtask version`); the release
/// build workflows set `DECKCRAFT_VERSION`, `DECKCRAFT_BUILD_SHA`, `DECKCRAFT_BUILD_DATE` and
/// `DECKCRAFT_ABOUT` at build time.
fn build_version() -> String {
    crate::flavor::version().to_string()
}

/// Opens the About window.
pub(crate) fn open(_app: &mut SlideApp, _ctx: &Context, host: &mut DialogHost, _params: &Value) -> Result<Option<DialogId>, String> {
    if host.get::<AppAbout>().is_none() {
        host.open(AppAbout);
    }
    Ok(Some(dialog_id("about")))
}

/// Consumes the completed About dialog.
pub(crate) fn pump(_app: &mut SlideApp, _ctx: &Context, host: &mut DialogHost) {
    let _ = host.take::<AppAbout>();
}
