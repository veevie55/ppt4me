//! DeckCraft desktop app.
//!
//! Usage: `deckcraft [--control <port>] [--control-token <token> | --control-token-file <path>] [--sample] [--show] [files…]`
//! A PowerPoint Show (`.ppsx`) given last starts its slide show, as a double-click does in PowerPoint.
//! `deckcraft --help` prints the flags and exits. `deckcraft --version` prints the version and exits.
//!
//! `--control <port>` (or `DECKCRAFT_CONTROL_PORT`) starts an authenticated localhost JSON-lines server.
//! Supply `--control-token` or `--control-token-file`, or use the per-launch token printed to stderr.
//! After authentication, a request and reply look like:
//! `{"id":1,"method":"ui.inspect","params":{}}` → `{"id":1,"ok":true,"result":…}`.
//! See `deckcraft_ui_egui::control` for the methods.
//!
//! `log` records go to standard error and `<settings dir>/logs/deckcraft.log` (`RUST_LOG` sets the
//! levels); see [`craft::platform::logs`].
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod app_dirs;
mod audio;
#[cfg(all(unix, not(target_os = "macos")))]
mod display;

use std::sync::{Arc, OnceLock};

use craft::automation::args::{ControlOptions, EnvNames, FlagNames, OptionsError, Source, USAGE_EXIT_CODE, control_port};
use craft::automation::control::ControlChannel;
use craft::automation::server::{Listening, ServerLimits, listen_with};
use craft::behavior::placement::Defaults;
use craft::dialogs::service::{FilePanels, FileService};
use craft::host::target::{Backend, ShellInfo};
use craft::host::{AppInfo, Host, Wake};
use craft::platform::clipboard::{Clipboard, ClipboardImage, SystemClipboard};
use craft::platform::logs::{self, LogNames};
use craft::platform::open::FileIntake;
use craft::settings::Location;
use craft::ui::runtime::InstallSpec;
use craft::ui::runtime::env::SystemReader;
use craft::ui::runtime::windows::WindowHost;
use craft::ui::shell::app::{AppSpec, native_options};
use craft::ui::shell::embed;
use craft::window::Prefix;
use craft::window::policy::{Frame, TitleBarPref, decide_for};
use deckcraft_ui_egui::{Platform, SlideApp};

const NAMES: LogNames = LogNames::new("deckcraft");
const PREFIX: Prefix = Prefix::new("DECKCRAFT");
const ICON_128: &[u8] = include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/ai.storyteller.deckcraft.png");

struct App {
    app: SlideApp,
    panels: FilePanels,
    _control: Option<Listening>,
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.app.logic(ctx);
    }
    /// Forward native raw input to the wrapped application once per frame, then hand the framework
    /// runtime this frame's root values.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        // egui-winit's WindowEvent::Focused arm emits WindowFocused. Only this pass's events
        // trigger a refresh; a second pass with no input cannot repeat the activation.
        if raw.events.iter().any(|event| matches!(event, egui::Event::WindowFocused(true))) {
            craft::font_catalog::app::on_activated();
        }
        self.app.raw_input_hook(ctx, raw);
    }
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        #[cfg(not(target_arch = "wasm32"))]
        embed::before_ui(ui.ctx(), frame);
        self.app.ui(ui);
        self.panels.pump(Some(frame));
    }
    fn on_exit(&mut self) {
        self.app.leave();
    }
}

fn desktop_platform(install: InstallSpec, settings: Location, wake: Wake, at_exit: Option<Box<dyn FnOnce()>>) -> (Platform, FilePanels) {
    let (service, panels) = FileService::new(wake);
    let host = Host::builder(AppInfo { id: "deckcraft", name: deckcraft_ui_egui::os_window::name(), version: deckcraft_ui_egui::flavor::version() })
        .i18n(deckcraft_ui_egui::i18n::catalog())
        .icon_png(ICON_128)
        .files(Arc::new(service))
        .build();
    let frame = install.frame.as_ref().map_or(Frame::Native, |decision| decision.frame.clone());
    (Platform { install, host, settings, intake: None, audio_out: None, control: None, frame, at_exit }, panels)
}

fn decode_png(bytes: &[u8]) -> Option<ClipboardImage> {
    let rgba = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?.into_rgba8();
    Some(ClipboardImage { width: rgba.width(), height: rgba.height(), rgba: rgba.into_raw() })
}

const USAGE: &str = "\
Usage: deckcraft [--control PORT] [--control-token TOKEN | --control-token-file PATH] [--sample] [--show] [FILE...]

  --control PORT           JSON control server on 127.0.0.1:PORT
  --control-token TOKEN    authenticate with a 64-character hexadecimal token
  --control-token-file PATH  read the control token from a file
  --sample                 open the sample presentation
  --show                   start the slide show
  --help, -h               print this help and exit
  --version, -V            print the version and exit

A PowerPoint Show (.ppsx) given last starts its slide show.
";

enum Startup {
    Help,
    Version,
    Run { control: ControlOptions, files: Vec<String>, sample: bool, show: bool },
}

/// `--help` and `--version` leave before the window and the log file.
fn startup(args: impl IntoIterator<Item = String>) -> Result<Startup, String> {
    let mut flags = ControlOptions::default();
    let mut files = Vec::new();
    let mut sample = false;
    let mut show = false;
    let mut args = args.into_iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            // Conventional end of options: following arguments are files.
            "--" => {
                files.extend(args.by_ref());
                break;
            }
            "--control" | "--control-token" | "--control-token-file" => {
                let value = args.next().ok_or_else(|| format!("a value is required for '{a}'"))?;
                match a.as_str() {
                    "--control" => {
                        let port =
                            control_port(&value).map_err(|_| OptionsError::NotAPort { value, shown: "--control <PORT>".into() }.to_string())?;
                        flags.port = Some(port);
                        flags.sources.port = Some(Source::Flag);
                    }
                    "--control-token" => {
                        flags.token = Some(value);
                        flags.sources.token = Some(Source::Flag);
                    }
                    _ => {
                        flags.token_file = Some(value.into());
                        flags.sources.token_file = Some(Source::Flag);
                    }
                }
            }
            "--sample" => sample = true,
            "--show" => show = true,
            "--version" | "-V" => return Ok(Startup::Version),
            "--help" | "-h" => return Ok(Startup::Help),
            // The process serial number older macOS adds when Finder launches the app.
            a if a.starts_with("-psn_") => {}
            _ => files.push(a),
        }
    }
    let names = EnvNames::for_app("DECKCRAFT");
    let control = ControlOptions::resolve(flags, &names).map_err(|e| e.to_string())?;
    control.check(&FlagNames::default(), &names).map_err(|e| e.to_string())?;
    Ok(Startup::Run { control, files, sample, show })
}

fn app_icon() -> Option<egui::IconData> {
    let png: &[u8] = include_bytes!("../../../assets/app-icon/hicolor/256x256/apps/ai.storyteller.deckcraft.png");
    eframe::icon_data::from_png_bytes(png).map_err(|e| log::warn!("app icon: {e}")).ok()
}

/// Install logging, parse startup arguments and environment, launch the native app, and
/// propagate an eframe startup failure.
/// The log folder's name in the profile (and the config folder), which the profile check expects.
pub(crate) const LOG_DIR: &str = "logs";

fn main() -> eframe::Result {
    // The engine's first Session chains its panic hook to the platform crash hook.
    let logger = logs::install(NAMES);
    logs::crash::install(deckcraft_ui_egui::flavor::app_name(), deckcraft_ui_egui::flavor::version(), None);
    if let Some(done) = craft_update::self_update::finish(&deckcraft_ui_egui::UPDATE_APP, &std::env::args_os().skip(1).collect::<Vec<_>>()) {
        if let Err(e) = done {
            eprintln!("{} update helper failed: {e}", deckcraft_ui_egui::flavor::app_name());
            std::process::exit(1);
        }
        return Ok(());
    }
    let launch = startup(std::env::args().skip(1)).unwrap_or_else(|error| {
        eprintln!("error: {error}\nFor more information, try '--help'.");
        std::process::exit(USAGE_EXIT_CODE);
    });
    let (control, files, sample, show) = match launch {
        Startup::Help => {
            print!("{USAGE}");
            return Ok(());
        }
        Startup::Version => {
            println!("{} {}", deckcraft_ui_egui::flavor::app_name(), deckcraft_ui_egui::flavor::version());
            return Ok(());
        }
        Startup::Run { control, files, sample, show } => (control, files, sample, show),
    };
    log::info!(
        "{} {} ({} {})",
        deckcraft_ui_egui::flavor::app_name(),
        deckcraft_ui_egui::flavor::version(),
        std::env::consts::OS,
        std::env::consts::ARCH
    );

    // The log file lives under the settings directory; opened after the arguments, so `--help` and
    // `--version` leave no file behind. Records logged until now are written to it first.
    let log_dir = app_dirs::config_dir().map(|dir| dir.join(LOG_DIR));
    if let Some(logger) = logger {
        match log_dir.as_deref().map(|dir| logger.attach_dir(dir)) {
            Some(Ok(path)) => log::info!("log file {}", path.display()),
            Some(Err(e)) => log::warn!("no log file: {e}"),
            None => {
                logger.stderr_only();
                log::warn!("no log file: no settings directory (HOME, XDG_CONFIG_HOME or APPDATA is not set)");
            }
        }
    }
    logs::crash::install(deckcraft_ui_egui::flavor::app_name(), deckcraft_ui_egui::flavor::version(), log_dir);
    #[cfg(all(unix, not(target_os = "macos")))]
    let backend = match display::choose_from_env() {
        display::Choice::X11 => Backend::X11,
        display::Choice::Default => Backend::from_env(),
        display::Choice::None => {
            // winit's own error says little to someone who started the app from a console.
            log::error!("no display: DISPLAY and WAYLAND_DISPLAY are not set");
            eprintln!("{} needs a graphical session: neither DISPLAY nor WAYLAND_DISPLAY is set.", deckcraft_ui_egui::flavor::app_name());
            Backend::from_env()
        }
    };
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    let backend = Backend::from_env();
    let decision = decide_for(PREFIX, backend, if cfg!(target_os = "macos") { TitleBarPref::Integrated } else { TitleBarPref::System });
    let spec =
        AppSpec::new(deckcraft_ui_egui::os_window::app_id(), deckcraft_ui_egui::os_window::name(), Defaults::new([1440.0, 900.0], [900.0, 560.0]))
            .shell_info(ShellInfo::default().backend(backend))
            .frame(decision.clone());
    let mut options = native_options(&spec);
    // A maximized window follows the active display's work area and resolution. Restoring,
    // resizing, or snapping it remains an OS/user action that the app does not override.
    options.viewport = options.viewport.with_maximized(true);
    options.viewport = options.viewport.with_drag_and_drop(true);
    if let Some(icon) = app_icon() {
        options.viewport = options.viewport.with_icon(icon);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    if backend == Backend::X11 {
        options.event_loop_builder = Some(Box::new(|b| {
            use winit::platform::x11::EventLoopBuilderExtX11;
            b.with_x11();
        }));
    }
    // eframe supplies the display handle when the event loop exists.
    let mut setup = eframe::egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    craft::gpu::configure(&mut setup);
    options.wgpu_options.wgpu_setup = eframe::egui_wgpu::WgpuSetup::CreateNew(setup);
    let context = Arc::new(OnceLock::<egui::Context>::new());
    let wake_context = context.clone();
    let wake = Wake::new(move || {
        if let Some(ctx) = wake_context.get() {
            ctx.request_repaint();
        }
    });
    let font_wake = wake.clone();
    craft::font_catalog::app::start(craft::font_catalog::app::AppFonts {
        dirs: craft::font_catalog::office_font_dirs(&craft::font_catalog::FontEnv::from_process()),
        on_change: Some(Arc::new(move |_| font_wake.wake())),
        ..Default::default()
    });
    // Installation precedes the event loop so Finder's launch event reaches the same intake.
    let (intake, _sender) = FileIntake::new(wake.clone());
    #[cfg(target_os = "macos")]
    let _apple = craft::platform::open::apple_events::install(_sender.clone());
    let at_exit: Option<Box<dyn FnOnce()>> = None;
    let result = eframe::run_native(
        deckcraft_ui_egui::os_window::name(),
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            let _ = context.set(ctx.clone());
            #[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly"))]
            let window_system = embed::listed_monitors(cc);
            #[cfg(not(any(target_os = "linux", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly")))]
            // PLAN: plan error: SystemWindows is craft::window::system::SystemWindows, supplied by AppSpec, not craft::ui::runtime::SystemWindows.
            let window_system = spec.window_system;
            let appearance_wake = wake.clone();
            let install = InstallSpec::new(spec.shell_info, window_system)
                .placement(spec.placement)
                .system(SystemReader::start(move || appearance_wake.wake()))
                .app_id(spec.app_id)
                .frame(decision)
                .clipboard(Clipboard::new(SystemClipboard::new().decoder(decode_png)));
            let settings = if std::env::var_os("DECKCRAFT_NO_PREFS").is_some() {
                Location::Memory
            } else {
                app_dirs::config_dir().map_or(Location::Memory, Location::Dir)
            };
            let (mut platform, panels) = desktop_platform(install, settings, wake, at_exit);
            platform.intake = Some(intake);
            // The output device clocks media; disabling audio leaves playback silent.
            platform.audio_out =
                std::env::var_os("DECKCRAFT_NO_AUDIO").is_none().then(|| Box::new(audio::CpalOut::default()) as Box<dyn deckcraft_media::AudioOut>);
            let mut listening = None;
            if let Some(port) = control.port {
                let token = control.server_token().unwrap_or_else(|error| {
                    eprintln!("error: {error}\nFor more information, try '--help'.");
                    std::process::exit(USAGE_EXIT_CODE);
                });
                eprintln!("{}: {}", deckcraft_ui_egui::flavor::app_name(), control.token_notice(&token));
                let limits = ServerLimits::default().max_request(256 << 20).max_response(256 << 20);
                match listen_with(port, token, WindowHost::of(ctx), limits) {
                    Ok((rx, server)) => {
                        log::info!("control server listening on {}", server.addr);
                        platform.control = Some(ControlChannel::new(rx));
                        listening = Some(server);
                    }
                    Err(error) => log::error!("control server: {error}"),
                }
            }
            let mut app = SlideApp::new(ctx, platform)?;
            app.enable_update_checks();
            // AutoRecover: reopen what a previous run left unsaved, then keep it current.
            if std::env::var_os("DECKCRAFT_NO_RECOVERY").is_none() {
                app.session.recovery_dir = app_dirs::recovery_dir();
                if let Ok(v) = app.session.execute("file.recovery.open", &serde_json::json!({}))
                    && let Some(n) = v.get("opened").and_then(|o| o.as_array()).map(Vec::len).filter(|n| *n > 0)
                {
                    app.set_status(format!("Recovered {n} unsaved presentation{} from the last session", if n == 1 { "" } else { "s" }));
                }
            }
            if sample && let Err(e) = deckcraft_engine::sample::open_sample(&mut app.session) {
                log::error!("sample: {e}");
            }
            if !sample
                && (files.is_empty() || files.iter().all(|file| deckcraft_ui_egui::cloud_open::is_supported_share_url(file)))
                && let Err(error) = app.start_for_host()
            {
                log::error!("new presentation: {error}");
            }
            // A .ppsx opened last starts its slide show (#862).
            for (f, e) in app.open_from_system(&files) {
                log::error!("{f}: {e}");
            }
            if show {
                app.start_show(0, false);
            }
            Ok(Box::new(App { app, panels, _control: listening }))
        }),
    );
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The egui 0.37 migration (#1350) left `clipboard` out of eframe's features. egui then
    /// simulated a clipboard inside the app: nothing pasted from other apps, and Ctrl+C/Ctrl+V
    /// lost text that went out as HTML. Keep the OS clipboard on.
    #[test]
    fn eframe_uses_the_os_clipboard() {
        let manifest = include_str!("../Cargo.toml");
        let eframe = manifest.lines().find(|l| l.starts_with("eframe = ")).unwrap_or_default();
        assert!(eframe.contains("\"clipboard\""), "eframe must enable the OS clipboard: {eframe}");
    }

    /// The conventional delimiter ends option parsing; following tokens remain file names.
    #[test]
    fn the_delimiter_ends_the_flags_and_leaves_only_files() {
        let launch = startup(["--", "--control", "deck.pptx"].map(str::to_string)).unwrap();
        assert!(matches!(&launch, Startup::Run { control, .. } if control.port.is_none()));
        if let Startup::Run { files, .. } = launch {
            assert_eq!(files, ["--control".to_string(), "deck.pptx".to_string()]);
        }
    }

    /// Repeated exit paths run the app's hook once.
    #[test]
    fn leaving_runs_the_exit_hook_once() {
        let ctx = egui::Context::default();
        let runs = std::rc::Rc::new(std::cell::Cell::new(0));
        let counted = runs.clone();
        let install = InstallSpec::new(ShellInfo::default(), Arc::new(craft::window::system::SystemWindows));
        let (platform, panels) = desktop_platform(install, Location::Memory, Wake::none(), Some(Box::new(move || counted.set(counted.get() + 1))));
        let mut app = App { app: SlideApp::new(&ctx, platform).unwrap(), panels, _control: None };
        assert_eq!(runs.get(), 0);
        app.app.leave();
        assert_eq!(runs.get(), 1);
        app.app.leave();
        eframe::App::on_exit(&mut app);
        assert_eq!(runs.get(), 1, "repeating the exit path must not repeat its hook");
    }

    #[test]
    fn finder_process_serial_number_is_not_a_file() {
        let launch = startup(["-psn_0_1234567".to_string(), "talk.pptx".to_string()]).unwrap();
        assert!(matches!(launch, Startup::Run { .. }));
        if let Startup::Run { files, .. } = launch {
            assert_eq!(files, ["talk.pptx".to_string()]);
        }
    }

    /// The `<string>` values of every `<array>` that follows a `<key>{key}</key>` line.
    fn plist_strings(plist: &str, key: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut in_array = false;
        for line in plist.lines() {
            let line = line.trim();
            if line == format!("<key>{key}</key>") {
                in_array = true;
                continue;
            }
            if in_array {
                for part in line.split("<string>").skip(1) {
                    if let Some((s, _)) = part.split_once("</string>") {
                        out.push(s.to_string());
                    }
                }
                if line.ends_with("</array>") {
                    in_array = false;
                }
            }
        }
        out
    }

    /// Every desktop offers the same file types: macOS (`CFBundleTypeExtensions` and the native
    /// type's extension in `Info.plist.in`), Windows (`SupportedTypes` in `deckcraft.wxs`) and
    /// Linux (`MimeType` in the desktop file). A format added to one installer must reach the
    /// others, and each must be one Finder, Explorer or the file manager can hand to DeckCraft.
    #[test]
    fn every_desktop_offers_the_same_file_types() {
        let plist = include_str!("../../../packaging/macos/Info.plist.in");
        let wxs = include_str!("../../../packaging/windows/deckcraft.wxs");
        let desktop = include_str!("../../../packaging/linux/ai.storyteller.deckcraft.desktop");

        let mut mac = plist_strings(plist, "CFBundleTypeExtensions");
        // The native type is declared by its UTI; its extension is in the exported type.
        mac.extend(plist_strings(plist, "public.filename-extension").into_iter().filter(|e| e == "deckcraft"));
        mac.sort();
        mac.dedup();
        assert!(mac.iter().any(|e| e == "pptx") && mac.iter().any(|e| e == "deckcraft"), "Info.plist.in: {mac:?}");
        // Every document type names a content type too, so "Change All" in Finder's Get Info works.
        let names = plist.matches("<key>CFBundleTypeName</key>").count();
        let content_types = plist.matches("<key>LSItemContentTypes</key>").count();
        assert!(names > 0 && names == content_types, "{names} document types, {content_types} with LSItemContentTypes");

        let mut win: Vec<String> = wxs
            .lines()
            .filter(|l| l.contains("SupportedTypes\" Name=\"."))
            .filter_map(|l| l.split("Name=\".").nth(1)?.split('"').next().map(str::to_string))
            .collect();
        win.sort();

        // One MIME type covers all three PowerPoint 97-2003 extensions.
        let mime_exts = |m: &str| -> Option<&[&str]> {
            Some(match m {
                "application/x-deckcraft" => &["deckcraft"],
                "application/vnd.openxmlformats-officedocument.presentationml.presentation" => &["pptx"],
                "application/vnd.openxmlformats-officedocument.presentationml.template" => &["potx"],
                "application/vnd.openxmlformats-officedocument.presentationml.slideshow" => &["ppsx"],
                "application/vnd.ms-powerpoint" => &["ppt", "pot", "pps"],
                _ => return None,
            })
        };
        let mut linux: Vec<String> = desktop
            .lines()
            .find_map(|l| l.strip_prefix("MimeType="))
            .unwrap_or_default()
            .split(';')
            .filter(|m| !m.is_empty())
            // An unknown MIME type shows up in the diff.
            .flat_map(|m| mime_exts(m).map_or_else(|| vec![m.to_string()], |e| e.iter().map(|x| x.to_string()).collect()))
            .collect();
        linux.sort();

        assert_eq!(mac, win, "macOS and Windows offer different file types");
        assert_eq!(mac, linux, "macOS and Linux offer different file types");
    }

    /// #1114: a shortcut that names an MSI `<Icon>` shows a blank icon once an update deletes the
    /// cached copy of it, and a taskbar pin (a copy of the shortcut) is never repaired. Shortcuts
    /// take the icon embedded in `deckcraft.exe`; only `ARPPRODUCTICON` uses the MSI `<Icon>`.
    #[test]
    fn windows_shortcuts_use_the_icon_embedded_in_the_exe() {
        let wxs = include_str!("../../../packaging/windows/deckcraft.wxs");
        let shortcuts: Vec<&str> = wxs.split("<Shortcut").skip(1).filter_map(|s| s.split("/>").next()).collect();
        assert!(!shortcuts.is_empty(), "deckcraft.wxs has no shortcut");
        for shortcut in shortcuts {
            assert!(!shortcut.contains("Icon="), "a shortcut names an MSI <Icon>:{shortcut}");
        }
        assert!(wxs.contains("<Property Id=\"ARPPRODUCTICON\""), "Apps and features keeps its icon");
    }

    /// The shortcuts take the exe's own icon, and `package.ps1 -SkipBuild` packages an existing
    /// exe without `DECKCRAFT_REQUIRE_WINRES`, so the script has to refuse one with no icon.
    #[test]
    fn the_windows_package_script_rejects_an_exe_without_an_icon() {
        let script = include_str!("../../../packaging/windows/package.ps1");
        assert!(script.contains("ExtractIconEx"), "package.ps1 does not count the exe's icons");
        assert!(script.contains("has no embedded icon"), "package.ps1 does not reject an iconless exe");
    }
}
