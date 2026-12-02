//! Temporary download of missing document fonts for the browser build.
//!
//! Browsers do not let a web app install or remove operating-system font files. This loader fetches
//! open font files from Google Fonts with `no-store` and keeps their bytes only in the WebAssembly
//! font database, where closing the tab releases them.

use std::cell::Cell;
use std::collections::{HashSet, VecDeque};
use std::rc::Rc;

use js_sys::Uint8Array;
use wasm_bindgen::JsCast as _;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestInit, Response};

const GOOGLE_FONTS_API: &str = "https://api.github.com/repos/google/fonts/contents";
const MAX_TAB_FONT_BYTES: usize = 64 * 1024 * 1024;
const MAX_FONT_FILE_BYTES: usize = 32 * 1024 * 1024;
const MAX_FONT_FAMILIES_PER_TAB: usize = 24;

/// Queues each missing family once and loads one family at a time to keep temporary memory bounded.
#[derive(Default)]
pub struct FontDownloads {
    requested: HashSet<String>,
    queue: VecDeque<String>,
    in_flight: Rc<Cell<bool>>,
    downloaded_bytes: Rc<Cell<usize>>,
}

impl FontDownloads {
    /// Start downloading newly used families and clear missing-font notices for the active document
    /// after its requested family becomes available.
    pub fn sync(&mut self, app: &mut deckcraft_ui_egui::SlideApp, ctx: &egui::Context) {
        let db = deckcraft_fonts::FontDb::global();
        'documents: for document in app.session.documents() {
            for family in &document.missing_fonts {
                if self.requested.len() >= MAX_FONT_FAMILIES_PER_TAB {
                    break 'documents;
                }
                if !db.has_family(family) && self.requested.insert(family.to_lowercase()) {
                    self.queue.push_back(family.clone());
                }
            }
        }
        if let Some(document) = app.session.active_mut() {
            document.missing_fonts.retain(|family| !db.has_family(family));
        }

        if self.in_flight.get() {
            return;
        }
        let remaining = MAX_TAB_FONT_BYTES.saturating_sub(self.downloaded_bytes.get());
        if remaining == 0 {
            self.queue.clear();
            return;
        }
        let Some(family) = self.queue.pop_front() else { return };

        self.in_flight.set(true);
        let in_flight = Rc::clone(&self.in_flight);
        let downloaded_bytes = Rc::clone(&self.downloaded_bytes);
        let repaint = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            match download_google_font(&family, remaining).await {
                Ok((faces, bytes)) => {
                    if faces > 0 {
                        downloaded_bytes.set(downloaded_bytes.get().saturating_add(bytes));
                        log::info!("temporarily loaded {family} from Google Fonts ({faces} faces)");
                    }
                }
                Err(error) => log::debug!("could not temporarily load {family}: {error}"),
            }
            in_flight.set(false);
            repaint.request_repaint();
        });
    }
}

async fn download_google_font(family: &str, remaining: usize) -> Result<(usize, usize), String> {
    let slug: String = family.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    if slug.is_empty() {
        return Err("font family has no searchable characters".into());
    }

    for collection in ["ofl", "apache"] {
        let url = format!("{GOOGLE_FONTS_API}/{collection}/{slug}?ref=main");
        let (status, body) = response_text(&url).await?;
        if status == 404 {
            continue;
        }
        if status != 200 {
            return Err(format!("font catalogue returned HTTP {status}"));
        }

        let files = ttf_files(&body)?;
        let mut used = 0usize;
        let mut added_faces = 0usize;
        for file in files {
            if file.bytes > MAX_FONT_FILE_BYTES || file.bytes > remaining.saturating_sub(used) {
                continue;
            }
            let bytes = response_bytes(&file.url).await?;
            if bytes.len() > MAX_FONT_FILE_BYTES || bytes.len() > remaining.saturating_sub(used) {
                continue;
            }
            let file_size = bytes.len();
            let faces = deckcraft_fonts::FontDb::global().add_font(bytes);
            if faces > 0 {
                added_faces = added_faces.saturating_add(faces);
                used = used.saturating_add(file_size);
            }
        }
        if deckcraft_fonts::FontDb::global().has_family(family) {
            return Ok((added_faces, used));
        }
    }

    Err("family is not available as a supported Google Font".into())
}

struct RemoteFont {
    url: String,
    bytes: usize,
}

fn ttf_files(body: &str) -> Result<Vec<RemoteFont>, String> {
    let entries: Vec<serde_json::Value> = serde_json::from_str(body).map_err(|error| format!("invalid font catalogue response: {error}"))?;
    let files = entries
        .iter()
        .filter_map(|entry| {
            let name = entry.get("name")?.as_str()?;
            if !name.to_ascii_lowercase().ends_with(".ttf") {
                return None;
            }
            let url = entry.get("download_url")?.as_str()?;
            if !url.starts_with("https://raw.githubusercontent.com/google/fonts/") {
                return None;
            }
            let bytes = usize::try_from(entry.get("size")?.as_u64()?).ok()?;
            Some(RemoteFont { url: url.to_owned(), bytes })
        })
        .take(64)
        .collect();
    Ok(files)
}

fn request(url: &str) -> Result<Request, String> {
    let options = RequestInit::new();
    options.set_method("GET");
    options.set_mode(web_sys::RequestMode::Cors);
    options.set_cache(web_sys::RequestCache::NoStore);
    Request::new_with_str_and_init(url, &options).map_err(js_error)
}

async fn fetch_response(url: &str) -> Result<Response, String> {
    let window = web_sys::window().ok_or_else(|| "browser window is unavailable".to_owned())?;
    let request = request(url)?;
    JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(js_error)?
        .dyn_into::<Response>()
        .map_err(js_error)
}

async fn response_text(url: &str) -> Result<(u16, String), String> {
    let response = fetch_response(url).await?;
    let status = response.status();
    let text = JsFuture::from(response.text().map_err(js_error)?).await.map_err(js_error)?;
    let text = text.as_string().ok_or_else(|| "font catalogue response was not text".to_owned())?;
    Ok((status, text))
}

async fn response_bytes(url: &str) -> Result<Vec<u8>, String> {
    let response = fetch_response(url).await?;
    if !response.ok() {
        return Err(format!("font download returned HTTP {}", response.status()));
    }
    let buffer = JsFuture::from(response.array_buffer().map_err(js_error)?).await.map_err(js_error)?;
    Ok(Uint8Array::new(&buffer).to_vec())
}

fn js_error(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}
