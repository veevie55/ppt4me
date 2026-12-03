//! Sharing-link downloads and OAuth for supported cloud providers.

use std::sync::Arc;
use std::time::Duration;

use crate::SlideApp;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CloudProvider {
    GoogleDrive,
    OneDrive,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudFileSource {
    pub provider: CloudProvider,
    pub id: String,
    pub mime_type: Option<String>,
    pub drive_id: Option<String>,
    pub parent_id: Option<String>,
    pub e_tag: Option<String>,
    pub version: Option<String>,
    pub resource_key: Option<String>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudListFile {
    pub name: String,
    pub url: String,
    pub source: CloudFileSource,
    #[cfg(not(target_arch = "wasm32"))]
    #[serde(skip)]
    pub(crate) onedrive_item: Option<OneDriveItem>,
}

/// The HTTPS source associated with a presentation adopted from a cloud share link.
#[derive(Clone)]
pub(crate) struct CloudFileReference {
    pub(crate) url: String,
    pub(crate) name: String,
    pub(crate) format: String,
    pub(crate) vba_project: Option<Vec<u8>>,
    pub(crate) source: Option<CloudFileSource>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) onedrive_item: Option<OneDriveItem>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudSaveReceipt {
    pub name: String,
    pub url: Option<String>,
    pub created_copy: bool,
    #[serde(default)]
    pub source: Option<CloudFileSource>,
    #[cfg(not(target_arch = "wasm32"))]
    #[serde(skip)]
    pub(crate) onedrive_item: Option<OneDriveItem>,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub(crate) struct OneDriveItem {
    pub(crate) id: String,
    pub(crate) drive_id: String,
    pub(crate) parent_id: Option<String>,
    pub(crate) e_tag: Option<String>,
    pub(crate) name: String,
}

/// Snapshot held until the provider confirms an asynchronous upload.
pub(crate) struct CloudSavePending {
    pub(crate) uid: u64,
    pub(crate) name: String,
    pub(crate) format: String,
    pub(crate) snapshot: Arc<deckcraft_model::Presentation>,
}

pub(crate) fn cloud_save_format(name: &str) -> Option<&'static str> {
    let ext = name.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase())?;
    match ext.as_str() {
        // Google Drive desktop may expose a native Google Slides file with the `.gslides`
        // suffix. We edit its exported PPTX bytes and let the Drive bridge save it as Slides.
        "gslides" => Some("pptx"),
        "ppt" => Some("pptx"),
        "pps" => Some("ppsx"),
        "pptx" => Some("pptx"),
        "pptm" => Some("pptm"),
        "ppsx" => Some("ppsx"),
        "ppsm" => Some("ppsm"),
        "potx" => Some("potx"),
        "potm" => Some("potm"),
        _ => None,
    }
}

fn cloud_output_name(name: &str, format: &str) -> String {
    let stem = name.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(name);
    format!("{stem}.{format}")
}

#[cfg(not(target_arch = "wasm32"))]
fn office_mime(format: &str) -> Option<&'static str> {
    match format {
        "pptx" => Some("application/vnd.openxmlformats-officedocument.presentationml.presentation"),
        "pptm" => Some("application/vnd.ms-powerpoint.presentation.macroEnabled.12"),
        "ppsx" => Some("application/vnd.openxmlformats-officedocument.presentationml.slideshow"),
        "ppsm" => Some("application/vnd.ms-powerpoint.slideshow.macroEnabled.12"),
        "potx" => Some("application/vnd.openxmlformats-officedocument.presentationml.template"),
        "potm" => Some("application/vnd.ms-powerpoint.template.macroEnabled.12"),
        _ => None,
    }
}

/// Whether `url` is an HTTPS sharing link from a supported provider.
pub fn is_supported_share_url(url: &str) -> bool {
    let Some((scheme, rest)) = url.trim().split_once("://") else { return false };
    if !scheme.eq_ignore_ascii_case("https") {
        return false;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default().to_ascii_lowercase();
    if host.contains('@') || host.contains(':') {
        return false;
    }
    host == "drive.google.com" || host == "docs.google.com" || host == "1drv.ms" || host == "onedrive.live.com" || host.ends_with(".sharepoint.com")
}

#[cfg(test)]
mod tests {
    use super::{cloud_output_name, cloud_save_format};

    #[test]
    fn maps_legacy_powerpoint_cloud_saves_to_new_modern_files() {
        assert_eq!(cloud_save_format("deck.ppt"), Some("pptx"));
        assert_eq!(cloud_output_name("deck.ppt", "pptx"), "deck.pptx");
        assert_eq!(cloud_save_format("show.pps"), Some("ppsx"));
        assert_eq!(cloud_output_name("show.pps", "ppsx"), "show.ppsx");
    }

    #[test]
    fn maps_google_slides_shortcut_names_to_the_editable_pptx_representation() {
        assert_eq!(cloud_save_format("deck.gslides"), Some("pptx"));
        assert_eq!(cloud_output_name("deck.gslides", "pptx"), "deck.pptx");
    }

    #[test]
    fn accepts_the_supported_office_cloud_formats() {
        for (name, format) in [
            ("deck.pptx", "pptx"),
            ("deck.pptm", "pptm"),
            ("show.ppsx", "ppsx"),
            ("show.ppsm", "ppsm"),
            ("template.potx", "potx"),
            ("template.potm", "potm"),
        ] {
            assert_eq!(cloud_save_format(name), Some(format));
        }
        assert_eq!(cloud_save_format("readme.pdf"), None);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn google_file_id(url: &str) -> Option<String> {
    fn valid_id(value: &str) -> Option<String> {
        (!value.is_empty() && value.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))).then(|| value.to_owned())
    }

    let path = url.split_once("://")?.1.split(['?', '#']).next()?.split_once('/')?.1;
    let segments: Vec<_> = path.split('/').filter(|part| !part.is_empty()).collect();
    if let Some(index) = segments.iter().position(|part| *part == "d")
        && let Some(id) = segments.get(index + 1).and_then(|id| valid_id(id))
    {
        return Some(id);
    }
    let query = url.split_once('?')?.1.split('#').next().unwrap_or_default();
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == "id").then(|| valid_id(value)).flatten()
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn download_url(url: &str) -> Result<String, String> {
    if !is_supported_share_url(url) {
        return Err("Enter an HTTPS sharing link from Google Drive or OneDrive.".into());
    }
    let host = url.split_once("://").map(|(_, rest)| rest.split(['/', '?', '#']).next().unwrap_or_default().to_ascii_lowercase()).unwrap_or_default();
    if host == "drive.google.com" || host == "docs.google.com" {
        let id = google_file_id(url).ok_or_else(|| "That Google Drive link does not contain a file ID.".to_owned())?;
        if host == "docs.google.com" && url.contains("/presentation/d/") {
            return Ok(format!("https://docs.google.com/presentation/d/{id}/export/pptx"));
        }
        return Ok(format!("https://drive.google.com/uc?export=download&id={id}"));
    }
    let share_id = base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, url.as_bytes());
    Ok(format!("https://api.onedrive.com/v1.0/shares/u!{share_id}/root/content"))
}

#[cfg(not(target_arch = "wasm32"))]
fn disposition_filename(header: &str) -> Option<String> {
    header.split(';').find_map(|parameter| {
        parameter
            .trim()
            .strip_prefix("filename=")
            .map(|value| value.trim_matches('"').to_owned())
            .filter(|name| !name.trim().is_empty() && !name.contains(['/', '\\']))
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn download(url: &str) -> Result<(String, Vec<u8>), String> {
    let target = download_url(url)?;
    let config = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).build();
    let agent = ureq::Agent::new_with_config(config);
    let mut response = agent.get(&target).call().map_err(|error| format!("Could not download the shared presentation: {error}"))?;
    let name = response
        .headers()
        .get("content-disposition")
        .and_then(|header| header.to_str().ok())
        .and_then(disposition_filename)
        .unwrap_or_else(|| "cloud-presentation.pptx".into());
    let bytes = response.body_mut().read_to_vec().map_err(|error| format!("Could not read the shared presentation: {error}"))?;
    if bytes.is_empty() {
        return Err("The shared link returned an empty file.".into());
    }
    if String::from_utf8_lossy(bytes.get(..512).unwrap_or(bytes.as_slice())).to_ascii_lowercase().contains("<html") {
        return Err("The link returned a sign-in or confirmation page. Use a public share link or choose Sign in and open.".into());
    }
    Ok((name, bytes))
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy)]
enum Provider {
    Google,
    Microsoft,
}

#[cfg(not(target_arch = "wasm32"))]
fn provider(url: &str) -> Option<Provider> {
    let host = url.split_once("://")?.1.split(['/', '?', '#']).next()?.to_ascii_lowercase();
    if host == "drive.google.com" || host == "docs.google.com" {
        Some(Provider::Google)
    } else if host == "1drv.ms" || host == "onedrive.live.com" || host.ends_with(".sharepoint.com") {
        Some(Provider::Microsoft)
    } else {
        None
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn onedrive_item_from_metadata(metadata: &serde_json::Value) -> Option<OneDriveItem> {
    let item = metadata.get("remoteItem").unwrap_or(metadata);
    let drive_id = item.pointer("/parentReference/driveId").or_else(|| metadata.pointer("/parentReference/driveId"))?.as_str()?;
    let id = item.get("id").or_else(|| metadata.get("id"))?.as_str()?;
    let name = item.get("name").or_else(|| metadata.get("name"))?.as_str()?;
    let parent_id = item
        .pointer("/parentReference/id")
        .or_else(|| metadata.pointer("/parentReference/id"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let e_tag = item
        .get("eTag")
        .or_else(|| metadata.get("eTag"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    Some(OneDriveItem { id: id.to_owned(), drive_id: drive_id.to_owned(), parent_id, e_tag, name: name.to_owned() })
}

#[cfg(not(target_arch = "wasm32"))]
fn list_cloud_files(provider: Provider, token: &str) -> Result<Vec<CloudListFile>, String> {
    let agent = ureq::Agent::new_with_config(ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).build());
    let authorization = format!("Bearer {token}");
    match provider {
        Provider::Google => {
            let mut url = url::Url::parse("https://www.googleapis.com/drive/v3/files").map_err(|error| error.to_string())?;
            url.query_pairs_mut()
                .append_pair("q", "'root' in parents and trashed = false")
                .append_pair("spaces", "drive")
                .append_pair("pageSize", "100")
                .append_pair("orderBy", "name")
                .append_pair("fields", "files(id,name,mimeType)");
            let mut response = agent
                .get(url.as_str())
                .header("Authorization", &authorization)
                .call()
                .map_err(|error| format!("Google Drive could not list presentations: {error}"))?;
            let body = response.body_mut().read_to_string().map_err(|error| format!("Could not read the Google Drive file list: {error}"))?;
            let value: serde_json::Value = serde_json::from_str(&body).map_err(|error| format!("Google Drive returned an invalid file list: {error}"))?;
            let files = value.get("files").and_then(serde_json::Value::as_array).ok_or("Google Drive returned no file list.")?;
            let mut results = Vec::new();
            for file in files {
                let Some(id) = file.get("id").and_then(serde_json::Value::as_str) else { continue };
                let Some(mut name) = file.get("name").and_then(serde_json::Value::as_str).map(str::to_owned) else { continue };
                let is_slides = file.get("mimeType").and_then(serde_json::Value::as_str) == Some("application/vnd.google-apps.presentation");
                if is_slides && cloud_save_format(&name).is_none() {
                    name.push_str(".gslides");
                }
                if cloud_save_format(&name).is_none() {
                    continue;
                }
                let url = if is_slides {
                    format!("https://docs.google.com/presentation/d/{id}/edit")
                } else {
                    format!("https://drive.google.com/file/d/{id}/view")
                };
                results.push(CloudListFile {
                    name,
                    url,
                    source: CloudFileSource {
                        provider: CloudProvider::GoogleDrive,
                        id: id.to_owned(),
                        mime_type: file.get("mimeType").and_then(serde_json::Value::as_str).map(str::to_owned),
                        drive_id: None,
                        parent_id: None,
                        e_tag: None,
                        version: file.get("version").and_then(serde_json::Value::as_str).map(str::to_owned),
                        resource_key: None,
                    },
                    onedrive_item: None,
                });
            }
            Ok(results)
        }
        Provider::Microsoft => {
            let mut url = url::Url::parse("https://graph.microsoft.com/v1.0/me/drive/root/children").map_err(|error| error.to_string())?;
            url.query_pairs_mut().append_pair("$top", "100").append_pair("$select", "id,name,file,folder,webUrl,parentReference,eTag");
            let mut response = agent
                .get(url.as_str())
                .header("Authorization", &authorization)
                .call()
                .map_err(|error| format!("OneDrive could not list presentations: {error}"))?;
            let body = response.body_mut().read_to_string().map_err(|error| format!("Could not read the OneDrive file list: {error}"))?;
            let value: serde_json::Value = serde_json::from_str(&body).map_err(|error| format!("OneDrive returned an invalid file list: {error}"))?;
            let files = value.get("value").and_then(serde_json::Value::as_array).ok_or("OneDrive returned no file list.")?;
            let mut results = Vec::new();
            for file in files {
                if file.get("file").is_none() {
                    continue;
                }
                let Some(name) = file.get("name").and_then(serde_json::Value::as_str) else { continue };
                if cloud_save_format(name).is_none() {
                    continue;
                }
                let Some(item) = onedrive_item_from_metadata(file) else { continue };
                let url = file
                    .get("webUrl")
                    .and_then(serde_json::Value::as_str)
                    .filter(|url| is_supported_share_url(url))
                    .unwrap_or_default()
                    .to_owned();
                results.push(CloudListFile {
                    name: name.to_owned(),
                    url,
                    source: CloudFileSource {
                        provider: CloudProvider::OneDrive,
                        id: item.id.clone(),
                        mime_type: file.pointer("/file/mimeType").and_then(serde_json::Value::as_str).map(str::to_owned),
                        drive_id: Some(item.drive_id.clone()),
                        parent_id: item.parent_id.clone(),
                        e_tag: item.e_tag.clone(),
                        version: None,
                        resource_key: None,
                    },
                    onedrive_item: Some(item),
                });
            }
            Ok(results)
        }
    }
}

/// Start an OAuth upload for a cloud-backed document.
pub(crate) fn save_to_cloud(
    app: &mut SlideApp,
    uid: u64,
    snapshot: Arc<deckcraft_model::Presentation>,
    remote: CloudFileReference,
    bytes: Vec<u8>,
) -> Result<(), String> {
    if bytes.is_empty() {
        return Err("There is no presentation data to save.".into());
    }
    if bytes.len() > 262_144_000 {
        return Err("This file exceeds the provider upload limit of 250 MB.".into());
    }
    let format = cloud_save_format(&remote.name)
        .or_else(|| match remote.format.as_str() {
            "pptx" | "pptm" | "ppsx" | "ppsm" | "potx" | "potm" => Some(remote.format.as_str()),
            _ => None,
        })
        .ok_or_else(|| {
            "Cloud save supports .pptx, .pptm, .ppsx, .ppsm, .potx, and .potm. Legacy .ppt and .pps files save as new .pptx and .ppsx files."
                .to_owned()
        })?
        .to_owned();
    let output_name = cloud_output_name(&remote.name, &format);
    let pending = CloudSavePending { uid, name: output_name.clone(), format: format.clone(), snapshot };
    let status_name = remote.name.clone();
    #[cfg(not(target_arch = "wasm32"))]
    {
        if app.cloud_save_result.is_some() {
            return Err("Another cloud save is still in progress.".into());
        }
        let ctx = app.cloud_open_ctx.clone().ok_or_else(|| "The sign-in window is not ready. Try saving again.".to_owned())?;
        let provider = if remote.onedrive_item.is_some() {
            Provider::Microsoft
        } else {
            provider(&remote.url).ok_or_else(|| "That link is not supported for cloud saving.".to_owned())?
        };
        let client_id = match provider {
            Provider::Google => app.cloud_oauth.google_client_id.trim(),
            Provider::Microsoft => app.cloud_oauth.microsoft_client_id.trim(),
        };
        if client_id.is_empty() {
            return Err("Set the provider OAuth client ID in Preferences before saving to the cloud.".into());
        }
        let url = remote.url.clone();
        let source_name = remote.name.clone();
        let output_format = format.clone();
        let onedrive_item = remote.onedrive_item.clone();
        let upload_bytes = bytes;
        let scope = match provider {
            Provider::Google => "https://www.googleapis.com/auth/drive",
            Provider::Microsoft => "Files.ReadWrite.All User.Read offline_access",
        };
        let (authorize_url, receiver) = begin_native_oauth(provider, client_id.to_owned(), scope, move |token| {
            upload_with_token(&url, provider, token, &source_name, &output_name, &output_format, &upload_bytes, onedrive_item.as_ref())
        })?;
        app.cloud_save_result = Some((pending, receiver));
        app.set_status(format!("Sign in to save {status_name} to the cloud…"));
        ctx.open_url(egui::OpenUrl::new_tab(authorize_url));
    }
    #[cfg(target_arch = "wasm32")]
    {
        if app.cloud_save_pending.is_some() {
            return Err("Another cloud save is still in progress.".into());
        }
        let Some(service) = app.services.cloud_open.as_mut() else {
            return Err("Cloud saving is unavailable in this browser.".into());
        };
        (service.save)(remote.url, remote.source, app.cloud_oauth.clone(), output_name, bytes);
        app.cloud_save_pending = Some(pending);
        app.set_status(format!("Signing in to save {status_name} to the cloud…"));
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
fn authenticated_download_url(url: &str, provider: Provider) -> Result<String, String> {
    match provider {
        Provider::Google => {
            let id = google_file_id(url).ok_or_else(|| "That Google Drive link does not contain a file ID.".to_owned())?;
            if url.contains("docs.google.com/presentation/d/") {
                Ok(format!(
                    "https://www.googleapis.com/drive/v3/files/{id}/export?mimeType=application%2Fvnd.openxmlformats-officedocument.presentationml.presentation"
                ))
            } else {
                Ok(format!("https://www.googleapis.com/drive/v3/files/{id}?alt=media"))
            }
        }
        Provider::Microsoft => {
            let share_id = base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, url.as_bytes());
            Ok(format!("https://graph.microsoft.com/v1.0/shares/u!{share_id}/driveItem/content"))
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn download_with_token(url: &str, provider: Provider, token: &str) -> Result<(String, Vec<u8>), String> {
    let config = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).build();
    let agent = ureq::Agent::new_with_config(config);
    let (target, google_name) = if matches!(provider, Provider::Google) {
        let id = google_file_id(url).ok_or_else(|| "That Google Drive link does not contain a file ID.".to_owned())?;
        let metadata_url = format!("https://www.googleapis.com/drive/v3/files/{id}?fields=name,mimeType");
        let mut metadata_response = agent
            .get(&metadata_url)
            .header("Authorization", &format!("Bearer {token}"))
            .call()
            .map_err(|error| format!("Google Drive could not open this file: {error}"))?;
        let metadata_body =
            metadata_response.body_mut().read_to_string().map_err(|error| format!("Could not read Google Drive file information: {error}"))?;
        let metadata: serde_json::Value =
            serde_json::from_str(&metadata_body).map_err(|error| format!("Google Drive returned invalid file information: {error}"))?;
        let name = metadata.get("name").and_then(serde_json::Value::as_str).unwrap_or("cloud-presentation");
        let is_slides = metadata.get("mimeType").and_then(serde_json::Value::as_str) == Some("application/vnd.google-apps.presentation");
        let target = if is_slides {
            format!(
                "https://www.googleapis.com/drive/v3/files/{id}/export?mimeType=application%2Fvnd.openxmlformats-officedocument.presentationml.presentation"
            )
        } else {
            format!("https://www.googleapis.com/drive/v3/files/{id}?alt=media")
        };
        (target, Some((name.to_owned(), is_slides)))
    } else {
        (authenticated_download_url(url, provider)?, None)
    };
    let mut response = agent
        .get(&target)
        .header("Authorization", &format!("Bearer {token}"))
        .call()
        .map_err(|error| format!("The signed-in account could not download this file: {error}"))?;
    let name = response
        .headers()
        .get("content-disposition")
        .and_then(|header| header.to_str().ok())
        .and_then(disposition_filename)
        .or_else(|| google_name.as_ref().map(|(name, _)| name.clone()))
        .unwrap_or_else(|| "cloud-presentation.pptx".into());
    let name = if google_name.as_ref().is_some_and(|(_, is_slides)| *is_slides) && !name.to_ascii_lowercase().ends_with(".pptx") {
        format!("{name}.pptx")
    } else {
        name
    };
    let bytes = response.body_mut().read_to_vec().map_err(|error| format!("Could not read the signed-in file: {error}"))?;
    if bytes.is_empty() {
        return Err("The signed-in file returned an empty download.".into());
    }
    if String::from_utf8_lossy(bytes.get(..512).unwrap_or(bytes.as_slice())).to_ascii_lowercase().contains("<html") {
        return Err("The provider returned a web page instead of the presentation. Check the share link and OAuth permissions.".into());
    }
    Ok((name, bytes))
}

#[cfg(not(target_arch = "wasm32"))]
fn download_onedrive_item(token: &str, item: &OneDriveItem) -> Result<(String, Vec<u8>, OneDriveItem), String> {
    let agent = ureq::Agent::new_with_config(ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).build());
    let authorization = format!("Bearer {token}");
    let metadata_url = onedrive_item_endpoint(item, "?$select=id,name,file,parentReference,eTag,webUrl");
    let mut response = agent
        .get(&metadata_url)
        .header("Authorization", &authorization)
        .call()
        .map_err(|error| format!("OneDrive could not open this presentation: {error}"))?;
    let body = response.body_mut().read_to_string().map_err(|error| format!("Could not read OneDrive file information: {error}"))?;
    let metadata: serde_json::Value = serde_json::from_str(&body).map_err(|error| format!("OneDrive returned invalid file information: {error}"))?;
    if metadata.get("file").is_none() {
        return Err("The OneDrive item is not a presentation file.".into());
    }
    let current = onedrive_item_with_fallback(&metadata, item);
    if cloud_save_format(&current.name).is_none() {
        return Err("This OneDrive file type is not supported as a presentation.".into());
    }
    let content_url = onedrive_item_endpoint(&current, "/content");
    let mut response = agent
        .get(&content_url)
        .header("Authorization", &authorization)
        .call()
        .map_err(|error| format!("OneDrive could not download this presentation: {error}"))?;
    let bytes = response.body_mut().read_to_vec().map_err(|error| format!("Could not read the OneDrive presentation: {error}"))?;
    if bytes.is_empty() {
        return Err("OneDrive returned an empty presentation.".into());
    }
    if String::from_utf8_lossy(bytes.get(..512).unwrap_or(bytes.as_slice())).to_ascii_lowercase().contains("<html") {
        return Err("OneDrive returned a web page instead of the presentation. Check your account permissions.".into());
    }
    Ok((current.name.clone(), bytes, current))
}

#[cfg(not(target_arch = "wasm32"))]
fn upload_with_token(
    url: &str,
    provider: Provider,
    token: &str,
    source_name: &str,
    output_name: &str,
    output_format: &str,
    bytes: &[u8],
    onedrive_item: Option<&OneDriveItem>,
) -> Result<CloudSaveReceipt, String> {
    let config = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(120))).build();
    let agent = ureq::Agent::new_with_config(config);
    let authorization = format!("Bearer {token}");
    if let Some(item) = onedrive_item {
        return upload_onedrive_item_with_token(&agent, &authorization, item, output_name, output_format, bytes);
    }
    match provider {
        Provider::Google => {
            let id = google_file_id(url).ok_or_else(|| "That Google Drive link does not contain a file ID.".to_owned())?;
            let metadata_url = format!(
                "https://www.googleapis.com/drive/v3/files/{id}?supportsAllDrives=true&fields=name,mimeType,parents,webViewLink,capabilities(canEdit,canModifyContent)"
            );
            let mut response = agent
                .get(&metadata_url)
                .header("Authorization", &authorization)
                .call()
                .map_err(|error| format!("Google Drive could not verify this file or your access: {error}"))?;
            let body = response.body_mut().read_to_string().map_err(|error| format!("Could not read Google Drive file permissions: {error}"))?;
            let metadata: serde_json::Value =
                serde_json::from_str(&body).map_err(|error| format!("Google Drive returned invalid file information: {error}"))?;
            let editable = metadata.pointer("/capabilities/canEdit").and_then(serde_json::Value::as_bool) == Some(true)
                && metadata.pointer("/capabilities/canModifyContent").and_then(serde_json::Value::as_bool) == Some(true);
            if !editable {
                return Err("This Google Drive link does not grant edit access to the signed-in account.".into());
            }
            let source_ext = metadata.get("name").and_then(serde_json::Value::as_str).unwrap_or(source_name);
            let format = output_format;
            let is_legacy = matches!(source_ext.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()).as_deref(), Some("ppt" | "pps"));
            let mime_type = metadata.get("mimeType").and_then(serde_json::Value::as_str).unwrap_or_default();
            let google_slides = mime_type == "application/vnd.google-apps.presentation";
            let parents =
                metadata.get("parents").and_then(serde_json::Value::as_array).and_then(|parents| parents.first()).and_then(serde_json::Value::as_str);

            if is_legacy {
                let create_mime = office_mime(format).ok_or_else(|| "That PowerPoint format cannot be saved to Google Drive.".to_owned())?;
                let mut file = serde_json::json!({"name": output_name, "mimeType": create_mime});
                if let Some(parent) = parents {
                    file["parents"] = serde_json::json!([parent]);
                }
                let content_type = office_mime(format).ok_or_else(|| "That PowerPoint format cannot be saved to Google Drive.".to_owned())?;
                return create_google_file(&agent, &authorization, file, content_type, bytes);
            }

            let expected_mime = office_mime(format).ok_or_else(|| "That PowerPoint format cannot be saved to Google Drive.".to_owned())?;
            if google_slides && format != "pptx" {
                return Err("Google Slides must be saved from a .pptx export.".into());
            }
            if !google_slides && mime_type != expected_mime {
                return Err(format!(
                    "The Google Drive file is {mime_type}, but its .{format} extension needs {expected_mime}. The original was left unchanged."
                ));
            }
            let upload_url = format!("https://www.googleapis.com/upload/drive/v3/files/{id}?uploadType=resumable&supportsAllDrives=true");
            let mut session_request = agent
                .patch(&upload_url)
                .header("Authorization", &authorization)
                .header("X-Upload-Content-Type", expected_mime)
                .header("X-Upload-Content-Length", &bytes.len().to_string());
            let session = if google_slides {
                let metadata = serde_json::json!({"mimeType": "application/vnd.google-apps.presentation"});
                let body = serde_json::to_vec(&metadata).map_err(|error| format!("Could not encode Google Slides upload metadata: {error}"))?;
                session_request = session_request.header("Content-Type", "application/json; charset=UTF-8");
                session_request.send(&body[..])
            } else {
                session_request.send_empty()
            }
            .map_err(|error| format!("Could not start the Google Drive upload: {error}"))?;
            let session_url = session
                .headers()
                .get("location")
                .and_then(|value| value.to_str().ok())
                .ok_or_else(|| "Google Drive did not return a resumable upload URL.".to_owned())?;
            let parsed = url::Url::parse(session_url).map_err(|error| format!("Google Drive returned an invalid upload URL: {error}"))?;
            if parsed.scheme() != "https" || parsed.host_str() != Some("www.googleapis.com") {
                return Err("Google Drive returned an unexpected upload URL.".into());
            }
            agent
                .put(session_url)
                .header("Authorization", &authorization)
                .header("Content-Type", expected_mime)
                .send(bytes)
                .map_err(|error| format!("Could not write the shared file. Check that its link grants edit access: {error}"))?;
            let saved_name = if google_slides { source_ext } else { output_name };
            Ok(CloudSaveReceipt { name: saved_name.to_owned(), url: None, created_copy: false, source: None, onedrive_item: None })
        }
        Provider::Microsoft => {
            use base64::Engine as _;
            let share_id = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(url.as_bytes());
            let metadata_url = format!("https://graph.microsoft.com/v1.0/shares/u!{share_id}/driveItem");
            let mut response = agent
                .get(&metadata_url)
                .header("Authorization", &authorization)
                .call()
                .map_err(|error| format!("OneDrive could not verify this file or your access: {error}"))?;
            let body = response.body_mut().read_to_string().map_err(|error| format!("Could not read OneDrive file information: {error}"))?;
            let metadata: serde_json::Value =
                serde_json::from_str(&body).map_err(|error| format!("OneDrive returned invalid file information: {error}"))?;
            let item = metadata.get("remoteItem").unwrap_or(&metadata);
            let name = item
                .get("name")
                .and_then(serde_json::Value::as_str)
                .or_else(|| metadata.get("name").and_then(serde_json::Value::as_str))
                .unwrap_or_default();
            let parent = item
                .pointer("/parentReference/id")
                .and_then(serde_json::Value::as_str)
                .or_else(|| metadata.pointer("/parentReference/id").and_then(serde_json::Value::as_str));
            let drive_id = item
                .pointer("/parentReference/driveId")
                .and_then(serde_json::Value::as_str)
                .or_else(|| metadata.pointer("/parentReference/driveId").and_then(serde_json::Value::as_str));
            let item_id = item.get("id").and_then(serde_json::Value::as_str).or_else(|| metadata.get("id").and_then(serde_json::Value::as_str));
            let is_file = item.get("file").or_else(|| metadata.get("file")).is_some();
            let Some(format) = cloud_save_format(name) else {
                return Err("This OneDrive file type cannot be saved. Supported types are .pptx, .pptm, .ppsx, .ppsm, .potx, and .potm; .ppt and .pps save as new files.".into());
            };
            if format != output_format {
                return Err("OneDrive returned a different file type than the one opened. The source was left unchanged.".into());
            }
            if !is_file {
                return Err("The OneDrive share does not point to a presentation file.".into());
            }
            let (Some(drive_id), Some(item_id)) = (drive_id, item_id) else {
                return Err("OneDrive did not return a writable file identifier.".into());
            };
            let mime = office_mime(format).ok_or_else(|| "That PowerPoint format cannot be saved to OneDrive.".to_owned())?;
            if matches!(format, "pptx" | "pptm" | "ppsx" | "ppsm" | "potx" | "potm") {
                let is_legacy = name.to_ascii_lowercase().ends_with(".ppt") || name.to_ascii_lowercase().ends_with(".pps");
                if is_legacy {
                    let parent =
                        parent.ok_or_else(|| "OneDrive did not return the source folder needed to save a new PowerPoint copy.".to_owned())?;
                    let url = format!(
                        "https://graph.microsoft.com/v1.0/drives/{}/items/{}:/{}:/createUploadSession",
                        url::form_urlencoded::byte_serialize(drive_id.as_bytes()).collect::<String>(),
                        url::form_urlencoded::byte_serialize(parent.as_bytes()).collect::<String>(),
                        url::form_urlencoded::byte_serialize(output_name.as_bytes()).collect::<String>()
                    );
                    return create_onedrive_file(&agent, &authorization, &url, output_name, mime, bytes);
                }
                if !name.to_ascii_lowercase().ends_with(&format!(".{format}")) {
                    return Err(format!("OneDrive's file extension does not match the .{format} format. The original was left unchanged."));
                }
            }
            let target = format!(
                "https://graph.microsoft.com/v1.0/drives/{}/items/{}/content",
                url::form_urlencoded::byte_serialize(drive_id.as_bytes()).collect::<String>(),
                url::form_urlencoded::byte_serialize(item_id.as_bytes()).collect::<String>()
            );
            agent
                .put(&target)
                .header("Authorization", &authorization)
                .header("Content-Type", mime)
                .send(bytes)
                .map_err(|error| format!("Could not write the shared file. Check that its link grants edit access: {error}"))?;
            Ok(CloudSaveReceipt { name: output_name.to_owned(), url: None, created_copy: false, source: None, onedrive_item: None })
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn onedrive_item_endpoint(item: &OneDriveItem, suffix: &str) -> String {
    let drive_id = url::form_urlencoded::byte_serialize(item.drive_id.as_bytes()).collect::<String>();
    let item_id = url::form_urlencoded::byte_serialize(item.id.as_bytes()).collect::<String>();
    format!("https://graph.microsoft.com/v1.0/drives/{drive_id}/items/{item_id}{suffix}")
}

#[cfg(not(target_arch = "wasm32"))]
fn onedrive_item_with_fallback(metadata: &serde_json::Value, fallback: &OneDriveItem) -> OneDriveItem {
    let item = metadata.get("remoteItem").unwrap_or(metadata);
    let string = |path: &str| item.pointer(path).and_then(serde_json::Value::as_str);
    let top_string = |key: &str| metadata.get(key).and_then(serde_json::Value::as_str);
    OneDriveItem {
        id: item.get("id").and_then(serde_json::Value::as_str).or_else(|| top_string("id")).unwrap_or(&fallback.id).to_owned(),
        drive_id: string("/parentReference/driveId")
            .or_else(|| metadata.pointer("/parentReference/driveId").and_then(serde_json::Value::as_str))
            .unwrap_or(&fallback.drive_id)
            .to_owned(),
        parent_id: string("/parentReference/id")
            .or_else(|| metadata.pointer("/parentReference/id").and_then(serde_json::Value::as_str))
            .map(str::to_owned)
            .or_else(|| fallback.parent_id.clone()),
        e_tag: item
            .get("eTag")
            .and_then(serde_json::Value::as_str)
            .or_else(|| top_string("eTag"))
            .map(str::to_owned)
            .or_else(|| fallback.e_tag.clone()),
        name: item.get("name").and_then(serde_json::Value::as_str).or_else(|| top_string("name")).unwrap_or(&fallback.name).to_owned(),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn upload_onedrive_item_with_token(
    agent: &ureq::Agent,
    authorization: &str,
    item: &OneDriveItem,
    output_name: &str,
    output_format: &str,
    bytes: &[u8],
) -> Result<CloudSaveReceipt, String> {
    let metadata_url = onedrive_item_endpoint(item, "?$select=id,name,file,parentReference,eTag,webUrl");
    let mut response = agent
        .get(&metadata_url)
        .header("Authorization", authorization)
        .call()
        .map_err(|error| format!("OneDrive could not verify this file or your access: {error}"))?;
    let body = response.body_mut().read_to_string().map_err(|error| format!("Could not read OneDrive file information: {error}"))?;
    let metadata: serde_json::Value = serde_json::from_str(&body).map_err(|error| format!("OneDrive returned invalid file information: {error}"))?;
    if metadata.get("file").is_none() {
        return Err("The OneDrive item is not a presentation file.".into());
    }
    let current = onedrive_item_with_fallback(&metadata, item);
    if item.e_tag.as_deref().zip(current.e_tag.as_deref()).is_some_and(|(expected, actual)| expected != actual) {
        return Err("This OneDrive file changed after it was opened. Reopen it before saving to avoid overwriting newer edits.".into());
    }
    let Some(format) = cloud_save_format(&current.name) else {
        return Err("This OneDrive file type cannot be saved. Supported types are .pptx, .pptm, .ppsx, .ppsm, .potx, and .potm; .ppt and .pps save as new files.".into());
    };
    if format != output_format {
        return Err("OneDrive returned a different file type than the one opened. The source was left unchanged.".into());
    }
    let mime = office_mime(format).ok_or_else(|| "That PowerPoint format cannot be saved to OneDrive.".to_owned())?;
    let is_legacy = matches!(current.name.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()).as_deref(), Some("ppt" | "pps"));
    if is_legacy {
        let parent = current.parent_id.as_deref().ok_or("OneDrive did not return the source folder needed to save a new PowerPoint copy.")?;
        let parent = url::form_urlencoded::byte_serialize(parent.as_bytes()).collect::<String>();
        let upload_name = url::form_urlencoded::byte_serialize(output_name.as_bytes()).collect::<String>();
        let url = format!(
            "https://graph.microsoft.com/v1.0/drives/{}/items/{parent}:/{upload_name}:/createUploadSession",
            url::form_urlencoded::byte_serialize(current.drive_id.as_bytes()).collect::<String>()
        );
        return create_onedrive_file(agent, authorization, &url, output_name, mime, bytes);
    }
    if !current.name.to_ascii_lowercase().ends_with(&format!(".{format}")) {
        return Err(format!("OneDrive's file extension does not match the .{format} format. The original was left unchanged."));
    }
    let content_url = onedrive_item_endpoint(&current, "/content");
    agent
        .put(&content_url)
        .header("Authorization", authorization)
        .header("Content-Type", mime)
        .send(bytes)
        .map_err(|error| format!("Could not write the OneDrive file. Check that your account has edit access: {error}"))?;

    // Refresh the eTag so a later Save protects against changes made after this successful upload.
    let refreshed_metadata = agent
        .get(&metadata_url)
        .header("Authorization", authorization)
        .call()
        .ok()
        .and_then(|mut response| response.body_mut().read_to_string().ok())
        .and_then(|body| serde_json::from_str::<serde_json::Value>(&body).ok());
    let updated = refreshed_metadata.as_ref().map(|metadata| onedrive_item_with_fallback(metadata, &current)).unwrap_or(current);
    let url = refreshed_metadata
        .as_ref()
        .and_then(|metadata| metadata.get("webUrl"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let source = CloudFileSource {
        provider: CloudProvider::OneDrive,
        id: updated.id.clone(),
        mime_type: None,
        drive_id: Some(updated.drive_id.clone()),
        parent_id: updated.parent_id.clone(),
        e_tag: updated.e_tag.clone(),
        version: None,
        resource_key: None,
    };
    Ok(CloudSaveReceipt { name: output_name.to_owned(), url, created_copy: false, source: Some(source), onedrive_item: Some(updated) })
}

#[cfg(not(target_arch = "wasm32"))]
fn create_google_file(
    agent: &ureq::Agent,
    authorization: &str,
    metadata: serde_json::Value,
    content_type: &str,
    bytes: &[u8],
) -> Result<CloudSaveReceipt, String> {
    let metadata_body = serde_json::to_vec(&metadata).map_err(|error| format!("Could not encode Google Drive file information: {error}"))?;
    let session = agent
        .post("https://www.googleapis.com/upload/drive/v3/files?uploadType=resumable&supportsAllDrives=true&fields=id,name,webViewLink")
        .header("Authorization", authorization)
        .header("Content-Type", "application/json; charset=UTF-8")
        .header("X-Upload-Content-Type", content_type)
        .header("X-Upload-Content-Length", &bytes.len().to_string())
        .send(&metadata_body[..])
        .map_err(|error| format!("Could not start a new Google Drive file upload: {error}"))?;
    let session_url = session
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| "Google Drive did not return a resumable upload URL.".to_owned())?;
    let parsed = url::Url::parse(session_url).map_err(|error| format!("Google Drive returned an invalid upload URL: {error}"))?;
    if parsed.scheme() != "https" || parsed.host_str() != Some("www.googleapis.com") {
        return Err("Google Drive returned an unexpected upload URL.".into());
    }
    let mut uploaded = agent
        .put(session_url)
        .header("Authorization", authorization)
        .header("Content-Type", content_type)
        .send(bytes)
        .map_err(|error| format!("Could not save a new file to Google Drive: {error}"))?;
    let result = uploaded.body_mut().read_to_string().unwrap_or_default();
    let metadata: serde_json::Value = serde_json::from_str(&result).unwrap_or_default();
    let id = metadata
        .get("id")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "Google Drive saved the file but did not return its file ID.".to_owned())?;
    let name = metadata.get("name").and_then(serde_json::Value::as_str).unwrap_or("Presentation").to_owned();
    let url = metadata
        .get("webViewLink")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .or_else(|| Some(format!("https://drive.google.com/file/d/{id}/view")));
    Ok(CloudSaveReceipt { name, url, created_copy: true, source: None, onedrive_item: None })
}

#[cfg(not(target_arch = "wasm32"))]
fn create_onedrive_file(
    agent: &ureq::Agent,
    authorization: &str,
    session_url: &str,
    output_name: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<CloudSaveReceipt, String> {
    let body = serde_json::json!({"item": {"@microsoft.graph.conflictBehavior": "rename", "name": output_name}});
    let body = serde_json::to_vec(&body).map_err(|error| format!("Could not encode OneDrive upload information: {error}"))?;
    let mut response = agent
        .post(session_url)
        .header("Authorization", authorization)
        .header("Content-Type", "application/json")
        .send(&body[..])
        .map_err(|error| format!("Could not start a new OneDrive upload: {error}"))?;
    let session_body = response.body_mut().read_to_string().map_err(|error| format!("Could not read OneDrive's upload session: {error}"))?;
    let session: serde_json::Value =
        serde_json::from_str(&session_body).map_err(|error| format!("OneDrive returned invalid upload session data: {error}"))?;
    let upload_url =
        session.get("uploadUrl").and_then(serde_json::Value::as_str).ok_or_else(|| "OneDrive did not return an upload URL.".to_owned())?;
    let parsed = url::Url::parse(upload_url).map_err(|error| format!("OneDrive returned an invalid upload URL: {error}"))?;
    if parsed.scheme() != "https" {
        return Err("OneDrive returned an unexpected upload URL.".into());
    }
    const CHUNK: usize = 10_485_760;
    let mut start = 0usize;
    let mut saved_item = serde_json::Value::Null;
    while start < bytes.len() {
        let end = (start + CHUNK).min(bytes.len());
        let range = format!("bytes {}-{}/{}", start, end - 1, bytes.len());
        let mut part = ureq::Agent::new_with_config(ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(120))).build())
            .put(upload_url)
            .header("Content-Length", &(end - start).to_string())
            .header("Content-Range", &range)
            .header("Content-Type", content_type)
            .send(&bytes[start..end])
            .map_err(|error| format!("Could not upload the new OneDrive file: {error}"))?;
        if end == bytes.len() {
            let body = part.body_mut().read_to_string().map_err(|error| format!("Could not read OneDrive's saved file information: {error}"))?;
            saved_item = serde_json::from_str(&body).map_err(|error| format!("OneDrive returned invalid saved file information: {error}"))?;
        }
        start = end;
    }
    let name = saved_item.get("name").and_then(serde_json::Value::as_str).unwrap_or(output_name).to_owned();
    let url = saved_item.get("webUrl").and_then(serde_json::Value::as_str).map(str::to_owned);
    let onedrive_item = onedrive_item_from_metadata(&saved_item);
    let source = onedrive_item.as_ref().map(|item| CloudFileSource {
        provider: CloudProvider::OneDrive,
        id: item.id.clone(),
        mime_type: None,
        drive_id: Some(item.drive_id.clone()),
        parent_id: item.parent_id.clone(),
        e_tag: item.e_tag.clone(),
        version: None,
        resource_key: None,
    });
    Ok(CloudSaveReceipt { name, url, created_copy: true, source, onedrive_item })
}

#[cfg(not(target_arch = "wasm32"))]
fn begin_native_oauth<T: Send + 'static>(
    provider: Provider,
    client_id: String,
    scope: &'static str,
    action: impl FnOnce(&str) -> Result<T, String> + Send + 'static,
) -> Result<(String, std::sync::mpsc::Receiver<Result<T, String>>), String> {
    use base64::Engine as _;
    use rand::RngCore as _;
    use sha2::Digest as _;
    use std::io::{Read as _, Write as _};
    use std::net::TcpListener;

    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|error| format!("Couldn't open a local OAuth callback: {error}"))?;
    listener.set_nonblocking(true).map_err(|error| format!("Couldn't prepare the OAuth callback: {error}"))?;
    let port = listener.local_addr().map_err(|error| error.to_string())?.port();
    let redirect = match provider {
        Provider::Google => format!("http://127.0.0.1:{port}/callback"),
        Provider::Microsoft => format!("http://localhost:{port}"),
    };
    let mut verifier_bytes = [0_u8; 32];
    let mut state_bytes = [0_u8; 24];
    rand::rng().fill_bytes(&mut verifier_bytes);
    rand::rng().fill_bytes(&mut state_bytes);
    let verifier = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(verifier_bytes);
    let state = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(state_bytes);
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(verifier.as_bytes()));
    let endpoint = match provider {
        Provider::Google => "https://accounts.google.com/o/oauth2/v2/auth",
        Provider::Microsoft => "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
    };
    let mut authorize = url::Url::parse(endpoint).map_err(|error| error.to_string())?;
    authorize
        .query_pairs_mut()
        .append_pair("client_id", &client_id)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", &redirect)
        .append_pair("response_mode", "query")
        .append_pair("scope", scope)
        .append_pair("state", &state)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("prompt", "select_account");

    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = (|| {
            let deadline = std::time::Instant::now() + Duration::from_secs(180);
            let (mut stream, request_target) = loop {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        stream.set_read_timeout(Some(Duration::from_secs(5))).map_err(|error| error.to_string())?;
                        let mut request = [0_u8; 8192];
                        let size = stream.read(&mut request).map_err(|error| format!("Couldn't read the OAuth callback: {error}"))?;
                        let first = String::from_utf8_lossy(&request[..size]);
                        let target = first.lines().next().and_then(|line| line.split_whitespace().nth(1)).unwrap_or("/").to_owned();
                        break (stream, target);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock && std::time::Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => return Err("OAuth sign-in timed out.".into()),
                    Err(error) => return Err(format!("OAuth callback failed: {error}")),
                }
            };
            let callback =
                url::Url::parse(&format!("http://127.0.0.1{request_target}")).map_err(|error| format!("Invalid OAuth callback: {error}"))?;
            let query: std::collections::HashMap<_, _> = callback.query_pairs().into_owned().collect();
            let response_body = "<html><body>Sign-in complete. You can return to ppt4Me.</body></html>";
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response_body}",
                response_body.len()
            );
            let _ = stream.write_all(response.as_bytes());
            if query.get("state").map(String::as_str) != Some(state.as_str()) {
                return Err("OAuth state validation failed. Start sign-in again.".into());
            }
            if let Some(error) = query.get("error") {
                return Err(format!("OAuth sign-in was not completed: {error}"));
            }
            let code = query.get("code").ok_or_else(|| "The OAuth provider did not return an authorization code.".to_owned())?;
            let token_endpoint = match provider {
                Provider::Google => "https://oauth2.googleapis.com/token",
                Provider::Microsoft => "https://login.microsoftonline.com/common/oauth2/v2.0/token",
            };
            let agent = ureq::Agent::new_with_config(ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).build());
            let mut token_response = agent
                .post(token_endpoint)
                .send_form([
                    ("client_id", client_id.as_str()),
                    ("code", code.as_str()),
                    ("code_verifier", verifier.as_str()),
                    ("grant_type", "authorization_code"),
                    ("redirect_uri", redirect.as_str()),
                    ("scope", scope),
                ])
                .map_err(|error| format!("OAuth token exchange failed: {error}"))?;
            let body = token_response.body_mut().read_to_string().map_err(|error| format!("Couldn't read the OAuth response: {error}"))?;
            let parsed: serde_json::Value = serde_json::from_str(&body).map_err(|error| format!("Invalid OAuth response: {error}"))?;
            let token = parsed.get("access_token").and_then(serde_json::Value::as_str).ok_or_else(|| {
                parsed
                    .get("error_description")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("The OAuth provider returned no access token.")
                    .to_owned()
            })?;
            action(token)
        })();
        let _ = sender.send(result);
    });
    Ok((authorize.to_string(), receiver))
}

impl SlideApp {
    /// Show the dialog for entering a cloud sharing link.
    pub fn show_cloud_link_dialog(&mut self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(service) = self.services.cloud_open.as_mut() {
            (service.prepare_google_oauth)();
        }
        self.cloud_link_dialog = true;
    }

    /// Begin downloading and opening a cloud sharing link.
    pub fn open_cloud_link(&mut self, url: &str) {
        self.open_cloud_link_mode(url, false, None);
    }

    fn browse_cloud_provider(&mut self, provider: CloudProvider, ctx: &egui::Context) {
        #[cfg(target_arch = "wasm32")]
        let _ = ctx;
        if self.cloud_open_pending || self.cloud_browse_pending {
            return;
        }
        let client_id = match provider {
            CloudProvider::GoogleDrive => self.cloud_oauth.google_client_id.trim(),
            CloudProvider::OneDrive => self.cloud_oauth.microsoft_client_id.trim(),
        };
        if client_id.is_empty() {
            self.cloud_browse_error = Some("Set the provider OAuth client ID in Preferences before browsing private files.".into());
            return;
        }
        self.cloud_browse_pending = true;
        self.cloud_browse_loaded = false;
        self.cloud_browse_files.clear();
        self.cloud_browse_error = None;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let native_provider = match provider {
                CloudProvider::GoogleDrive => Provider::Google,
                CloudProvider::OneDrive => Provider::Microsoft,
            };
            let scope = match provider {
                CloudProvider::GoogleDrive => "https://www.googleapis.com/auth/drive.readonly",
                CloudProvider::OneDrive => "Files.Read User.Read offline_access",
            };
            match begin_native_oauth(native_provider, client_id.to_owned(), scope, move |token| list_cloud_files(native_provider, token)) {
                Ok((authorize_url, receiver)) => {
                    self.cloud_browse_result = Some(receiver);
                    ctx.open_url(egui::OpenUrl::new_tab(authorize_url));
                }
                Err(error) => {
                    self.cloud_browse_pending = false;
                    self.cloud_browse_error = Some(error);
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(service) = self.services.cloud_open.as_mut() {
                (service.browse)(provider, self.cloud_oauth.clone());
            } else {
                self.cloud_browse_pending = false;
                self.cloud_browse_error = Some("Cloud browsing is unavailable in this browser.".into());
            }
        }
    }

    fn open_cloud_list_file(&mut self, file: CloudListFile, ctx: &egui::Context) {
        #[cfg(target_arch = "wasm32")]
        let _ = ctx;
        if self.cloud_open_pending || self.cloud_browse_pending {
            return;
        }
        let provider = file.source.provider;
        let client_id = match provider {
            CloudProvider::GoogleDrive => self.cloud_oauth.google_client_id.trim(),
            CloudProvider::OneDrive => self.cloud_oauth.microsoft_client_id.trim(),
        };
        if client_id.is_empty() {
            self.cloud_browse_error = Some("Set the provider OAuth client ID in Preferences before opening private files.".into());
            return;
        }
        let url = if file.url.trim().is_empty() {
            match provider {
                CloudProvider::GoogleDrive => format!("https://drive.google.com/file/d/{}/view", file.source.id),
                CloudProvider::OneDrive => "https://onedrive.live.com/".to_owned(),
            }
        } else {
            file.url.clone()
        };
        self.cloud_open_pending = true;
        self.cloud_open_target = Some(url.clone());
        self.cloud_open_source = Some(file.source.clone());
        self.cloud_browse_error = None;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let native_provider = match provider {
                CloudProvider::GoogleDrive => Provider::Google,
                CloudProvider::OneDrive => Provider::Microsoft,
            };
            let scope = match provider {
                CloudProvider::GoogleDrive => "https://www.googleapis.com/auth/drive.readonly",
                CloudProvider::OneDrive => "Files.Read User.Read offline_access",
            };
            let item = file.onedrive_item.clone();
            match begin_native_oauth(native_provider, client_id.to_owned(), scope, move |token| match item {
                Some(item) => download_onedrive_item(token, &item).map(|(name, bytes, current)| (name, bytes, Some(current))),
                None => download_with_token(&url, native_provider, token).map(|(name, bytes)| (name, bytes, None)),
            }) {
                Ok((authorize_url, receiver)) => {
                    self.cloud_open_item = file.onedrive_item;
                    self.cloud_open_result = Some(receiver);
                    ctx.open_url(egui::OpenUrl::new_tab(authorize_url));
                }
                Err(error) => {
                    self.cloud_open_pending = false;
                    self.cloud_open_target = None;
                    self.cloud_open_source = None;
                    self.cloud_open_item = None;
                    self.cloud_browse_error = Some(error);
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(service) = self.services.cloud_open.as_mut() {
                (service.open_file)(file, self.cloud_oauth.clone());
            } else {
                self.cloud_open_pending = false;
                self.cloud_open_target = None;
                self.cloud_open_source = None;
                self.cloud_browse_error = Some("Cloud file opening is unavailable in this browser.".into());
            }
        }
    }

    fn open_cloud_link_mode(&mut self, url: &str, authenticate: bool, ctx: Option<&egui::Context>) {
        #[cfg(target_arch = "wasm32")]
        let _ = ctx;
        let url = url.trim().to_owned();
        if !is_supported_share_url(&url) {
            self.notify("Enter an HTTPS sharing link from Google Drive or OneDrive.");
            return;
        }
        if self.cloud_open_pending {
            self.notify("A cloud file is already opening.");
            return;
        }
        self.cloud_open_pending = true;
        self.cloud_open_target = Some(url.clone());
        self.cloud_open_source = None;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.cloud_open_item = None;
            if authenticate {
                let Some(provider) = provider(&url) else {
                    self.cloud_open_pending = false;
                    self.cloud_open_target = None;
                    self.notify("That link is not supported for OAuth sign-in.");
                    return;
                };
                let client_id = match provider {
                    Provider::Google => self.cloud_oauth.google_client_id.trim(),
                    Provider::Microsoft => self.cloud_oauth.microsoft_client_id.trim(),
                };
                if client_id.is_empty() {
                    self.cloud_open_pending = false;
                    self.cloud_open_target = None;
                    self.notify("Set the provider OAuth client ID in Preferences before signing in.");
                    return;
                }
                let download_url = url.clone();
                let scope = match provider {
                    Provider::Google => "https://www.googleapis.com/auth/drive.readonly",
                    Provider::Microsoft => "Files.Read User.Read offline_access",
                };
                match begin_native_oauth(provider, client_id.to_owned(), scope, move |token| {
                    download_with_token(&download_url, provider, token).map(|(name, bytes)| (name, bytes, None))
                }) {
                    Ok((authorize_url, receiver)) => {
                        self.cloud_open_result = Some(receiver);
                        if let Some(ctx) = ctx {
                            ctx.open_url(egui::OpenUrl::new_tab(authorize_url));
                        }
                    }
                    Err(error) => {
                        self.cloud_open_pending = false;
                        self.cloud_open_target = None;
                        self.notify(error);
                    }
                }
            } else {
                let (sender, receiver) = std::sync::mpsc::channel();
                self.cloud_open_result = Some(receiver);
                std::thread::spawn(move || {
                    let result = download(&url).map(|(name, bytes)| (name, bytes, None));
                    let _ = sender.send(result);
                });
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(service) = self.services.cloud_open.as_mut() {
                (service.request)(url, self.cloud_oauth.clone(), authenticate);
            } else {
                self.cloud_open_pending = false;
                self.cloud_open_target = None;
                self.notify("Cloud link opening is unavailable in this browser.");
            }
        }
    }

    fn open_cloud_link_with_auth(&mut self, url: &str, ctx: &egui::Context) {
        self.open_cloud_link_mode(url, true, Some(ctx));
    }

    /// Poll the provider download and adopt a completed file.
    pub(crate) fn poll_cloud_open(&mut self, ctx: &egui::Context) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.cloud_open_ctx = Some(ctx.clone());
            if let Some(receiver) = self.cloud_open_result.as_ref() {
                match receiver.try_recv() {
                    Ok(Ok((name, bytes, item))) => {
                        self.cloud_open_result = None;
                        self.cloud_open_pending = false;
                        self.finish_cloud_open(Ok((name, bytes)), item);
                    }
                    Ok(Err(error)) => {
                        self.cloud_open_result = None;
                        self.cloud_open_pending = false;
                        self.finish_cloud_open(Err(error), None);
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        self.cloud_open_result = None;
                        self.cloud_open_pending = false;
                        self.cloud_open_target = None;
                        self.cloud_open_item = None;
                        self.notify("The cloud download ended unexpectedly.");
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        ctx.request_repaint_after(Duration::from_millis(200));
                    }
                }
            }
            if let Some(receiver) = self.cloud_browse_result.as_ref() {
                match receiver.try_recv() {
                    Ok(result) => {
                        self.cloud_browse_result = None;
                        self.cloud_browse_pending = false;
                        self.cloud_browse_loaded = result.is_ok();
                        match result {
                            Ok(files) => {
                                self.cloud_browse_files = files;
                                self.cloud_browse_error = None;
                            }
                            Err(error) => {
                                self.cloud_browse_files.clear();
                                self.cloud_browse_error = Some(error);
                            }
                        }
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        self.cloud_browse_result = None;
                        self.cloud_browse_pending = false;
                        self.cloud_browse_loaded = false;
                        self.cloud_browse_files.clear();
                        self.cloud_browse_error = Some("The cloud file list ended unexpectedly.".into());
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        ctx.request_repaint_after(Duration::from_millis(200));
                    }
                }
            }
            let save_result = self.cloud_save_result.as_ref().map(|(_, receiver)| receiver.try_recv());
            if let Some(result) = save_result {
                match result {
                    Ok(result) => {
                        if let Some((pending, _)) = self.cloud_save_result.take() {
                            self.cloud_save_finished(pending, result);
                        }
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        if let Some((pending, _)) = self.cloud_save_result.take() {
                            self.cloud_save_finished(pending, Err("The cloud save ended unexpectedly.".into()));
                        }
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        ctx.request_repaint_after(Duration::from_millis(200));
                    }
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if self.cloud_open_pending {
                let result = self.services.cloud_open.as_mut().and_then(|service| (service.take_result)());
                if let Some(result) = result {
                    self.cloud_open_pending = false;
                    self.finish_cloud_open(result);
                } else {
                    ctx.request_repaint_after(Duration::from_millis(200));
                }
            }
            if self.cloud_browse_pending {
                let result = self.services.cloud_open.as_mut().and_then(|service| (service.take_browse_result)());
                if let Some(result) = result {
                    self.cloud_browse_pending = false;
                    self.cloud_browse_loaded = result.is_ok();
                    match result {
                        Ok(files) => {
                            self.cloud_browse_files = files;
                            self.cloud_browse_error = None;
                        }
                        Err(error) => {
                            self.cloud_browse_files.clear();
                            self.cloud_browse_error = Some(error);
                        }
                    }
                } else {
                    ctx.request_repaint_after(Duration::from_millis(200));
                }
            }
            if self.cloud_save_pending.is_some() {
                let result = self.services.cloud_open.as_mut().and_then(|service| (service.take_save_result)());
                if let Some(result) = result {
                    if let Some(pending) = self.cloud_save_pending.take() {
                        self.cloud_save_finished(pending, result);
                    }
                } else {
                    ctx.request_repaint_after(Duration::from_millis(200));
                }
            }
        }
    }

    fn finish_cloud_open(
        &mut self,
        result: Result<(String, Vec<u8>), String>,
        #[cfg(not(target_arch = "wasm32"))] onedrive_item: Option<OneDriveItem>,
    ) {
        let target = self.cloud_open_target.take();
        let source = self.cloud_open_source.take();
        #[cfg(not(target_arch = "wasm32"))]
        let pending_item = self.cloud_open_item.take();
        #[cfg(not(target_arch = "wasm32"))]
        let onedrive_item = onedrive_item.or(pending_item);
        let (name, bytes) = match result {
            Ok(download) => download,
            Err(error) => {
                self.notify(error);
                return;
            }
        };
        let blank = self.host_start.filter(|uid| self.session.documents().iter().any(|doc| doc.uid == *uid && doc.path.is_none() && !doc.is_dirty()));
        let before = self.session.documents().len();
        let save_format = cloud_save_format(&name).map(str::to_owned);
        let mut cloud_saveable = save_format.is_some();
        let vba_project = deckcraft_pptx::vba_project(&bytes).ok().flatten();
        let opened = deckcraft_engine::cmd::file::loaded_file(&name, &bytes).and_then(|mut loaded| {
            cloud_saveable &= loaded.damaged.is_empty();
            // The remote source is tracked separately; file adoption treats this as an imported copy.
            loaded.native = false;
            let token = self.session.stage_loaded(loaded);
            self.session.execute("file.adopt", &serde_json::json!({"path": name, "token": token}))
        });
        if let Err(error) = opened {
            self.notify(error.to_string());
            return;
        }
        self.host_start = None;
        self.drain_requests();
        if cloud_saveable
            && let Some(url) = target
            && let Some(document) = self.session.active()
            && let Some(format) = save_format
        {
            self.cloud_files.insert(
                document.uid,
                CloudFileReference {
                    url,
                    name: name.clone(),
                    format,
                    vba_project,
                    source,
                    #[cfg(not(target_arch = "wasm32"))]
                    onedrive_item,
                },
            );
        }
        if self.session.documents().len() > before
            && let Some(opened_uid) = self.session.active().map(|doc| doc.uid)
            && let Some(uid) = blank
            && let Some(index) = self.session.documents().iter().position(|doc| doc.uid == uid)
        {
            self.session.close_document(index);
            if let Some(index) = self.session.documents().iter().position(|doc| doc.uid == opened_uid) {
                self.session.set_active(index);
            }
        }
    }

    /// Render the cloud link and desktop account-browser dialog.
    pub(crate) fn cloud_link_ui(&mut self, ctx: &egui::Context) {
        if !self.cloud_link_dialog {
            return;
        }
        let mut open = self.cloud_link_dialog;
        let mut submit = None;
        let mut cancel = false;
        let mut browse_provider = None;
        let mut selected_file = None;
        egui::Window::new(crate::tl!("Open from Google Drive or OneDrive")).open(&mut open).show(ctx, |ui| {
            ui.label(crate::tl!("Browse private files or paste a Google Drive or OneDrive sharing link."));
            ui.label(crate::tl!("Saving back requires OAuth client IDs and edit permission for the file."));
            ui.add(egui::TextEdit::singleline(&mut self.cloud_link_input).desired_width(420.0));
            ui.horizontal(|ui| {
                let busy = self.cloud_open_pending || self.cloud_browse_pending;
                if ui.add_enabled(!busy, egui::Button::new(crate::tl!("Open link"))).clicked() {
                    submit = Some(false);
                }
                if ui.add_enabled(!busy, egui::Button::new(crate::tl!("Sign in and open"))).clicked() {
                    submit = Some(true);
                }
                if ui.button(crate::tl!("Cancel")).clicked() {
                    cancel = true;
                }
            });
            {
                ui.separator();
                ui.label(crate::tl!("Browse supported presentations in the first 100 files in your account root; use a sharing link for other locations."));
                ui.horizontal(|ui| {
                    let busy = self.cloud_open_pending || self.cloud_browse_pending;
                    if ui.add_enabled(!busy, egui::Button::new(crate::tl!("Browse Google Drive"))).clicked() {
                        browse_provider = Some(CloudProvider::GoogleDrive);
                    }
                    if ui.add_enabled(!busy, egui::Button::new(crate::tl!("Browse OneDrive"))).clicked() {
                        browse_provider = Some(CloudProvider::OneDrive);
                    }
                });
                if self.cloud_browse_pending {
                    ui.label(crate::tl!("Connecting to cloud storage…"));
                }
                if let Some(error) = &self.cloud_browse_error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
                if self.cloud_browse_loaded && self.cloud_browse_files.is_empty() {
                    ui.label(crate::tl!("No supported presentations were found in the first 100 files in the account root."));
                }
                if !self.cloud_browse_files.is_empty() {
                    ui.label(crate::tl!("Presentations in the first 100 files in the account root"));
                    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                        for file in &self.cloud_browse_files {
                            if ui.add_enabled(!self.cloud_open_pending, egui::Button::new(&file.name)).clicked() {
                                selected_file = Some(file.clone());
                            }
                        }
                    });
                }
            }
            if self.cloud_open_pending {
                ui.label(crate::tl!("Downloading the presentation…"));
            }
        });
        if cancel {
            open = false;
        }
        self.cloud_link_dialog = open;
        if let Some(provider) = browse_provider {
            self.browse_cloud_provider(provider, ctx);
        }
        if let Some(file) = selected_file {
            self.open_cloud_list_file(file, ctx);
            if self.cloud_open_pending {
                self.cloud_link_dialog = false;
            }
        }
        if let Some(authenticate) = submit {
            let url = self.cloud_link_input.clone();
            if authenticate {
                self.open_cloud_link_with_auth(&url, ctx);
            } else {
                self.open_cloud_link(&url);
            }
            self.cloud_link_dialog = false;
        }
    }
}
