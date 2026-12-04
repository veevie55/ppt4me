//! Fonts included in a PPTX save when the presentation's Embed Fonts setting is enabled.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

use deckcraft_fonts::FontFace;
use deckcraft_model::{EmbeddedFont, Presentation};

const MAX_FACES: usize = 64;
const MAX_FONT_BYTES: usize = 256 * 1024 * 1024;
const MAX_NAMES: usize = 4096;

static REPORT: Mutex<Vec<(String, &'static str)>> = Mutex::new(Vec::new());

struct FaceGlyphs {
    face: Arc<FontFace>,
    glyphs: BTreeSet<u32>,
}

struct FontPart {
    family: String,
    bold: bool,
    italic: bool,
    bytes: Vec<u8>,
}

/// Return and clear the report of fonts omitted from the most recent save.
pub(crate) fn take_report() -> Option<String> {
    let mut report = REPORT.lock().ok()?;
    if report.is_empty() {
        return None;
    }
    let omitted = std::mem::take(&mut *report);
    let message = match omitted.as_slice() {
        [(family, reason)] => format!("{family} wasn't embedded because {reason}"),
        [(family, reason), rest @ ..] => format!("{family} wasn't embedded because {reason}; {} more font(s) were left out", rest.len()),
        [] => return None,
    };
    Some(message)
}

pub(crate) fn clear_report() {
    if let Ok(mut report) = REPORT.lock() {
        report.clear();
    }
}

fn named_fonts(presentation: &Presentation) -> Vec<String> {
    let mut names = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for name in crate::fonts::used_fonts(presentation) {
        let value = name.trim();
        if !value.is_empty() && !value.starts_with('+') && names.len() < MAX_NAMES && seen.insert(value.to_ascii_lowercase()) {
            names.push(value.to_string());
        }
    }
    names
}

fn rendered_faces(presentation: &Presentation) -> Vec<FaceGlyphs> {
    let mut locations = HashMap::<u32, usize>::new();
    let mut faces = Vec::<FaceGlyphs>::new();
    for slide_index in 0..presentation.slides.len() {
        let placed = deckcraft_render::place_slide(presentation, slide_index);
        for run in placed.texts.iter().flat_map(|text| text.layout.runs.iter().chain(&text.layout.empty_bullets)) {
            let id = run.face.id();
            let index = match locations.get(&id) {
                Some(index) => *index,
                None if faces.len() < 256 => {
                    let index = faces.len();
                    locations.insert(id, index);
                    faces.push(FaceGlyphs { face: run.face.clone(), glyphs: BTreeSet::new() });
                    index
                }
                None => continue,
            };
            if let Some(face) = faces.get_mut(index) {
                face.glyphs.extend(run.glyphs.iter().map(|glyph| glyph.0));
            }
        }
    }
    faces
}

fn named_face<'a>(names: &'a [String], face: &FontFace) -> Option<&'a String> {
    let family = face.family.trim();
    let legacy = face.legacy.as_ref().map(|(name, _)| name.trim());
    names.iter().find(|name| name.eq_ignore_ascii_case(family) || legacy.is_some_and(|legacy| name.eq_ignore_ascii_case(legacy)))
}

fn collect(presentation: &Presentation) -> (Vec<FontPart>, Vec<(String, &'static str)>) {
    let names = named_fonts(presentation);
    let mut fonts = Vec::<FontPart>::new();
    let mut skipped = Vec::<(String, &'static str)>::new();
    for used in rendered_faces(presentation) {
        let Some(family) = named_face(&names, &used.face).cloned() else { continue };
        let bold = used.face.weight >= 600.0;
        let italic = used.face.italic;
        if fonts.iter().any(|font| font.family.eq_ignore_ascii_case(&family) && font.bold == bold && font.italic == italic) {
            continue;
        }
        let glyphs = (!presentation.embed_all_characters).then_some(&used.glyphs);
        let result = deckcraft_fonts::embed::prepare(&used.face, glyphs).and_then(|prepared| deckcraft_fonts::embed::eot(&prepared.data));
        match result {
            Ok(bytes) => fonts.push(FontPart { family, bold, italic, bytes }),
            Err(reason) => {
                if !skipped.iter().any(|(name, _)| name.eq_ignore_ascii_case(&family)) {
                    skipped.push((family, reason.reason()));
                }
            }
        }
    }
    (fonts, skipped)
}

/// A presentation ready for a PowerPoint save, with fonts embedded or removed as requested.
pub(crate) fn for_saving(presentation: &Presentation) -> Cow<'_, Presentation> {
    if !presentation.embed_fonts {
        if presentation.embedded_fonts.is_empty() {
            clear_report();
            return Cow::Borrowed(presentation);
        }
        let mut copy = presentation.clone();
        copy.embedded_fonts.clear();
        clear_report();
        return Cow::Owned(copy);
    }
    let (fonts, mut skipped) = collect(presentation);
    let named = named_fonts(presentation);
    let mut copy = presentation.clone();
    let mut list: Vec<EmbeddedFont> = presentation
        .embedded_fonts
        .iter()
        .filter(|font| !fonts.iter().any(|generated| generated.family.eq_ignore_ascii_case(font.typeface.trim())))
        .filter(|font| named.iter().any(|name| name.eq_ignore_ascii_case(font.typeface.trim())))
        .cloned()
        .collect();
    let mut bytes = 0usize;
    let mut count = list.iter().map(|font| font.faces().iter().flatten().count()).sum::<usize>();
    for font in fonts {
        if count >= MAX_FACES || bytes.saturating_add(font.bytes.len()) > MAX_FONT_BYTES {
            skipped.push((font.family, "the document's font embedding limit was reached"));
            continue;
        }
        let Some(id) = copy.add_media("font.fntdata", "application/x-fontdata", font.bytes.clone()) else {
            skipped.push((font.family, "there isn't room for another media item"));
            continue;
        };
        bytes = bytes.saturating_add(font.bytes.len());
        count += 1;
        let index = match list.iter().position(|entry| entry.typeface.eq_ignore_ascii_case(&font.family)) {
            Some(index) => index,
            None => {
                list.push(EmbeddedFont { typeface: font.family.clone(), ..Default::default() });
                list.len() - 1
            }
        };
        let Some(entry) = list.get_mut(index) else { continue };
        match (font.bold, font.italic) {
            (false, false) => entry.regular = Some(id),
            (true, false) => entry.bold = Some(id),
            (false, true) => entry.italic = Some(id),
            (true, true) => entry.bold_italic = Some(id),
        }
    }
    copy.embedded_fonts = list;
    if let Ok(mut report) = REPORT.lock() {
        *report = skipped;
    }
    Cow::Owned(copy)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::*;

    #[test]
    fn enabled_font_is_added_as_readable_eot_media() {
        let mut presentation = Presentation::default();
        let slide = Arc::make_mut(&mut presentation.slides[0]);
        let mut body = deckcraft_model::text::TextBody::from_text("Embedded font");
        body.paragraphs[0].runs[0].props.font = Some(deckcraft_fonts::LAST_RESORT_FAMILY.into());
        slide.shapes[0].text = Some(body);
        presentation.embed_fonts = true;

        let saved = for_saving(&presentation);
        let font = saved.embedded_fonts.first().expect("a permitted used font is present");
        let media = saved.media(font.regular.expect("the regular face is embedded")).expect("font media exists");
        assert_eq!(media.content_type, "application/x-fontdata");
        assert!(deckcraft_fonts::embedded_sfnt(&media.data).is_some());

        let bytes = crate::cmd::file::save_bytes(&presentation, "pptx").expect("the presentation can be saved to PPTX");
        let roundtrip = deckcraft_pptx::import(&bytes).expect("the saved PPTX can be reopened");
        assert!(roundtrip.embed_fonts);
        assert_eq!(roundtrip.embedded_fonts.len(), 1);
        let id = roundtrip.embedded_fonts[0].regular.expect("the embedded font has a regular face");
        let data = &roundtrip.media(id).expect("font part is in the package").data;
        assert!(deckcraft_fonts::embedded_sfnt(data).is_some());
    }
}
