//! QR-code dialog: live preview, display options, insertion, copy and standalone export.

use std::sync::{Arc, Mutex};

use craft::text::ui::hyperlink::{CurrentLink, LinkTarget};
use craft::ui::contract::Bind;
use craft::ui::dialog::DialogHost;
use craft::ui::patterns::form_dialogs::{DialogFields, FieldValue, HostedParamDialog, Param, ParamDialog, ParamLayout, ParamResult};
use egui::{Color32, Context, Rect, Sense, TextureHandle, TextureOptions, pos2, vec2};
use serde_json::{Value, json};

use crate::SlideApp;

const PREVIEW_SIZE: f32 = 180.0;
type PreviewCache = Arc<Mutex<Option<(String, usize, TextureHandle)>>>;

fn selected_link(app: &SlideApp) -> Option<String> {
    match super::hyperlink::current_link_of(app.session.active()) {
        CurrentLink::One(link) => match link.target {
            LinkTarget::Url(url) if url.starts_with("http://") || url.starts_with("https://") => Some(url),
            LinkTarget::Email { address, .. } if !address.trim().is_empty() => Some(format!("mailto:{}", address.trim())),
            _ => None,
        },
        _ => None,
    }
}

fn starting_fields(app: &SlideApp, params: &Value) -> DialogFields {
    let text = params.get("text").and_then(Value::as_str).map(str::to_string).or_else(|| selected_link(app)).unwrap_or_default();
    let mut fields = DialogFields::new();
    fields.set("text", FieldValue::Text(text));
    fields.set("size", FieldValue::Int(1));
    fields.set("colour", FieldValue::Int(0));
    fields.set("caption", FieldValue::Bool(true));
    fields
}

/// Open the QR editor, seeded from a selected URL when one is available.
pub(crate) fn open(app: &SlideApp, ctx: &Context, params: &Value) -> HostedParamDialog {
    let fields = starting_fields(app, params);
    let cache: PreviewCache = Arc::new(Mutex::new(None));
    HostedParamDialog::new(ctx, "qrCode", fields, move |fields| {
        let cache = cache.clone();
        let body = Param::custom("qr", "", move |ui, fields, cx| {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(320.0);
                    ui.label(crate::tl!("Link or text"));
                    let mut text = fields.text("text").unwrap_or_default().to_string();
                    let response = ui.add(egui::TextEdit::singleline(&mut text).desired_width(310.0).hint_text("https://"));
                    if response.changed() {
                        fields.set("text", text.clone());
                    }
                    let valid = deckcraft_engine::qr::matrix(&text).is_ok();
                    if !valid {
                        ui.colored_label(Color32::from_rgb(0xc0, 0x1f, 0x1f), crate::tl!("Type or paste text that fits in a QR code"));
                    } else if text.trim().chars().count() > deckcraft_engine::qr::LONG_TEXT {
                        ui.colored_label(Color32::from_rgb(0xc0, 0x1f, 0x1f), crate::tl!("Long text makes a dense QR code that may be hard to scan"));
                    }
                    ui.add_space(8.0);
                    ui.label(crate::tl!("Size"));
                    let mut size = fields.int("size").and_then(|value| usize::try_from(value).ok()).unwrap_or(1).min(2);
                    ui.horizontal(|ui| {
                        for (index, label) in ["Small · 3 cm", "Medium · 4 cm", "Large · 6 cm"].into_iter().enumerate() {
                            if ui.selectable_value(&mut size, index, crate::tl!(label)).changed() {
                                fields.set("size", FieldValue::Int(size as i64));
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.label(crate::tl!("Color"));
                    let mut colour = fields.int("colour").and_then(|value| usize::try_from(value).ok()).unwrap_or(0).min(3);
                    ui.horizontal(|ui| {
                        for (index, rgb) in deckcraft_engine::qr::COLOURS.iter().enumerate() {
                            let fill = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                            let response = ui.add(egui::Button::new(" ").fill(fill).min_size(vec2(26.0, 26.0)));
                            if index == colour {
                                ui.painter().rect_stroke(
                                    response.rect.shrink(1.0),
                                    5.0,
                                    egui::Stroke::new(2.0, Color32::from_rgb(0xe3, 0xb2, 0x1c)),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            if response
                                .on_hover_text(crate::tl!(["QR color: black", "QR color: navy", "QR color: dark red", "QR color: dark green"][index]))
                                .clicked()
                            {
                                colour = index;
                                fields.set("colour", FieldValue::Int(index as i64));
                            }
                        }
                    });
                    let mut caption = fields.bool("caption").unwrap_or(true);
                    if ui.checkbox(&mut caption, crate::tl!("Show text under the QR code")).changed() {
                        fields.set("caption", FieldValue::Bool(caption));
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.add_enabled(valid, egui::Button::new(crate::tl!("Copy Picture"))).clicked() {
                            cx.request_action("copy");
                        }
                        if ui.add_enabled(valid, egui::Button::new(crate::tl!("Save PNG"))).clicked() {
                            cx.request_action("savePng");
                        }
                        if ui.add_enabled(valid, egui::Button::new(crate::tl!("Save SVG"))).clicked() {
                            cx.request_action("saveSvg");
                        }
                    });
                });
                ui.add_space(16.0);
                let text = fields.text("text").unwrap_or_default().to_string();
                let colour = fields.int("colour").and_then(|value| usize::try_from(value).ok()).unwrap_or(0).min(3);
                draw_preview(ui, &text, colour, &cache);
            });
            ui.allocate_response(vec2(ui.available_width(), 1.0), Sense::hover())
        })
        .full_width();
        ParamDialog::new("qrCode", crate::tl!("Make a QR Code from a Link"), vec![body])
            .values(Bind::bound(fields))
            .layout(ParamLayout::Document)
            .ok_label(crate::tl!("Insert in Document").into())
    })
    .held_ok()
}

fn draw_preview(ui: &mut egui::Ui, text: &str, colour: usize, cache: &PreviewCache) {
    let foreground = deckcraft_engine::qr::COLOURS.get(colour).copied().unwrap_or([0, 0, 0]);
    let key = (text.trim().to_string(), colour);
    let mut cached = cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if cached.as_ref().is_none_or(|(old_text, old_colour, _)| old_text != &key.0 || *old_colour != key.1) {
        *cached = deckcraft_engine::qr::matrix(&key.0).ok().map(|matrix| {
            let pixels = deckcraft_engine::qr::rgba(&matrix, foreground, deckcraft_engine::qr::scale_for(&matrix, 360));
            let size = [pixels.width() as usize, pixels.height() as usize];
            let texture =
                ui.ctx().load_texture("ppt4me-qr-preview", egui::ColorImage::from_rgba_unmultiplied(size, pixels.as_raw()), TextureOptions::NEAREST);
            (key.0.clone(), key.1, texture)
        });
    }
    let (rect, _) = ui.allocate_exact_size(vec2(PREVIEW_SIZE, PREVIEW_SIZE), Sense::hover());
    ui.painter().rect_filled(rect, 3.0, Color32::WHITE);
    if let Some((_, _, texture)) = cached.as_ref() {
        ui.painter().image(texture.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    } else {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            crate::tl!("QR preview"),
            egui::FontId::proportional(13.0),
            ui.visuals().weak_text_color(),
        );
    }
    if !key.0.is_empty() {
        ui.add_space(4.0);
        ui.add(egui::Label::new(crate::tl!("Scan to open the link")).wrap());
    }
}

fn accepted_params(fields: &DialogFields) -> Value {
    let text = fields.text("text").unwrap_or_default();
    let size_index = fields.int("size").and_then(|value| usize::try_from(value).ok()).unwrap_or(1).min(2);
    let colour_index = fields.int("colour").and_then(|value| usize::try_from(value).ok()).unwrap_or(0).min(3);
    let [red, green, blue] = deckcraft_engine::qr::COLOURS[colour_index];
    let size = deckcraft_engine::qr::cm_to_pt(deckcraft_engine::qr::SIZES_CM[size_index]);
    json!({"text": text, "size": size, "color": format!("{red:02X}{green:02X}{blue:02X}"), "caption": fields.bool("caption").unwrap_or(true)})
}

/// Insert a selected QR code using the registered engine command.
pub(crate) fn finish(app: &mut SlideApp, result: &ParamResult, _host: &mut DialogHost) -> Result<(), String> {
    app.run("insert.qrCode", accepted_params(&result.fields)).map(|_| ())
}

/// Perform copy and standalone export actions from the live form.
pub(crate) fn each_pass(app: &mut SlideApp, ctx: &Context, dialog: &mut HostedParamDialog) {
    let actions = dialog.take_actions();
    for action in actions {
        let values = accepted_params(dialog.fields());
        let Some(text) = values.get("text").and_then(Value::as_str) else { continue };
        let rgb = values.get("color").and_then(Value::as_str).map(parse_rgb).unwrap_or([0, 0, 0]);
        match action.as_str() {
            "copy" => match deckcraft_engine::qr::matrix(text) {
                Ok(matrix) => {
                    let image = deckcraft_engine::qr::rgba(&matrix, rgb, deckcraft_engine::qr::scale_for(&matrix, 600));
                    let size = [image.width() as usize, image.height() as usize];
                    ctx.copy_image(egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()));
                    app.set_status(crate::tl!("Copied the QR code").to_string());
                }
                Err(error) => app.set_status(error.message().to_string()),
            },
            "savePng" => match deckcraft_engine::qr::png(text, rgb, deckcraft_engine::qr::PNG_TARGET) {
                Ok(bytes) => app.save_asset_as(&format!("{}.png", deckcraft_engine::qr::file_stem(text)), bytes),
                Err(error) => app.set_status(error.message().to_string()),
            },
            "saveSvg" => match deckcraft_engine::qr::svg(text, rgb, values["caption"].as_bool().unwrap_or(true).then_some(text)) {
                Ok(svg) => app.save_asset_as(&format!("{}.svg", deckcraft_engine::qr::file_stem(text)), svg.into_bytes()),
                Err(error) => app.set_status(error.message().to_string()),
            },
            _ => {}
        }
    }
}

fn parse_rgb(hex: &str) -> [u8; 3] {
    let mut result = [0; 3];
    for (index, channel) in result.iter_mut().enumerate() {
        let start = index * 2;
        if let Some(pair) = hex.get(start..start + 2) {
            if let Ok(value) = u8::from_str_radix(pair, 16) {
                *channel = value;
            }
        }
    }
    result
}
