//! The window title, Quick Access Toolbar and presentation actions.

use craft::keymap::CommandRef;
use craft::theme::Variant;
use craft::ui::buttons::{Button, IconButton, ToggleButton};
use craft::ui::contract::{BodyCx, Props as _, Show as _};
use craft::ui::shell::{Title, TitleBar, UnsavedMark};
use serde_json::json;

use crate::SlideApp;
use crate::icons::Icon;

/// Shows the document title and command bars using the host's window frame.
pub fn title_bar(app: &mut SlideApp, ui: &mut egui::Ui, _cx: &mut BodyCx<'_>) {
    let band = crate::theme::Tokens::get(ui.ctx()).band;
    let document = app.session.active();
    let text = document.map(|doc| doc.title()).unwrap_or_else(|| crate::flavor::app_name().into());
    let draft = app.services.browser_recovery.as_ref().and_then(|recovery| (recovery.open_draft)());
    let text = match draft {
        Some(saved) => format!("{text} ({}) — {}", crate::tl!("draft"), if saved { crate::tl!("Saved on this device") } else { crate::tl!("Saving…") }),
        None => text,
    };
    let dirty = document.is_some_and(|doc| doc.is_dirty()) && draft.is_none();
    let title = if dirty { Title::unsaved(text).mark(UnsavedMark::Edited) } else { Title::new(text) };
    let dark = app.ui.brightness == crate::state::Brightness::Dark;
    let mut switch_appearance = false;
    // The bar under the OS frame still carries the document's title, centred.
    egui::Frame::NONE.fill(band).show(ui, |ui| {
        crate::theme::band_ui(ui);
        TitleBar::new().title_when_native().show_titled(
            ui,
            title,
            |ui, _| super::qat::bar(app, ui),
            |ui, _| {
                // The icon names the appearance, so the button rests flat in both, as the old title bar's did: no on plate.
                switch_appearance =
                    IconButton::new(if dark { Icon::Sparkle } else { Icon::Palette }.id()).label(craft::ui::runtime::env::Word::plain("Light/Dark appearance")).show(ui).clicked();
                ToggleButton::command(CommandRef::with_params("view.pane", json!({"pane": "comments", "toggle": true})))
                    .label(craft::ui::runtime::env::Word::plain("Comments"))
                    .icon(Icon::CommentsBubble.id())
                    .icon_only()
                    .show(ui);
                Button::command(CommandRef::new("show.fromCurrent")).label(craft::ui::runtime::env::Word::plain("Present")).variant(Variant::PRIMARY).show(ui);
                IconButton::command(Icon::Search.id(), "app.palette").label(craft::ui::runtime::env::Word::plain("Search commands")).show(ui);
            },
        );
    });
    if switch_appearance {
        let _ = app.run("view.dark", json!({}));
    }
}
