//! Sharing-link downloads and OAuth for supported cloud providers.

use std::time::Duration;

use crate::SlideApp;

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
fn download(url: &str) -> Result<(String, Vec<u8>), String> {
    let target = download_url(url)?;
    let config = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).build();
    let agent = ureq::Agent::new_with_config(config);
    let mut response = agent.get(&target).call().map_err(|error| format!("Could not download the shared presentation: {error}"))?;
    let bytes = response.body_mut().read_to_vec().map_err(|error| format!("Could not read the shared presentation: {error}"))?;
    if bytes.is_empty() {
        return Err("The shared link returned an empty file.".into());
    }
    if String::from_utf8_lossy(bytes.get(..512).unwrap_or(bytes.as_slice())).to_ascii_lowercase().contains("<html") {
        return Err("The link returned a sign-in or confirmation page. Use a public share link or choose Sign in and open.".into());
    }
    Ok(("cloud-presentation.pptx".into(), bytes))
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
    let target = authenticated_download_url(url, provider)?;
    let config = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).build();
    let agent = ureq::Agent::new_with_config(config);
    let mut response = agent
        .get(&target)
        .header("Authorization", &format!("Bearer {token}"))
        .call()
        .map_err(|error| format!("The signed-in account could not download this file: {error}"))?;
    let bytes = response.body_mut().read_to_vec().map_err(|error| format!("Could not read the signed-in file: {error}"))?;
    if bytes.is_empty() {
        return Err("The signed-in file returned an empty download.".into());
    }
    if String::from_utf8_lossy(bytes.get(..512).unwrap_or(bytes.as_slice())).to_ascii_lowercase().contains("<html") {
        return Err("The provider returned a web page instead of the presentation. Check the share link and OAuth permissions.".into());
    }
    Ok(("cloud-presentation.pptx".into(), bytes))
}

#[cfg(not(target_arch = "wasm32"))]
fn begin_native_oauth(
    url: String,
    provider: Provider,
    client_id: String,
) -> Result<(String, std::sync::mpsc::Receiver<Result<(String, Vec<u8>), String>>), String> {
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
    let (endpoint, scope) = match provider {
        Provider::Google => ("https://accounts.google.com/o/oauth2/v2/auth", "https://www.googleapis.com/auth/drive.readonly"),
        Provider::Microsoft => ("https://login.microsoftonline.com/common/oauth2/v2.0/authorize", "Files.Read User.Read offline_access"),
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
            let (token_endpoint, scope) = match provider {
                Provider::Google => ("https://oauth2.googleapis.com/token", "https://www.googleapis.com/auth/drive.readonly"),
                Provider::Microsoft => ("https://login.microsoftonline.com/common/oauth2/v2.0/token", "Files.Read User.Read offline_access"),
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
            download_with_token(&url, provider, token)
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
        #[cfg(not(target_arch = "wasm32"))]
        {
            if authenticate {
                let Some(provider) = provider(&url) else {
                    self.cloud_open_pending = false;
                    self.notify("That link is not supported for OAuth sign-in.");
                    return;
                };
                let client_id = match provider {
                    Provider::Google => self.cloud_oauth.google_client_id.trim(),
                    Provider::Microsoft => self.cloud_oauth.microsoft_client_id.trim(),
                };
                if client_id.is_empty() {
                    self.cloud_open_pending = false;
                    self.notify("Set the provider OAuth client ID in Preferences before signing in.");
                    return;
                }
                match begin_native_oauth(url, provider, client_id.to_owned()) {
                    Ok((authorize_url, receiver)) => {
                        self.cloud_open_result = Some(receiver);
                        if let Some(ctx) = ctx {
                            ctx.open_url(egui::OpenUrl::new_tab(authorize_url));
                        }
                    }
                    Err(error) => {
                        self.cloud_open_pending = false;
                        self.notify(error);
                    }
                }
            } else {
                let (sender, receiver) = std::sync::mpsc::channel();
                self.cloud_open_result = Some(receiver);
                std::thread::spawn(move || {
                    let result = download(&url);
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
        if let Some(receiver) = self.cloud_open_result.as_ref() {
            match receiver.try_recv() {
                Ok(result) => {
                    self.cloud_open_result = None;
                    self.cloud_open_pending = false;
                    self.finish_cloud_open(result);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.cloud_open_result = None;
                    self.cloud_open_pending = false;
                    self.notify("The cloud download ended unexpectedly.");
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(200));
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        if self.cloud_open_pending {
            let result = self.services.cloud_open.as_mut().and_then(|service| (service.take_result)());
            if let Some(result) = result {
                self.cloud_open_pending = false;
                self.finish_cloud_open(result);
            } else {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }
    }

    fn finish_cloud_open(&mut self, result: Result<(String, Vec<u8>), String>) {
        let (name, bytes) = match result {
            Ok(download) => download,
            Err(error) => {
                self.notify(error);
                return;
            }
        };
        let blank = self.host_start.filter(|uid| self.session.documents().iter().any(|doc| doc.uid == *uid && doc.path.is_none() && !doc.is_dirty()));
        let before = self.session.documents().len();
        let opened = deckcraft_engine::cmd::file::loaded_file(&name, &bytes).and_then(|mut loaded| {
            // A remote copy has no writable local path; its first save should ask where to save.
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

    /// Render the paste-a-link dialog shared by native and web builds.
    pub(crate) fn cloud_link_ui(&mut self, ctx: &egui::Context) {
        if !self.cloud_link_dialog {
            return;
        }
        let mut open = self.cloud_link_dialog;
        let mut submit = None;
        let mut cancel = false;
        egui::Window::new(crate::tl!("Open from Google Drive or OneDrive")).open(&mut open).show(ctx, |ui| {
            ui.label(crate::tl!("Paste a Google Drive or OneDrive sharing link."));
            ui.label(crate::tl!("Private files need OAuth client IDs set in Preferences."));
            ui.add(egui::TextEdit::singleline(&mut self.cloud_link_input).desired_width(420.0));
            ui.horizontal(|ui| {
                if ui.add_enabled(!self.cloud_open_pending, egui::Button::new(crate::tl!("Open link"))).clicked() {
                    submit = Some(false);
                }
                if ui.add_enabled(!self.cloud_open_pending, egui::Button::new(crate::tl!("Sign in and open"))).clicked() {
                    submit = Some(true);
                }
                if ui.button(crate::tl!("Cancel")).clicked() {
                    cancel = true;
                }
            });
            if self.cloud_open_pending {
                ui.label(crate::tl!("Downloading the presentation…"));
            }
        });
        if cancel {
            open = false;
        }
        self.cloud_link_dialog = open;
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
