/// The browser-owned connection to the presenter window.
#[derive(Default)]
pub struct Services {
    /// Presenter popup link; absent on native hosts.
    pub presenter: Option<Box<dyn craft::web_host::link::WindowLink>>,
    /// Web-only draft storage; presentation bytes remain inside this browser.
    pub browser_recovery: Option<BrowserRecoveryServices>,
    /// Browser preference hooks for settings that also have a web-only default.
    pub language_changed: Option<Box<dyn FnMut(&str)>>,
    pub default_font_changed: Option<Box<dyn FnMut(Option<&str>)>>,
    /// Browser-owned open and save bridge for supported cloud sharing links and OAuth.
    #[cfg(target_arch = "wasm32")]
    pub cloud_open: Option<CloudOpenServices>,
}

/// Browser fetch callbacks used by the shared cloud-link dialog.
#[cfg(target_arch = "wasm32")]
pub struct CloudOpenServices {
    /// Load browser OAuth support before the user starts sign-in.
    pub prepare_google_oauth: Box<dyn FnMut()>,
    /// Begin downloading the file named by a cloud share link.
    pub request: Box<dyn FnMut(String, crate::settings::CloudOAuthSettings, bool)>,
    /// List supported account files after the browser OAuth flow completes.
    pub browse: Box<dyn FnMut(crate::cloud_open::CloudProvider, crate::settings::CloudOAuthSettings)>,
    /// Take a completed account file listing.
    pub take_browse_result: Box<dyn FnMut() -> Option<Result<Vec<crate::cloud_open::CloudListFile>, String>>>,
    /// Open one file selected from the account listing.
    pub open_file: Box<dyn FnMut(crate::cloud_open::CloudListFile, crate::settings::CloudOAuthSettings)>,
    /// Take the completed download, if one is ready.
    pub take_result: Box<dyn FnMut() -> Option<Result<(String, Vec<u8>), String>>>,
    /// Write a presentation back to a writable cloud share link.
    pub save: Box<dyn FnMut(String, Option<crate::cloud_open::CloudFileSource>, crate::settings::CloudOAuthSettings, String, Vec<u8>)>,
    /// Take the result of the most recent cloud save.
    pub take_save_result: Box<dyn FnMut() -> Option<Result<crate::cloud_open::CloudSaveReceipt, String>>>,
}

/// Browser-local presentations shown by the web start screen.
pub struct BrowserRecoveryServices {
    pub drafts: Box<dyn Fn(&str) -> Option<Vec<BrowserDraft>>>,
    pub act: Box<dyn Fn(DraftAction, &str)>,
    pub fragile: Box<dyn Fn() -> bool>,
    pub open_draft: Box<dyn Fn() -> Option<bool>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BrowserDraft {
    pub id: String,
    pub name: String,
    pub saved: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftAction {
    Open,
    Download,
    Discard,
    DiscardAll,
}
