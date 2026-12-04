//! Insert a QR image on the active slide, with an optional caption below it.

use deckcraft_geom::Xfrm;
use deckcraft_model::style::PictureFill;
use deckcraft_model::text::Align;
use deckcraft_model::{Shape, ShapeKind};
use serde_json::{Value, json};

use super::{add_shape, new_text_box};
use crate::cmd::{bad, bool_param, f64_param, str_param};
use crate::{Result, Session};

const CAPTION_HEIGHT: f64 = 28.0;

pub(super) fn qr_code(session: &mut Session, params: &Value) -> Result<Value> {
    let text = crate::qr::clean(str_param(params, "text").unwrap_or(""));
    let colour = str_param(params, "color").map(parse_hex).transpose()?.unwrap_or([0, 0, 0]);
    let side = f64_param(params, "size").unwrap_or(f64::from(crate::qr::cm_to_pt(4.0))).clamp(18.0, 600.0);
    let caption = bool_param(params, "caption").unwrap_or(true);
    let bytes = crate::qr::png(text, colour, crate::qr::PNG_TARGET).map_err(|error| bad("insert.qrCode", error.message()))?;
    let size = session.active().map(|state| state.doc.slide_size).unwrap_or(deckcraft_model::defaults::WIDE);
    let combined_height = side + if caption { CAPTION_HEIGHT } else { 0.0 };
    let (x, y) = ((size.width - side) / 2.0, (size.height - combined_height) / 2.0);
    let name = format!("{}.png", crate::qr::file_stem(text));
    let media = session.edit(|doc, _| doc.add_media(&name, "image/png", bytes).ok_or_else(|| bad("insert.qrCode", "no room for another picture")))?;
    let picture = Shape {
        xfrm: Some(Xfrm::new(x, y, side, side)),
        kind: ShapeKind::Picture { fill: PictureFill { media, ..Default::default() } },
        descr: text.to_string(),
        ..Default::default()
    };
    let id = add_shape(session, "insert.qrCode", picture, true)?;
    let caption_id = if caption {
        let width = (size.width * 0.8).max(side);
        let mut label = new_text_box(Xfrm::new((size.width - width) / 2.0, y + side + 2.0, width, CAPTION_HEIGHT), text);
        if let Some(body) = label.text.as_mut() {
            for para in &mut body.paragraphs {
                para.props.align = Some(Align::Center);
            }
        }
        Some(add_shape(session, "insert.qrCode", label, false)?)
    } else {
        None
    };
    Ok(json!({"id": id, "caption": caption_id, "width": side, "height": side}))
}

fn parse_hex(value: &str) -> Result<[u8; 3]> {
    let value = value.trim_start_matches('#');
    if value.len() != 6 || !value.is_ascii() {
        return Err(bad("insert.qrCode", "color must be RRGGBB"));
    }
    let mut rgb = [0; 3];
    for (index, channel) in rgb.iter_mut().enumerate() {
        let start = index * 2;
        *channel = u8::from_str_radix(&value[start..start + 2], 16).map_err(|_| bad("insert.qrCode", "color must be RRGGBB"))?;
    }
    Ok(rgb)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::*;

    #[test]
    fn insert_centres_the_code_and_caption_as_one_undoable_command() {
        let mut session = Session::with_new();
        let before = session.active().and_then(|state| state.current_slide()).map_or(0, |slide| slide.shapes.len());
        assert!(session.execute("insert.qrCode", &json!({"text": " "})).is_err());
        assert!(session.execute("insert.qrCode", &json!({"text": "url", "color": "navy"})).is_err());
        let undo_before = session.active().map_or(0, |state| state.history.undo.len());
        session.execute("insert.qrCode", &json!({"text": "https://example.com", "color": "0E2F84"})).expect("a short URL fits");
        let state = session.active().expect("document remains open");
        let shapes = &state.current_slide().expect("slide exists").shapes;
        assert_eq!(shapes.len(), before + 2);
        assert_eq!(state.history.undo.len(), undo_before + 1);
        let picture = shapes.iter().find(|shape| matches!(shape.kind, ShapeKind::Picture { .. })).expect("QR picture");
        let frame = picture.xfrm.expect("positioned picture");
        assert!((frame.x + frame.w / 2.0 - state.doc.slide_size.width / 2.0).abs() < 0.01);
        let label = shapes.iter().find(|shape| shape.text_box).expect("caption box");
        assert_eq!(label.text.as_ref().map(|body| body.text()).as_deref(), Some("https://example.com"));
    }
}
