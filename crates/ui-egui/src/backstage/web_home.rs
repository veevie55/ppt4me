//! Web start screen with new-deck choices and drafts stored in this browser.

use egui::{Align, Color32, Frame, Layout, Margin, RichText, Stroke, Ui, vec2};

use crate::{BrowserDraft, DraftAction, SlideApp, theme};

fn tab_url(key: &str, value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    if value.is_empty() { format!("./?{key}") } else { format!("./?{key}={encoded}") }
}

fn open_new_tab(ui: &Ui, key: &str, value: &str) {
    ui.ctx().open_url(egui::OpenUrl::new_tab(tab_url(key, value)));
}

fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(theme::Tokens::get(ui.ctx()).card)
        .stroke(Stroke::new(1.0, theme::Tokens::get(ui.ctx()).card_border))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(Margin::same(14))
        .show(ui, add);
}

pub(super) fn web_home(app: &mut SlideApp, ui: &mut Ui) {
    let t = theme::Tokens::get(ui.ctx());
    Frame::new().fill(t.card).show(ui, |ui| {
        ui.set_min_height(ui.available_height());
        ui.vertical(|ui| {
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.heading(RichText::new("ppt4Me").strong().color(t.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(crate::tl!("Options")).clicked() {
                        let _ = app.run("app.preferences", serde_json::json!({}));
                    }
                    if ui.button(crate::tl!("Open file")).clicked() {
                        let _ = app.run("file.open", serde_json::json!({}));
                    }
                    if ui.button(crate::tl!("Open from Google Drive or OneDrive")).clicked() {
                        app.show_cloud_link_dialog();
                    }
                });
            });
            ui.add_space(12.0);
            ui.heading(crate::tl!("What would you like to create?"));
            ui.add_space(8.0);
            card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.add_sized(vec2(180.0, 92.0), egui::Button::new(crate::tl!("Blank presentation"))).clicked() {
                        open_new_tab(ui, "new", "blank");
                    }
                    if ui.add_sized(vec2(180.0, 92.0), egui::Button::new(crate::tl!("Sample presentation"))).clicked() {
                        open_new_tab(ui, "sample", "");
                    }
                    for theme in deckcraft_model::theme::builtin_themes() {
                        if ui.add_sized(vec2(150.0, 72.0), egui::Button::new(theme.name.clone())).clicked() {
                            open_new_tab(ui, "theme", &theme.name);
                        }
                    }
                });
            });
            ui.add_space(16.0);
            ui.heading(crate::tl!("Starter presentations"));
            card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for starter in deckcraft_engine::templates::starters().iter() {
                        if ui.button(starter.name).on_hover_text(starter.summary).clicked() {
                            open_new_tab(ui, "template", starter.name);
                        }
                    }
                });
            });
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.heading(crate::tl!("Drafts in this browser"));
                if let Some(recovery) = app.services.browser_recovery.as_ref()
                    && (recovery.fragile)()
                {
                    ui.label(RichText::new(crate::tl!("Browser storage may be cleared automatically.")).color(t.text_dim));
                }
            });
            draft_list(app, ui);
            ui.add_space(20.0);
        });
    });
}

fn draft_list(app: &mut SlideApp, ui: &mut Ui) {
    let Some(recovery) = app.services.browser_recovery.as_ref() else { return };
    let language = app.host.language_code().to_owned();
    let drafts = (recovery.drafts)(&language);
    let pending = (recovery.open_draft)();
    let fragile = (recovery.fragile)();
    let act = &recovery.act;
    match drafts {
        None => {
            ui.label(crate::tl!("Loading browser drafts…"));
        }
        Some(drafts) if drafts.is_empty() => {
            ui.label(crate::tl!("Drafts are saved here automatically while you work."));
        }
        Some(drafts) => {
            let confirm_id = egui::Id::new("ppt4me_discard_draft");
            let all_id = egui::Id::new("ppt4me_discard_all_drafts");
            let armed = ui.ctx().data(|data| data.get_temp::<String>(confirm_id));
            let mut action = None;
            for BrowserDraft { id, name, saved } in &drafts {
                card(ui, |row| {
                    let more_label = crate::tl!("More options");
                    row.horizontal(|row| {
                        let label = format!("{} ({})", name, crate::tl!("draft"));
                        let open = row.button(RichText::new(label).strong());
                        if open.clicked() {
                            action = Some((DraftAction::Open, id.to_string()));
                        }
                        row.with_layout(Layout::right_to_left(Align::Center), |row| {
                            let more = row.button("⋮").on_hover_text(more_label);
                            more.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, more_label));
                            let add_menu = |menu_ui: &mut Ui, action: &mut Option<(DraftAction, String)>| {
                                if menu_ui.button(crate::tl!("Keep working")).clicked() {
                                    *action = Some((DraftAction::Open, id.to_string()));
                                    menu_ui.close();
                                }
                                if menu_ui.button(crate::tl!("Download a copy")).clicked() {
                                    *action = Some((DraftAction::Download, id.to_string()));
                                    menu_ui.close();
                                }
                                menu_ui.separator();
                                if menu_ui.button(crate::tl!("Discard draft…")).clicked() {
                                    menu_ui.ctx().data_mut(|data| data.insert_temp(confirm_id, id.to_string()));
                                    menu_ui.close();
                                }
                            };
                            egui::Popup::menu(&more).align(egui::RectAlign::BOTTOM_END).show(|menu_ui| add_menu(menu_ui, &mut action));
                        });
                    });
                    row.label(RichText::new(saved).color(theme::Tokens::get(row.ctx()).text_dim));
                    if armed.as_deref() == Some(id.as_str()) {
                        row.horizontal_wrapped(|row| {
                            row.label(crate::tl!("Permanently discard this draft and its previous copy?"));
                            if row.button(crate::tl!("Discard draft")).clicked() {
                                action = Some((DraftAction::Discard, id.to_string()));
                                row.ctx().data_mut(|data| data.remove::<String>(confirm_id));
                            }
                            if row.button(crate::tl!("Cancel")).clicked() {
                                row.ctx().data_mut(|data| data.remove::<String>(confirm_id));
                            }
                        });
                    }
                });
                ui.add_space(6.0);
            }
            if !drafts.is_empty() {
                let phase = ui.ctx().data(|data| data.get_temp::<u8>(all_id)).unwrap_or(0);
                if phase == 0 {
                    if ui.button(crate::tl!("Delete all drafts")).clicked() {
                        ui.ctx().data_mut(|data| data.insert_temp(all_id, 1u8));
                    }
                } else if phase == 1 {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(crate::tl!("Delete all your drafts?"));
                        if ui.button(crate::tl!("Yes, keep going")).clicked() {
                            ui.ctx().data_mut(|data| data.insert_temp(all_id, 2u8));
                        }
                        if ui.button(crate::tl!("Cancel")).clicked() {
                            ui.ctx().data_mut(|data| data.remove::<u8>(all_id));
                        }
                    });
                } else {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(crate::tl!("Last chance!"));
                        ui.label(crate::tl!("Once they're gone, they're gone for good. This can't be undone. If there's anything you'd like to keep, download a copy first. Delete all your drafts now?"));
                        if ui.button(crate::tl!("Delete them all")).clicked() {
                            action = Some((DraftAction::DiscardAll, String::new()));
                            ui.ctx().data_mut(|data| data.remove::<u8>(all_id));
                        }
                        if ui.button(crate::tl!("Cancel")).clicked() { ui.ctx().data_mut(|data| data.remove::<u8>(all_id)); }
                    });
                }
            }
            if let Some((action_kind, id)) = action {
                if action_kind == DraftAction::Open {
                    open_new_tab(ui, "draft", &id);
                } else {
                    act(action_kind, &id);
                }
            }
        }
    }
    if pending == Some(false) {
        ui.label(crate::tl!("Saving a browser draft…"));
    } else if pending == Some(true) {
        ui.label(crate::tl!("The current presentation has a browser draft."));
    }
    if fragile {
        ui.colored_label(Color32::from_rgb(0xA4, 0x67, 0x00), crate::tl!("Download important work to keep a separate copy."));
    }
}
