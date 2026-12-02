//! Browser fetch bridge for public Google Drive and OneDrive sharing links.

use std::cell::RefCell;
use std::rc::Rc;

use deckcraft_ui_egui::CloudOpenServices;
use js_sys::{Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;

#[wasm_bindgen(inline_js = "\
export function ppt4me_finish_cloud_oauth_popup() {\
  if (!window.opener || !/(code|error)=/.test(location.search) && !/(access_token|error)=/.test(location.hash)) return false;\
  window.opener.postMessage({ type: 'ppt4me-cloud-oauth', search: location.search, hash: location.hash }, location.origin);\
  window.close();\
  return true;\
}\
let ppt4meGoogleIdentityLoad;\
function ppt4me_prepare_google_identity_inner() {\
  if (window.google?.accounts?.oauth2) return Promise.resolve();\
  if (!ppt4meGoogleIdentityLoad) {\
    ppt4meGoogleIdentityLoad = new Promise((resolve, reject) => {\
      const script = document.createElement('script');\
      script.src = 'https://accounts.google.com/gsi/client';\
      script.async = true;\
      script.onload = resolve;\
      script.onerror = () => reject(new Error('Could not load Google sign-in. Check the network and try again.'));\
      document.head.appendChild(script);\
    });\
  }\
  return ppt4meGoogleIdentityLoad;\
}\
export function ppt4me_prepare_google_identity() { ppt4me_prepare_google_identity_inner().catch(() => {}); }\
export async function ppt4me_download_cloud_share(input, googleClientId, microsoftClientId, authenticate) {\
  const url = new URL(input);\
  if (url.protocol !== 'https:') throw new Error('Use an HTTPS sharing link.');\
  const host = url.hostname.toLowerCase();\
  const google = host === 'drive.google.com' || host === 'docs.google.com';\
  const microsoft = host === '1drv.ms' || host === 'onedrive.live.com' || host.endsWith('.sharepoint.com');\
  if (!google && !microsoft) throw new Error('Enter an HTTPS sharing link from Google Drive or OneDrive.');\
  const id = url.pathname.match(/\\/(?:file|presentation|document|spreadsheets)\\/d\\/([^/]+)/)?.[1] || url.searchParams.get('id');\
  if (google && (!id || !/^[A-Za-z0-9_-]+$/.test(id))) throw new Error('That Google Drive link does not contain a file ID.');\
  let token = null;\
  if (authenticate) {\
    const clientId = google ? googleClientId : microsoftClientId;\
    if (!clientId) throw new Error('Set the provider OAuth client ID in Preferences before signing in.');\
    if (google) {\
      if (!window.google?.accounts?.oauth2) throw new Error('Google sign-in is still loading. Close this dialog, wait a moment, and try again.');\
      token = await new Promise((resolve, reject) => {\
        const client = window.google.accounts.oauth2.initTokenClient({\
          client_id: clientId, scope: 'https://www.googleapis.com/auth/drive.readonly',\
          callback: response => {\
            if (response.error) reject(new Error(response.error_description || response.error));\
            else if (response.access_token) resolve(response.access_token);\
            else reject(new Error('Google sign-in returned no access token.'));\
          },\
          error_callback: error => reject(new Error(error.message || 'Google sign-in did not complete.'))\
        });\
        client.requestAccessToken({ prompt: 'consent' });\
      });\
    } else {\
      const popup = window.open('about:blank', 'ppt4me-cloud-oauth', 'popup,width=560,height=720');\
      if (!popup) throw new Error('The sign-in popup was blocked. Allow popups for this site and try again.');\
      const random = new Uint8Array(48);\
      crypto.getRandomValues(random);\
      const verifier = btoa(String.fromCharCode(...random)).replace(/\\+/g, '-').replace(/\\//g, '_').replace(/=+$/, '');\
      const state = btoa(String.fromCharCode(...crypto.getRandomValues(new Uint8Array(24)))).replace(/\\+/g, '-').replace(/\\//g, '_').replace(/=+$/, '');\
      const challenge = btoa(String.fromCharCode(...new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(verifier)))))\
        .replace(/\\+/g, '-').replace(/\\//g, '_').replace(/=+$/, '');\
      const redirect = location.origin + location.pathname;\
      const auth = new URL('https://login.microsoftonline.com/common/oauth2/v2.0/authorize');\
      auth.searchParams.set('client_id', clientId);\
      auth.searchParams.set('redirect_uri', redirect);\
      auth.searchParams.set('response_type', 'code');\
      auth.searchParams.set('response_mode', 'query');\
      auth.searchParams.set('state', state);\
      auth.searchParams.set('code_challenge', challenge);\
      auth.searchParams.set('code_challenge_method', 'S256');\
      auth.searchParams.set('prompt', 'select_account');\
      auth.searchParams.set('scope', 'https://graph.microsoft.com/Files.Read https://graph.microsoft.com/User.Read');\
      popup.location = auth.toString();\
      token = await new Promise((resolve, reject) => {\
        const timer = setTimeout(() => finish(new Error('Sign-in timed out.')), 180000);\
        const finish = (error, value) => { clearTimeout(timer); window.removeEventListener('message', receive); if (error) reject(error); else resolve(value); };\
        const receive = event => {\
          if (event.origin !== location.origin || event.source !== popup || event.data?.type !== 'ppt4me-cloud-oauth') return;\
          const params = new URLSearchParams(String(event.data.search || '').replace(/^\\?/, '') || String(event.data.hash || '').replace(/^#/, ''));\
          if (params.get('state') !== state) return finish(new Error('OAuth state validation failed. Start sign-in again.'));\
          if (params.has('error')) return finish(new Error(params.get('error_description') || params.get('error')));\
          const code = params.get('code');\
          if (!code) return finish(new Error('The OAuth provider returned no authorization code.'));\
          finish(null, code);\
        };\
        window.addEventListener('message', receive);\
      });\
      const tokenResponse = await fetch('https://login.microsoftonline.com/common/oauth2/v2.0/token', {\
        method: 'POST', credentials: 'omit', headers: { 'Content-Type': 'application/x-www-form-urlencoded' },\
        body: new URLSearchParams({ client_id: clientId, code: token, code_verifier: verifier, grant_type: 'authorization_code', redirect_uri: redirect, scope: 'https://graph.microsoft.com/Files.Read https://graph.microsoft.com/User.Read' })\
      });\
      const tokenData = await tokenResponse.json();\
      if (!tokenResponse.ok || !tokenData.access_token) throw new Error(tokenData.error_description || tokenData.error || 'OAuth token exchange failed. Check the client ID and redirect URL.');\
      token = tokenData.access_token;\
    }\
  }\
  let target;\
  const encoded = btoa(String.fromCharCode(...new TextEncoder().encode(input))).replace(/\\+/g, '-').replace(/\\//g, '_').replace(/=+$/, '');\
  if (token && google) {\
    target = url.pathname.includes('/presentation/d/')\
      ? `https://www.googleapis.com/drive/v3/files/${id}/export?mimeType=application%2Fvnd.openxmlformats-officedocument.presentationml.presentation`\
      : `https://www.googleapis.com/drive/v3/files/${id}?alt=media`;\
  } else if (token) {\
    target = `https://graph.microsoft.com/v1.0/shares/u!${encoded}/driveItem/content`;\
  } else if (google) {\
    target = url.pathname.includes('/presentation/d/')\
      ? `https://docs.google.com/presentation/d/${id}/export/pptx`\
      : `https://drive.google.com/uc?export=download&id=${encodeURIComponent(id)}`;\
  } else {\
    target = `https://api.onedrive.com/v1.0/shares/u!${encoded}/root/content`;\
  }\
  const headers = token ? { Authorization: `Bearer ${token}` } : {};\
  const response = await fetch(target, { credentials: 'omit', redirect: 'follow', headers });\
  if (!response.ok) throw new Error(`The provider returned HTTP ${response.status}. Check the share link and OAuth permissions.`);\
  const contentType = response.headers.get('content-type') || '';\
  if (contentType.toLowerCase().includes('text/html')) throw new Error('The link returned a sign-in or confirmation page. Check the link and OAuth permissions.');\
  const disposition = response.headers.get('content-disposition') || '';\
  let name = disposition.match(/filename\\*=UTF-8''([^;]+)/i)?.[1];\
  if (name) { try { name = decodeURIComponent(name); } catch (_) {} }\
  if (!name) name = disposition.match(/filename=\"?([^\";]+)\"?/i)?.[1];\
  if (!name || /[\\/\\\\]/.test(name)) name = 'cloud-presentation.pptx';\
  const bytes = new Uint8Array(await response.arrayBuffer());\
  if (!bytes.length) throw new Error('The shared link returned an empty file.');\
  if (bytes.length > 268435456) throw new Error('The shared file is larger than the 256 MB import limit.');\
  return { name, bytes };\
}\
export async function ppt4me_save_cloud_share(input, googleClientId, microsoftClientId, sourceBytes) {\
  const url = new URL(input);\
  if (url.protocol !== 'https:') throw new Error('Use an HTTPS sharing link.');\
  const host = url.hostname.toLowerCase();\
  const google = host === 'drive.google.com' || host === 'docs.google.com';\
  const microsoft = host === '1drv.ms' || host === 'onedrive.live.com' || host.endsWith('.sharepoint.com');\
  if (!google && !microsoft) throw new Error('Enter an HTTPS sharing link from Google Drive or OneDrive.');\
  if (google && url.pathname.includes('/presentation/d/')) throw new Error('Google Slides files cannot be overwritten with a PowerPoint file. Use Save As to download a copy, or open a PowerPoint file stored in Drive.');\
  const id = url.pathname.match(/\\/(?:file|presentation|document|spreadsheets)\\/d\\/([^/]+)/)?.[1] || url.searchParams.get('id');\
  if (google && (!id || !/^[A-Za-z0-9_-]+$/.test(id))) throw new Error('That Google Drive link does not contain a file ID.');\
  const clientId = google ? googleClientId : microsoftClientId;\
  if (!clientId) throw new Error('Set the provider OAuth client ID in Preferences before saving to the cloud.');\
  let token;\
  if (google) {\
    if (!window.google?.accounts?.oauth2) throw new Error('Google sign-in is still loading. Close this dialog, wait a moment, and save again.');\
    token = await new Promise((resolve, reject) => {\
      const client = window.google.accounts.oauth2.initTokenClient({\
        client_id: clientId, scope: 'https://www.googleapis.com/auth/drive',\
        callback: response => {\
          if (response.error) reject(new Error(response.error_description || response.error));\
          else if (response.access_token) resolve(response.access_token);\
          else reject(new Error('Google sign-in returned no access token.'));\
        },\
        error_callback: error => reject(new Error(error.message || 'Google sign-in did not complete.'))\
      });\
      client.requestAccessToken({ prompt: 'consent' });\
    });\
  } else {\
    const popup = window.open('about:blank', 'ppt4me-cloud-oauth', 'popup,width=560,height=720');\
    if (!popup) throw new Error('The sign-in popup was blocked. Allow popups for this site and save again.');\
    const random = new Uint8Array(48);\
    crypto.getRandomValues(random);\
    const verifier = btoa(String.fromCharCode(...random)).replace(/\\+/g, '-').replace(/\\//g, '_').replace(/=+$/, '');\
    const state = btoa(String.fromCharCode(...crypto.getRandomValues(new Uint8Array(24)))).replace(/\\+/g, '-').replace(/\\//g, '_').replace(/=+$/, '');\
    const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(verifier));\
    const challenge = btoa(String.fromCharCode(...new Uint8Array(digest))).replace(/\\+/g, '-').replace(/\\//g, '_').replace(/=+$/, '');\
    const redirect = location.origin + location.pathname;\
    const scope = 'https://graph.microsoft.com/Files.ReadWrite.All https://graph.microsoft.com/User.Read';\
    const auth = new URL('https://login.microsoftonline.com/common/oauth2/v2.0/authorize');\
    auth.searchParams.set('client_id', clientId);\
    auth.searchParams.set('redirect_uri', redirect);\
    auth.searchParams.set('response_type', 'code');\
    auth.searchParams.set('response_mode', 'query');\
    auth.searchParams.set('state', state);\
    auth.searchParams.set('code_challenge', challenge);\
    auth.searchParams.set('code_challenge_method', 'S256');\
    auth.searchParams.set('prompt', 'select_account');\
    auth.searchParams.set('scope', scope);\
    popup.location = auth.toString();\
    const code = await new Promise((resolve, reject) => {\
      const timer = setTimeout(() => finish(new Error('Sign-in timed out.')), 180000);\
      const finish = (error, value) => { clearTimeout(timer); window.removeEventListener('message', receive); if (error) reject(error); else resolve(value); };\
      const receive = event => {\
        if (event.origin !== location.origin || event.source !== popup || event.data?.type !== 'ppt4me-cloud-oauth') return;\
        const params = new URLSearchParams(String(event.data.search || '').replace(/^\\?/, '') || String(event.data.hash || '').replace(/^#/, ''));\
        if (params.get('state') !== state) return finish(new Error('OAuth state validation failed. Start sign-in again.'));\
        if (params.has('error')) return finish(new Error(params.get('error_description') || params.get('error')));\
        const returnedCode = params.get('code');\
        if (!returnedCode) return finish(new Error('The OAuth provider returned no authorization code.'));\
        finish(null, returnedCode);\
      };\
      window.addEventListener('message', receive);\
    });\
    const tokenResponse = await fetch('https://login.microsoftonline.com/common/oauth2/v2.0/token', {\
      method: 'POST', credentials: 'omit', headers: { 'Content-Type': 'application/x-www-form-urlencoded' },\
      body: new URLSearchParams({ client_id: clientId, code, code_verifier: verifier, grant_type: 'authorization_code', redirect_uri: redirect, scope })\
    });\
    const tokenData = await tokenResponse.json();\
    if (!tokenResponse.ok || !tokenData.access_token) throw new Error(tokenData.error_description || tokenData.error || 'OAuth token exchange failed. Check the client ID and redirect URL.');\
    token = tokenData.access_token;\
  }\
  const encoded = btoa(String.fromCharCode(...new TextEncoder().encode(input))).replace(/\\+/g, '-').replace(/\\//g, '_').replace(/=+$/, '');\
  let target;\
  let name = 'cloud-presentation.pptx';\
  if (google) {\
    const metadataResponse = await fetch('https://www.googleapis.com/drive/v3/files/' + encodeURIComponent(id) + '?fields=name,mimeType,capabilities(canEdit,canModifyContent)', { credentials: 'omit', headers: { Authorization: 'Bearer ' + token } });\
    if (!metadataResponse.ok) throw new Error('Google Drive could not verify this file or your access (HTTP ' + metadataResponse.status + ').');\
    const metadata = await metadataResponse.json();\
    if (!metadata.capabilities?.canEdit || !metadata.capabilities?.canModifyContent) throw new Error('This Google Drive link does not grant edit access to the signed-in account.');\
    if (metadata.mimeType !== 'application/vnd.openxmlformats-officedocument.presentationml.presentation') throw new Error('Saving back requires a PowerPoint (.pptx) file. Google Slides files must be saved as a separate copy.');\
    name = metadata.name || name;\
    target = 'https://www.googleapis.com/upload/drive/v3/files/' + encodeURIComponent(id) + '?uploadType=resumable';\
  } else {\
    const metadataResponse = await fetch('https://graph.microsoft.com/v1.0/shares/u!' + encoded + '/driveItem', { credentials: 'omit', headers: { Authorization: 'Bearer ' + token } });\
    if (!metadataResponse.ok) throw new Error('OneDrive could not verify this file or your access (HTTP ' + metadataResponse.status + ').');\
    const metadata = await metadataResponse.json();\
    const item = metadata.remoteItem || metadata;\
    name = item.name || metadata.name || name;\
    const driveId = item.parentReference?.driveId || metadata.parentReference?.driveId;\
    const itemId = item.id || metadata.id;\
    if (!driveId || !itemId) throw new Error('OneDrive did not return a writable file identifier.');\
    if (!/\\.pptx$/i.test(name) || !(item.file || metadata.file)) throw new Error('Saving back requires a PowerPoint (.pptx) file.');\
    target = 'https://graph.microsoft.com/v1.0/drives/' + encodeURIComponent(driveId) + '/items/' + encodeURIComponent(itemId) + '/content';\
  }\
  const bytes = new Uint8Array(sourceBytes);\
  if (!bytes.length) throw new Error('There is no presentation data to save.');\
  if (bytes.length > 262144000) throw new Error('This file exceeds the provider direct-upload limit of 250 MB.');\
  let response;\
  if (google) {\
    const session = await fetch(target, { method: 'PATCH', credentials: 'omit', headers: { Authorization: 'Bearer ' + token, 'X-Upload-Content-Type': 'application/vnd.openxmlformats-officedocument.presentationml.presentation', 'X-Upload-Content-Length': String(bytes.length) } });\
    if (!session.ok) throw new Error('Could not start the Google Drive upload (HTTP ' + session.status + ').');\
    const uploadUrl = session.headers.get('Location');\
    if (!uploadUrl) throw new Error('Google Drive did not return a resumable upload URL.');\
    response = await fetch(uploadUrl, { method: 'PUT', credentials: 'omit', headers: { Authorization: 'Bearer ' + token, 'Content-Type': 'application/vnd.openxmlformats-officedocument.presentationml.presentation' }, body: bytes });\
  } else {\
    response = await fetch(target, { method: 'PUT', credentials: 'omit', headers: { Authorization: 'Bearer ' + token, 'Content-Type': 'application/vnd.openxmlformats-officedocument.presentationml.presentation' }, body: bytes });\
  }\
  if (!response.ok) {\
    let detail = '';\
    try { const body = await response.json(); detail = body.error?.message || ''; } catch (_) {}\
    throw new Error('Could not save ' + name + ' (HTTP ' + response.status + ')' + (detail ? ': ' + detail : '. Check that the share link grants edit access.'));\
  }\
  return { name };\
}\
")]
extern "C" {
    fn ppt4me_finish_cloud_oauth_popup() -> bool;
    fn ppt4me_prepare_google_identity();
    #[wasm_bindgen(catch)]
    fn ppt4me_download_cloud_share(url: &str, google_client_id: &str, microsoft_client_id: &str, authenticate: bool) -> Result<Promise, JsValue>;
    #[wasm_bindgen(catch)]
    fn ppt4me_save_cloud_share(url: &str, google_client_id: &str, microsoft_client_id: &str, bytes: &Uint8Array) -> Result<Promise, JsValue>;
}

#[derive(Default)]
struct State {
    result: Option<Result<(String, Vec<u8>), String>>,
    running: bool,
    save_result: Option<Result<(), String>>,
    saving: bool,
}

pub(crate) fn services(ctx: egui::Context) -> CloudOpenServices {
    let state = Rc::new(RefCell::new(State::default()));
    let request_state = state.clone();
    let request_ctx = ctx.clone();
    let result_state = state.clone();
    let save_state = state.clone();
    let save_ctx = ctx.clone();
    let save_result_state = state;
    CloudOpenServices {
        prepare_google_oauth: Box::new(ppt4me_prepare_google_identity),
        request: Box::new(move |url, oauth, authenticate| {
            let already_running = request_state.borrow().running;
            if already_running {
                request_state.borrow_mut().result = Some(Err("A cloud file is already opening.".into()));
                return;
            }
            request_state.borrow_mut().running = true;
            let promise = match ppt4me_download_cloud_share(&url, &oauth.google_client_id, &oauth.microsoft_client_id, authenticate) {
                Ok(promise) => promise,
                Err(error) => {
                    let mut state = request_state.borrow_mut();
                    state.running = false;
                    state.result = Some(Err(js_error(error)));
                    request_ctx.request_repaint();
                    return;
                }
            };
            let state = request_state.clone();
            let ctx = request_ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result = async {
                    let value = JsFuture::from(promise).await.map_err(js_error)?;
                    let name = Reflect::get(&value, &JsValue::from_str("name"))
                        .map_err(js_error)?
                        .as_string()
                        .filter(|name| !name.trim().is_empty())
                        .unwrap_or_else(|| "cloud-presentation.pptx".into());
                    let raw = Reflect::get(&value, &JsValue::from_str("bytes")).map_err(js_error)?;
                    let bytes = Uint8Array::new(&raw).to_vec();
                    Ok((name, bytes))
                }
                .await;
                let mut state = state.borrow_mut();
                state.running = false;
                state.result = Some(result);
                ctx.request_repaint();
            });
        }),
        save: Box::new(move |url, oauth, bytes| {
            if save_state.borrow().saving {
                save_state.borrow_mut().save_result = Some(Err("A cloud save is already in progress.".into()));
                return;
            }
            save_state.borrow_mut().saving = true;
            let raw = Uint8Array::from(bytes.as_slice());
            let promise = match ppt4me_save_cloud_share(&url, &oauth.google_client_id, &oauth.microsoft_client_id, &raw) {
                Ok(promise) => promise,
                Err(error) => {
                    let mut state = save_state.borrow_mut();
                    state.saving = false;
                    state.save_result = Some(Err(js_error(error)));
                    save_ctx.request_repaint();
                    return;
                }
            };
            let state = save_state.clone();
            let ctx = save_ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result = JsFuture::from(promise).await.map(|_| ()).map_err(js_error);
                let mut state = state.borrow_mut();
                state.saving = false;
                state.save_result = Some(result);
                ctx.request_repaint();
            });
        }),
        take_result: Box::new(move || result_state.borrow_mut().result.take()),
        take_save_result: Box::new(move || save_result_state.borrow_mut().save_result.take()),
    }
}

pub(crate) fn finish_oauth_popup() -> bool {
    ppt4me_finish_cloud_oauth_popup()
}

fn js_error(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| {
        Reflect::get(&error, &JsValue::from_str("message"))
            .ok()
            .and_then(|message| message.as_string())
            .unwrap_or_else(|| "The provider link could not be downloaded. Check the link and browser network access.".into())
    })
}
