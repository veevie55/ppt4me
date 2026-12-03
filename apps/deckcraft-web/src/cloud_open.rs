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
async function ppt4me_cloud_access_token(provider, clientId, scope) {\
  if (!clientId) throw new Error('Set the provider OAuth client ID in Preferences before signing in.');\
  if (provider === 'google_drive') {\
    if (!window.google?.accounts?.oauth2) throw new Error('Google sign-in is still loading. Close this dialog, wait a moment, and try again.');\
    return await new Promise((resolve, reject) => {\
      const client = window.google.accounts.oauth2.initTokenClient({\
        client_id: clientId, scope,\
        callback: response => {\
          if (response.error) reject(new Error(response.error_description || response.error));\
          else if (response.access_token) resolve(response.access_token);\
          else reject(new Error('Google sign-in returned no access token.'));\
        },\
        error_callback: error => reject(new Error(error.message || 'Google sign-in did not complete.'))\
      });\
      client.requestAccessToken({ prompt: 'consent' });\
    });\
  }\
  const popup = window.open('about:blank', 'ppt4me-cloud-oauth', 'popup,width=560,height=720');\
  if (!popup) throw new Error('The sign-in popup was blocked. Allow popups for this site and try again.');\
  const toBase64Url = bytes => btoa(String.fromCharCode(...bytes)).split('+').join('-').split('/').join('_').split('=').join('');\
  const random = new Uint8Array(48);\
  crypto.getRandomValues(random);\
  const verifier = toBase64Url(random);\
  const randomState = new Uint8Array(24);\
  crypto.getRandomValues(randomState);\
  const state = toBase64Url(randomState);\
  const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(verifier));\
  const challenge = toBase64Url(new Uint8Array(digest));\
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
  auth.searchParams.set('scope', scope);\
  popup.location = auth.toString();\
  const code = await new Promise((resolve, reject) => {\
    const timer = setTimeout(() => finish(new Error('Sign-in timed out.')), 180000);\
    const finish = (error, value) => { clearTimeout(timer); window.removeEventListener('message', receive); if (error) reject(error); else resolve(value); };\
    const receive = event => {\
      if (event.origin !== location.origin || event.source !== popup || event.data?.type !== 'ppt4me-cloud-oauth') return;\
      const params = new URLSearchParams(String(event.data.search || '').split('?').join('') || String(event.data.hash || '').split('#').join(''));\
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
  return tokenData.access_token;\
}\
export async function ppt4me_list_cloud_files(provider, googleClientId, microsoftClientId) {\
  const google = provider === 'google_drive';\
  if (!google && provider !== 'one_drive') throw new Error('Unknown cloud provider.');\
  const token = await ppt4me_cloud_access_token(provider, google ? googleClientId : microsoftClientId, google\
    ? 'https://www.googleapis.com/auth/drive.readonly'\
    : 'https://graph.microsoft.com/Files.Read https://graph.microsoft.com/User.Read');\
  const supported = name => ['.pptx', '.pptm', '.ppsx', '.ppsm', '.potx', '.potm', '.ppt', '.pps'].some(ext => name.toLowerCase().endsWith(ext));\
  if (google) {\
    const query = String.fromCharCode(39) + 'root' + String.fromCharCode(39) + ' in parents and trashed = false';\
    const response = await fetch('https://www.googleapis.com/drive/v3/files?q=' + encodeURIComponent(query) + '&spaces=drive&pageSize=100&orderBy=name&fields=files(id,name,mimeType,webViewLink,version)', {\
      credentials: 'omit', headers: { Authorization: 'Bearer ' + token }\
    });\
    if (!response.ok) throw new Error('Google Drive could not list files (HTTP ' + response.status + '). Check OAuth permissions.');\
    const data = await response.json();\
    const files = (data.files || []).flatMap(file => {\
      const slides = file.mimeType === 'application/vnd.google-apps.presentation';\
      let name = String(file.name || '');\
      if (slides && !supported(name)) name += '.gslides';\
      if (!supported(name) && !name.toLowerCase().endsWith('.gslides')) return [];\
      return [{ name, url: file.webViewLink || (slides ? 'https://docs.google.com/presentation/d/' : 'https://drive.google.com/file/d/') + encodeURIComponent(file.id) + (slides ? '/edit' : '/view'), source: { provider, id: file.id, mimeType: file.mimeType || null, driveId: null, parentId: null, eTag: null, version: file.version || null, resourceKey: null } }];\
    });\
    return JSON.stringify(files);\
  }\
  const response = await fetch('https://graph.microsoft.com/v1.0/me/drive/root/children?$top=100&$select=id,name,file,folder,webUrl,parentReference,eTag', {\
    credentials: 'omit', headers: { Authorization: 'Bearer ' + token }\
  });\
  if (!response.ok) throw new Error('OneDrive could not list files (HTTP ' + response.status + '). Check OAuth permissions.');\
  const data = await response.json();\
  const files = (data.value || []).flatMap(item => {\
    const name = String(item.name || '');\
    const driveId = item.parentReference?.driveId;\
    if (!item.file || !supported(name) || !item.id || !driveId) return [];\
    return [{ name, url: item.webUrl || '', source: { provider, id: item.id, mimeType: item.file.mimeType || null, driveId, parentId: item.parentReference?.id || null, eTag: item.eTag || null, version: null, resourceKey: null } }];\
  });\
  return JSON.stringify(files);\
}\
export async function ppt4me_download_cloud_file(fileJson, googleClientId, microsoftClientId) {\
  const file = JSON.parse(fileJson);\
  const source = file.source;\
  if (!source?.id || !['google_drive', 'one_drive'].includes(source.provider)) throw new Error('The selected cloud file has no valid account identifier.');\
  const google = source.provider === 'google_drive';\
  const token = await ppt4me_cloud_access_token(source.provider, google ? googleClientId : microsoftClientId, google\
    ? 'https://www.googleapis.com/auth/drive.readonly'\
    : 'https://graph.microsoft.com/Files.Read https://graph.microsoft.com/User.Read');\
  let target;\
  if (google) {\
    target = source.mimeType === 'application/vnd.google-apps.presentation'\
      ? 'https://www.googleapis.com/drive/v3/files/' + encodeURIComponent(source.id) + '/export?mimeType=application%2Fvnd.openxmlformats-officedocument.presentationml.presentation'\
      : 'https://www.googleapis.com/drive/v3/files/' + encodeURIComponent(source.id) + '?alt=media';\
  } else {\
    if (!source.driveId) throw new Error('OneDrive did not return the selected file drive ID.');\
    target = 'https://graph.microsoft.com/v1.0/drives/' + encodeURIComponent(source.driveId) + '/items/' + encodeURIComponent(source.id) + '/content';\
  }\
  const response = await fetch(target, { credentials: 'omit', redirect: 'follow', headers: { Authorization: 'Bearer ' + token } });\
  if (!response.ok) throw new Error('The provider could not download this file (HTTP ' + response.status + '). Check OAuth permissions.');\
  const contentType = response.headers.get('content-type') || '';\
  if (contentType.toLowerCase().includes('text/html')) throw new Error('The provider returned a sign-in page. Check the OAuth permissions and account.');\
  const bytes = new Uint8Array(await response.arrayBuffer());\
  if (!bytes.length) throw new Error('The selected cloud file is empty.');\
  if (bytes.length > 268435456) throw new Error('The selected file is larger than the 256 MB import limit.');\
  let name = String(file.name || 'cloud-presentation.pptx');\
  if (source.mimeType === 'application/vnd.google-apps.presentation' && name.toLowerCase().endsWith('.gslides')) name = name.slice(0, -8) + '.pptx';\
  return { name, bytes };\
}\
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
export async function ppt4me_save_cloud_share(input, sourceJson, googleClientId, microsoftClientId, outputName, sourceBytes) {\
  const url = new URL(input);\
  if (url.protocol !== 'https:') throw new Error('Use an HTTPS sharing link.');\
  const host = url.hostname.toLowerCase();\
  const source = sourceJson ? JSON.parse(sourceJson) : null;\
  const google = source ? source.provider === 'google_drive' : host === 'drive.google.com' || host === 'docs.google.com';\
  const microsoft = source ? source.provider === 'one_drive' : host === '1drv.ms' || host === 'onedrive.live.com' || host.endsWith('.sharepoint.com');\
  if (!google && !microsoft) throw new Error('Enter an HTTPS sharing link from Google Drive or OneDrive.');\
  const id = source?.id || url.pathname.match('/(?:file|presentation|document|spreadsheets)/d/([^/]+)')?.[1] || url.searchParams.get('id');\
  if (google && (!id || !/^[A-Za-z0-9_-]+$/.test(id))) throw new Error('That Google Drive link does not contain a file ID.');\
  const clientId = google ? googleClientId : microsoftClientId;\
  if (!clientId) throw new Error('Set the provider OAuth client ID in Preferences before saving to the cloud.');\
  let token;\
  if (source) {\
    token = await ppt4me_cloud_access_token(source.provider, clientId, google\
      ? 'https://www.googleapis.com/auth/drive'\
      : 'https://graph.microsoft.com/Files.ReadWrite.All https://graph.microsoft.com/User.Read');\
  } else if (google) {\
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
    const toBase64Url = bytes => btoa(String.fromCharCode(...bytes)).split('+').join('-').split('/').join('_').split('=').join('');\
    const random = new Uint8Array(48);\
    crypto.getRandomValues(random);\
    const verifier = toBase64Url(random);\
    const randomState = new Uint8Array(24);\
    crypto.getRandomValues(randomState);\
    const state = toBase64Url(randomState);\
    const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(verifier));\
    const challenge = toBase64Url(new Uint8Array(digest));\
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
      const finish = (error, value) => {\
        clearTimeout(timer);\
        window.removeEventListener('message', receive);\
        if (error) reject(error);\
        else resolve(value);\
      };\
      const receive = event => {\
        if (event.origin !== location.origin || event.source !== popup || event.data?.type !== 'ppt4me-cloud-oauth') return;\
        const params = new URLSearchParams(String(event.data.search || '').split('?').join('') || String(event.data.hash || '').split('#').join(''));\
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
  const bytes = new Uint8Array(sourceBytes);\
  if (!bytes.length) throw new Error('There is no presentation data to save.');\
  if (bytes.length > 262144000) throw new Error('This file exceeds the provider upload limit of 250 MB.');\
  const format = outputName.slice(outputName.lastIndexOf('.') + 1).toLowerCase();\
  const officeTypes = {\
    pptx: 'application/vnd.openxmlformats-officedocument.presentationml.presentation',\
    pptm: 'application/vnd.ms-powerpoint.presentation.macroEnabled.12',\
    ppsx: 'application/vnd.openxmlformats-officedocument.presentationml.slideshow',\
    ppsm: 'application/vnd.ms-powerpoint.slideshow.macroEnabled.12',\
    potx: 'application/vnd.openxmlformats-officedocument.presentationml.template',\
    potm: 'application/vnd.ms-powerpoint.template.macroEnabled.12'\
  };\
  const contentType = officeTypes[format];\
  if (!contentType) throw new Error('This PowerPoint format cannot be saved to the cloud.');\
  const errorMessage = async (response, action) => {\
    let detail = '';\
    try {\
      const body = await response.json();\
      detail = body.error?.message || body.error_description || '';\
    } catch (_) {}\
    return action + ' (HTTP ' + response.status + ')' + (detail ? ': ' + detail : '. Check that the share link grants edit access.');\
  };\
  if (google) {\
    const metadataResponse = await fetch('https://www.googleapis.com/drive/v3/files/' + encodeURIComponent(id) + '?supportsAllDrives=true&fields=id,name,mimeType,parents,webViewLink,version,capabilities(canEdit,canModifyContent)', {\
      credentials: 'omit', headers: { Authorization: 'Bearer ' + token }\
    });\
    if (!metadataResponse.ok) throw new Error(await errorMessage(metadataResponse, 'Google Drive could not verify this file or your access'));\
    const metadata = await metadataResponse.json();\
    if (!metadata.capabilities?.canEdit || !metadata.capabilities?.canModifyContent) throw new Error('This Google Drive link does not grant edit access to the signed-in account.');\
    const sourceName = metadata.name || outputName;\
    const sourceLower = sourceName.toLowerCase();\
    const sourceExtension = sourceLower.includes('.') ? sourceLower.slice(sourceLower.lastIndexOf('.') + 1) : '';\
    const googleSlides = metadata.mimeType === 'application/vnd.google-apps.presentation';\
    const legacy = sourceExtension === 'ppt' || sourceExtension === 'pps';\
    if (!googleSlides && !legacy && sourceExtension !== format) throw new Error('Google Drive returned a different file type than the one opened. The original was left unchanged.');\
    if (!googleSlides && !legacy && metadata.mimeType !== contentType) throw new Error('The Google Drive file type does not match its PowerPoint extension. The original was left unchanged.');\
    if (legacy && ((sourceExtension === 'ppt' && format !== 'pptx') || (sourceExtension === 'pps' && format !== 'ppsx'))) throw new Error('Legacy PowerPoint files must be saved as a new .pptx or .ppsx file.');\
    const createCopy = legacy;\
    let savedName = googleSlides && !legacy ? sourceName : outputName;\
    let fileMetadata;\
    if (legacy) {\
      fileMetadata = { name: outputName, mimeType: contentType };\
    } else if (googleSlides) {\
      fileMetadata = { mimeType: 'application/vnd.google-apps.presentation' };\
    }\
    if (metadata.parents?.length && createCopy) fileMetadata.parents = [metadata.parents[0]];\
    const base = createCopy\
      ? 'https://www.googleapis.com/upload/drive/v3/files?uploadType=resumable&supportsAllDrives=true&fields=id,name,webViewLink'\
      : 'https://www.googleapis.com/upload/drive/v3/files/' + encodeURIComponent(id) + '?uploadType=resumable&supportsAllDrives=true';\
    const session = await fetch(base, {\
      method: createCopy ? 'POST' : 'PATCH',\
      credentials: 'omit',\
      headers: {\
        Authorization: 'Bearer ' + token,\
        'Content-Type': createCopy || googleSlides ? 'application/json; charset=UTF-8' : 'application/json',\
        'X-Upload-Content-Type': contentType,\
        'X-Upload-Content-Length': String(bytes.length)\
      },\
      ...(createCopy || googleSlides ? { body: JSON.stringify(fileMetadata) } : {})\
    });\
    if (!session.ok) throw new Error(await errorMessage(session, 'Could not start the Google Drive upload'));\
    const uploadUrl = session.headers.get('Location');\
    if (!uploadUrl) throw new Error('Google Drive did not return a resumable upload URL.');\
    const response = await fetch(uploadUrl, {\
      method: 'PUT', credentials: 'omit',\
      headers: { Authorization: 'Bearer ' + token, 'Content-Type': contentType },\
      body: bytes\
    });\
    if (!response.ok) throw new Error(await errorMessage(response, 'Could not save ' + savedName));\
    let saved = {};\
    try { saved = await response.json(); } catch (_) {}\
    const resultName = saved.name || savedName;\
    const resultUrl = saved.webViewLink || (saved.id ? 'https://drive.google.com/file/d/' + saved.id + '/view' : null);\
    const savedSource = source ? { provider: 'google_drive', id: saved.id || id, mimeType: googleSlides ? 'application/vnd.google-apps.presentation' : contentType, driveId: null, parentId: null, eTag: null, version: saved.version || metadata.version || source.version || null, resourceKey: source.resourceKey || null } : null;\
    return { name: resultName, url: resultUrl, createdCopy: createCopy, source: savedSource };\
  }\
  const encoded = btoa(String.fromCharCode(...new TextEncoder().encode(input))).split('+').join('-').split('/').join('_').split('=').join('');\
  const metadataTarget = source\
    ? 'https://graph.microsoft.com/v1.0/drives/' + encodeURIComponent(source.driveId) + '/items/' + encodeURIComponent(source.id) + '?$select=id,name,file,parentReference,eTag,webUrl'\
    : 'https://graph.microsoft.com/v1.0/shares/u!' + encoded + '/driveItem';\
  if (source && (!source.driveId || !source.id)) throw new Error('OneDrive did not return a writable file identifier.');\
  const metadataResponse = await fetch(metadataTarget, {\
    credentials: 'omit', headers: { Authorization: 'Bearer ' + token }\
  });\
  if (!metadataResponse.ok) throw new Error(await errorMessage(metadataResponse, 'OneDrive could not verify this file or your access'));\
  const metadata = await metadataResponse.json();\
  const item = source ? metadata : metadata.remoteItem || metadata;\
  if (source?.eTag && item.eTag && source.eTag !== item.eTag) throw new Error('This OneDrive file changed after it was opened. Reopen the latest version before saving.');\
  const sourceName = item.name || metadata.name || outputName;\
  const sourceLower = sourceName.toLowerCase();\
  const sourceExtension = sourceLower.includes('.') ? sourceLower.slice(sourceLower.lastIndexOf('.') + 1) : '';\
  const legacy = sourceExtension === 'ppt' || sourceExtension === 'pps';\
  if (!legacy && sourceExtension !== format) throw new Error('OneDrive returned a different file type than the one opened. The original was left unchanged.');\
  if (legacy && ((sourceExtension === 'ppt' && format !== 'pptx') || (sourceExtension === 'pps' && format !== 'ppsx'))) throw new Error('Legacy PowerPoint files must be saved as a new .pptx or .ppsx file.');\
  if (!(item.file || metadata.file)) throw new Error('The OneDrive share does not point to a presentation file.');\
  const driveId = source?.driveId || item.parentReference?.driveId || metadata.parentReference?.driveId;\
  const itemId = item.id || metadata.id;\
  if (!driveId || !itemId) throw new Error('OneDrive did not return a writable file identifier.');\
  if (!legacy && item.file?.mimeType && item.file.mimeType !== contentType) throw new Error('The OneDrive file type does not match its PowerPoint extension. The original was left unchanged.');\
  if (!legacy) {\
    const target = 'https://graph.microsoft.com/v1.0/drives/' + encodeURIComponent(driveId) + '/items/' + encodeURIComponent(itemId) + '/content';\
    const response = await fetch(target, {\
      method: 'PUT', credentials: 'omit',\
      headers: { Authorization: 'Bearer ' + token, 'Content-Type': contentType, ...(source?.eTag ? { 'If-Match': source.eTag } : {}) },\
      body: bytes\
    });\
    if (!response.ok) throw new Error(await errorMessage(response, 'Could not save ' + sourceName));\
    let saved = {};\
    try { saved = await response.json(); } catch (_) {}\
    const savedSource = source ? { provider: 'one_drive', id: saved.id || itemId, mimeType: saved.file?.mimeType || item.file?.mimeType || contentType, driveId, parentId: saved.parentReference?.id || item.parentReference?.id || source.parentId || null, eTag: saved.eTag || null, version: null, resourceKey: null } : null;\
    return { name: saved.name || outputName, url: source ? saved.webUrl || null : null, createdCopy: false, source: savedSource };\
  }\
  const parentId = item.parentReference?.id || metadata.parentReference?.id;\
  if (!parentId) throw new Error('OneDrive did not return the source folder needed to save a new PowerPoint copy.');\
  const sessionTarget = 'https://graph.microsoft.com/v1.0/drives/' + encodeURIComponent(driveId) + '/items/' + encodeURIComponent(parentId) + ':/' + encodeURIComponent(outputName) + ':/createUploadSession';\
  const sessionResponse = await fetch(sessionTarget, {\
    method: 'POST', credentials: 'omit',\
    headers: { Authorization: 'Bearer ' + token, 'Content-Type': 'application/json' },\
    body: JSON.stringify({ item: { '@microsoft.graph.conflictBehavior': 'rename', name: outputName } })\
  });\
  if (!sessionResponse.ok) throw new Error(await errorMessage(sessionResponse, 'Could not start a new OneDrive file upload'));\
  const uploadSession = await sessionResponse.json();\
  const uploadUrl = uploadSession.uploadUrl;\
  if (!uploadUrl) throw new Error('OneDrive did not return an upload URL.');\
  const chunkSize = 10485760;\
  let saved = {};\
  for (let start = 0; start < bytes.length; start += chunkSize) {\
    const end = Math.min(start + chunkSize, bytes.length);\
    const part = bytes.slice(start, end);\
    const response = await fetch(uploadUrl, {\
      method: 'PUT', credentials: 'omit',\
      headers: { 'Content-Range': 'bytes ' + start + '-' + (end - 1) + '/' + bytes.length },\
      body: part\
    });\
    if (!response.ok) throw new Error(await errorMessage(response, 'Could not upload the new OneDrive file'));\
    if (end === bytes.length) {\
      try { saved = await response.json(); } catch (_) {}\
    }\
  }\
  const savedSource = source && saved.id ? { provider: 'one_drive', id: saved.id, mimeType: saved.file?.mimeType || contentType, driveId: saved.parentReference?.driveId || driveId, parentId: saved.parentReference?.id || parentId, eTag: saved.eTag || null, version: null, resourceKey: null } : null;\
  return { name: saved.name || outputName, url: saved.webUrl || null, createdCopy: true, source: savedSource };\
}\
")]
extern "C" {
    fn ppt4me_finish_cloud_oauth_popup() -> bool;
    fn ppt4me_prepare_google_identity();
    #[wasm_bindgen(catch)]
    fn ppt4me_download_cloud_share(url: &str, google_client_id: &str, microsoft_client_id: &str, authenticate: bool) -> Result<Promise, JsValue>;
    #[wasm_bindgen(catch)]
    fn ppt4me_list_cloud_files(provider: &str, google_client_id: &str, microsoft_client_id: &str) -> Result<Promise, JsValue>;
    #[wasm_bindgen(catch)]
    fn ppt4me_download_cloud_file(file_json: &str, google_client_id: &str, microsoft_client_id: &str) -> Result<Promise, JsValue>;
    #[wasm_bindgen(catch)]
    fn ppt4me_save_cloud_share(
        url: &str,
        source_json: &str,
        google_client_id: &str,
        microsoft_client_id: &str,
        output_name: &str,
        bytes: &Uint8Array,
    ) -> Result<Promise, JsValue>;
}

#[derive(Default)]
struct State {
    result: Option<Result<(String, Vec<u8>), String>>,
    running: bool,
    browse_result: Option<Result<Vec<deckcraft_ui_egui::cloud_open::CloudListFile>, String>>,
    browsing: bool,
    save_result: Option<Result<deckcraft_ui_egui::cloud_open::CloudSaveReceipt, String>>,
    saving: bool,
}

pub(crate) fn services(ctx: egui::Context) -> CloudOpenServices {
    let state = Rc::new(RefCell::new(State::default()));
    let request_state = state.clone();
    let request_ctx = ctx.clone();
    let result_state = state.clone();
    let browse_state = state.clone();
    let browse_ctx = ctx.clone();
    let browse_result_state = state.clone();
    let open_file_state = state.clone();
    let open_file_ctx = ctx.clone();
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
        browse: Box::new(move |provider, oauth| {
            if browse_state.borrow().browsing {
                browse_state.borrow_mut().browse_result = Some(Err("A cloud file list is already loading.".into()));
                return;
            }
            let provider = match provider {
                deckcraft_ui_egui::cloud_open::CloudProvider::GoogleDrive => "google_drive",
                deckcraft_ui_egui::cloud_open::CloudProvider::OneDrive => "one_drive",
            };
            browse_state.borrow_mut().browsing = true;
            let promise = match ppt4me_list_cloud_files(provider, &oauth.google_client_id, &oauth.microsoft_client_id) {
                Ok(promise) => promise,
                Err(error) => {
                    let mut state = browse_state.borrow_mut();
                    state.browsing = false;
                    state.browse_result = Some(Err(js_error(error)));
                    browse_ctx.request_repaint();
                    return;
                }
            };
            let state = browse_state.clone();
            let ctx = browse_ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result: Result<Vec<deckcraft_ui_egui::cloud_open::CloudListFile>, String> = JsFuture::from(promise)
                    .await
                    .map_err(js_error)
                    .and_then(|value| value.as_string().ok_or_else(|| "The cloud provider returned an invalid file list.".to_owned()))
                    .and_then(|json| serde_json::from_str::<Vec<deckcraft_ui_egui::cloud_open::CloudListFile>>(&json).map_err(|error| format!("The cloud provider returned an invalid file list: {error}")));
                let mut state = state.borrow_mut();
                state.browsing = false;
                state.browse_result = Some(result);
                ctx.request_repaint();
            });
        }),
        take_browse_result: Box::new(move || browse_result_state.borrow_mut().browse_result.take()),
        open_file: Box::new(move |file, oauth| {
            if open_file_state.borrow().running {
                open_file_state.borrow_mut().result = Some(Err("A cloud file is already opening.".into()));
                return;
            }
            let file_json = match serde_json::to_string(&file) {
                Ok(json) => json,
                Err(error) => {
                    open_file_state.borrow_mut().result = Some(Err(format!("Could not encode the cloud file identity: {error}")));
                    open_file_ctx.request_repaint();
                    return;
                }
            };
            open_file_state.borrow_mut().running = true;
            let promise = match ppt4me_download_cloud_file(&file_json, &oauth.google_client_id, &oauth.microsoft_client_id) {
                Ok(promise) => promise,
                Err(error) => {
                    let mut state = open_file_state.borrow_mut();
                    state.running = false;
                    state.result = Some(Err(js_error(error)));
                    open_file_ctx.request_repaint();
                    return;
                }
            };
            let state = open_file_state.clone();
            let ctx = open_file_ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result = download_result(promise).await;
                let mut state = state.borrow_mut();
                state.running = false;
                state.result = Some(result);
                ctx.request_repaint();
            });
        }),
        save: Box::new(move |url, source, oauth, output_name, bytes| {
            if save_state.borrow().saving {
                save_state.borrow_mut().save_result = Some(Err("A cloud save is already in progress.".into()));
                return;
            }
            save_state.borrow_mut().saving = true;
            let raw = Uint8Array::from(bytes.as_slice());
            let source_json = match serde_json::to_string(&source) {
                Ok(json) => json,
                Err(error) => {
                    let mut state = save_state.borrow_mut();
                    state.saving = false;
                    state.save_result = Some(Err(format!("Could not encode the cloud file identity: {error}")));
                    save_ctx.request_repaint();
                    return;
                }
            };
            let promise = match ppt4me_save_cloud_share(&url, &source_json, &oauth.google_client_id, &oauth.microsoft_client_id, &output_name, &raw) {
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
                let result = JsFuture::from(promise).await.map_err(js_error).and_then(|value| {
                    let json = js_sys::JSON::stringify(&value).map_err(js_error)?.as_string().ok_or_else(|| "The cloud provider returned an invalid save receipt.".to_owned())?;
                    serde_json::from_str(&json).map_err(|error| format!("The cloud provider returned an invalid save receipt: {error}"))
                });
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

async fn download_result(promise: Promise) -> Result<(String, Vec<u8>), String> {
    let value = JsFuture::from(promise).await.map_err(js_error)?;
    let name = Reflect::get(&value, &JsValue::from_str("name"))
        .map_err(js_error)?
        .as_string()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "cloud-presentation.pptx".into());
    let raw = Reflect::get(&value, &JsValue::from_str("bytes")).map_err(js_error)?;
    Ok((name, Uint8Array::new(&raw).to_vec()))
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
