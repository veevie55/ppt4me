//! One background check at start-up (and on demand from Help) for a newer release, and the modal
//! prompt that offers to update and restart. The flow itself is `craft::update::updater::Updater`.

use craft::ui::dialog::{DialogHost, DialogResult};
use craft::ui::runtime::windows::{WindowAction, WindowHost};

use craft::update::stack_dialogs::{CheckChoice, UpdateCheckDialog};
use craft::update::updater::{self, Action, Status, Updater};

use crate::SlideApp;

const VERSION: &str = crate::flavor::version();

pub(crate) struct Runtime {
    updater: Updater,
    /// The desktop host turns the check at start on; tests and the web build leave it off.
    enabled: bool,
    check_requested: bool,
}

impl Default for Runtime {
    fn default() -> Self {
        Self { updater: Updater::new(&crate::UPDATE_APP, VERSION), enabled: false, check_requested: false }
    }
}

pub(crate) fn enable(app: &mut SlideApp) {
    app.updates_rt.enabled = true;
}

/// Help > Check for Updates…: runs a check and reports the outcome either way.
pub(crate) fn request_check(app: &mut SlideApp) -> Result<(), String> {
    if !matches!(app.updates_rt.updater.status(), Status::Checking) {
        app.updates_rt.check_requested = true;
    }
    Ok(())
}

/// Starts the helper of an update that is ready, so that it installs once the process has exited.
/// Later calls do nothing once the update has started.
pub(crate) fn start_pending_update(app: &mut SlideApp) {
    app.updates_rt.updater.start_pending_update();
}

pub(crate) fn tick(app: &mut SlideApp, ctx: &egui::Context) {
    let rt = &mut app.updates_rt;
    if std::mem::take(&mut rt.check_requested) {
        rt.updater.check_now();
    } else if rt.enabled {
        rt.updater.check_at_start();
    }
    rt.updater.tick(ctx);
}

/// Advances the update dialogs using the pump's already-locked host.
pub(crate) fn run(app: &mut SlideApp, ctx: &egui::Context, host: &mut DialogHost) {
    // Installation and closing wait until every document is saved.
    let clean = !app.session.documents().iter().any(|document| document.is_dirty());
    let action = app.updates_rt.updater.run(host, clean);
    apply_action(app, ctx, action);

    // Answered before the dialog is kept open below, so a dismissed result does not open again.
    match host.take::<UpdateCheckDialog>() {
        Some(DialogResult::Ok(CheckChoice::CheckNow | CheckChoice::CheckAgain)) => app.updates_rt.check_requested = true,
        Some(DialogResult::Ok(CheckChoice::RestartToUpdate)) => app.updates_rt.updater.restart_to_update(),
        Some(DialogResult::Ok(CheckChoice::Update)) => {
            app.updates_rt.updater.request_install(clean);
        }
        Some(DialogResult::Ok(CheckChoice::Download)) => {
            if let Some(release) = app.updates_rt.updater.available() {
                let action = updater::download_action(&crate::UPDATE_APP, release);
                apply_action(app, ctx, action);
            }
        }
        // OK, Esc, the close box and a release prompt that took its place dismiss the outcome it showed.
        Some(_) => app.updates_rt.updater.dismiss_status(),
        None => {}
    }
    let updater = &app.updates_rt.updater;
    let reports = !matches!(updater.status(), Status::Idle);
    let open = host.is_open::<UpdateCheckDialog>();
    if reports && !open {
        let _ = host.open_unless_open(UpdateCheckDialog::new(VERSION));
    } else if !reports && open {
        host.cancel::<UpdateCheckDialog>(ctx);
    }
    if let Some(dialog) = host.get_mut::<UpdateCheckDialog>() {
        dialog.set_status(updater.status().clone());
        dialog.set_installing(updater.is_installing());
        dialog.set_message(updater.status_message());
    }
}

fn apply_action(app: &mut SlideApp, ctx: &egui::Context, action: Action) {
    match action {
        Action::OpenUrl(url) => app.open_url(&url),
        // The close path asks about unsaved work; the exit starts the restart helper.
        Action::Close => {
            WindowHost::of(ctx).act(egui::ViewportId::ROOT, WindowAction::Close);
        }
        _ => {}
    }
}

/// Offers an update from a release tag.
pub(crate) fn offer(app: &mut SlideApp, tag: &str) -> Result<(), String> {
    // The release's page is the app's release on GitHub, which the prompt's What's new link opens.
    let html_url = format!("https://github.com/{}/releases/tag/{tag}", crate::UPDATE_APP.repo);
    app.updates_rt.updater.offer(craft::update::Release { tag: tag.into(), html_url, ..Default::default() });
    Ok(())
}
