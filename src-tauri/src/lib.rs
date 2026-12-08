pub mod artnet;
pub mod commands;
pub mod engine;
pub mod model;
pub mod profile;
pub mod storage;

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock as StdRwLock};
use std::time::Duration;

use engine::Engine;
use model::{FrameSnapshot, OutputStatusCore};
use tauri::ipc::Channel;
use tauri::{Manager, WindowEvent};
use tokio::sync::RwLock;

pub const FIXTURE_COUNT: usize = 16;
pub const DMX_LEN: usize = 512;
pub const ART_DMX_LEN: usize = 530;
pub const ARTNET_PORT: u16 = 6454;
pub const ENGINE_TICK_MS: u64 = 20;
pub const PUBLISH_INTERVAL: Duration = Duration::from_micros(33_333);
pub const OUTPUT_INTERVAL: Duration = Duration::from_micros(33_333);

const DATA_DIR_ENV: &str = "KINGLIGHT_DATA_DIR";
const APP_NAME: &str = "kinglight";
const PORTABLE_REPO_DIR: &str = "src-tauri";
const SHOWS_DIR: &str = "shows";
const APPDATA_DIR_NAME: &str = ".appdata";
const WEBVIEW_DIR_NAME: &str = "webview";

#[derive(Debug, Clone, PartialEq, Eq)]
struct ResolvedPaths {
    shows_dir: PathBuf,
    webview_dir: PathBuf,
}

fn is_repo_root(dir: &Path) -> bool {
    if !dir.join(PORTABLE_REPO_DIR).is_dir() {
        return false;
    }
    let manifest = dir.join("package.json");
    let Ok(text) = fs::read_to_string(&manifest) else {
        return false;
    };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else {
        return false;
    };
    json.get("name").and_then(|value| value.as_str()) == Some(APP_NAME)
}

// A checkout is recognised by its own package.json plus src-tauri, so an
// unrelated binary cannot inherit a sibling repo's storage.
fn checkout_root(exe_dir: &Path) -> Option<PathBuf> {
    let mut dir = Some(exe_dir);
    while let Some(current) = dir {
        if is_repo_root(current) {
            return Some(current.to_path_buf());
        }
        dir = current.parent();
    }
    None
}

fn absolute_data_dir(configured: Option<&OsStr>) -> Result<Option<PathBuf>, String> {
    let Some(configured) = configured else {
        return Ok(None);
    };
    let candidate = PathBuf::from(configured);
    if !candidate.is_absolute() {
        return Err(format!("{DATA_DIR_ENV} harus berupa path absolut"));
    }
    Ok(Some(candidate))
}

fn resolve_storage_paths_with(
    override_data_dir: Option<&OsStr>,
    checkout: Option<&Path>,
    tauri_shows_dir: impl FnOnce() -> Result<PathBuf, String>,
    tauri_webview_dir: impl FnOnce() -> Result<PathBuf, String>,
) -> Result<ResolvedPaths, String> {
    let (shows_dir, webview_dir) = if let Some(override_dir) = absolute_data_dir(override_data_dir)? {
        (
            override_dir.join(SHOWS_DIR),
            override_dir.join(WEBVIEW_DIR_NAME),
        )
    } else if let Some(repo) = checkout {
        let appdata = repo.join(APPDATA_DIR_NAME);
        (appdata.join(SHOWS_DIR), appdata.join(WEBVIEW_DIR_NAME))
    } else {
        (tauri_shows_dir()?, tauri_webview_dir()?)
    };

    fs::create_dir_all(&shows_dir).map_err(|error| format!("SHOWS_DIR: {error}"))?;
    fs::create_dir_all(&webview_dir).map_err(|error| format!("WEBVIEW_DIR: {error}"))?;
    Ok(ResolvedPaths {
        shows_dir,
        webview_dir,
    })
}

fn resolve_storage_paths(app: &tauri::App) -> Result<ResolvedPaths, String> {
    let configured = std::env::var_os(DATA_DIR_ENV);
    let executable_dir = std::env::current_exe()
        .map_err(|error| format!("EXE_DIR: {error}"))?
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "EXE_DIR: executable tidak memiliki direktori induk".to_string())?;
    let checkout = checkout_root(&executable_dir);

    resolve_storage_paths_with(
        configured.as_deref(),
        checkout.as_deref(),
        || {
            app.path()
                .app_data_dir()
                .map_err(|error| format!("APP_DATA_DIR: {error}"))
        },
        || {
            app.path()
                .app_local_data_dir()
                .map_err(|error| format!("APP_LOCAL_DATA_DIR: {error}"))
        },
    )
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let paths = resolve_storage_paths(app)?;
            let runtime = Arc::new(Runtime::new(paths.shows_dir));
            runtime.spawn_engine_tick();
            app.manage(runtime);

            let window_config = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == "main")
                .ok_or("Kinglight window 'main' tidak ditemukan di konfigurasi")?
                .clone();

            let window = tauri::WebviewWindowBuilder::from_config(app, &window_config)?
                .data_directory(paths.webview_dir)
                .build()?;
            window.set_title("Kinglight")?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::Destroyed) {
                if let Some(runtime) = window.app_handle().try_state::<Arc<Runtime>>() {
                    runtime.shutdown();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::subscribe_frames,
            commands::get_snapshot,
            commands::select_fixture,
            commands::set_group,
            commands::set_page,
            commands::set_page_count,
            commands::set_bank,
            commands::set_fader,
            commands::set_record_mode,
            commands::apply_patch,
            commands::clear_patch,
            commands::list_profiles,
            commands::set_encoder,
            commands::set_shape,
            commands::add_shape,
            commands::select_shape,
            commands::delete_shape,
            commands::shape_play,
            commands::set_blackout,
            commands::toggle_blackout,
            commands::toggle_playback,
            commands::set_playing,
            commands::set_flash,
            commands::set_scene_timing,
            commands::set_chase_timing,
            commands::set_chase_step_timing,
            commands::record_chase_step,
            commands::set_chase_step,
            commands::include_chase_step,
            commands::delete_chase_step,
            commands::clear_chase,
            commands::set_channel_merge_mode,
            commands::set_channel_slope,
            commands::merge_chase_step,
            commands::connect_chase,
            commands::set_chase_tempo,
            commands::save_chase_speed,
            commands::chase_advance,
            commands::set_slot_shape_playback,
            commands::wipe_data,
            commands::console_action,
            commands::set_playback,
            commands::configure_output,
            commands::arm_output,
            commands::stop_output,
            commands::save_show,
            commands::delete_show,
            commands::load_show,
            commands::list_shows,
        ])
        .run(tauri::generate_context!())
        .expect("Kinglight gagal memulai aplikasi");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDirGuard(PathBuf);

    impl TempDirGuard {
        fn new(prefix: &str) -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time after epoch")
                .as_nanos();
            let dir =
                std::env::temp_dir().join(format!("{prefix}-{unique}-{}", std::process::id()));
            fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn make_fake_checkout(root: &Path, name: &str) {
        fs::create_dir_all(root.join("src-tauri").join("target").join("release")).unwrap();
        fs::write(root.join("package.json"), format!(r#"{{"name":"{name}"}}"#)).unwrap();
    }

    #[test]
    fn checkout_exe_keeps_shows_and_webview_inside_project_appdata() {
        let tmp = TempDirGuard::new("kinglight-checkout");
        let repo = tmp.0.join("repo");
        make_fake_checkout(&repo, "kinglight");
        let exe_dir = repo.join("src-tauri").join("target").join("release");

        let resolved = resolve_storage_paths_with(
            None,
            checkout_root(&exe_dir).as_deref(),
            || Ok(PathBuf::from(r"C:\installed\shows")),
            || Ok(PathBuf::from(r"C:\installed\webview")),
        )
        .expect("checkout storage resolves");

        assert_eq!(checkout_root(&exe_dir).as_deref(), Some(repo.as_path()));
        assert_eq!(resolved.shows_dir, repo.join(".appdata").join("shows"));
        assert_eq!(resolved.webview_dir, repo.join(".appdata").join("webview"));
        assert!(resolved.shows_dir.is_dir());
        assert!(resolved.webview_dir.is_dir());
    }

    #[test]
    fn installed_exe_outside_checkout_uses_tauri_app_dirs() {
        let tmp = TempDirGuard::new("kinglight-installed");
        let unrelated = tmp.0.join("ProgramFiles").join("Kinglight");
        fs::create_dir_all(&unrelated).unwrap();
        let fake_other = tmp.0.join("other");
        make_fake_checkout(&fake_other, "not-kinglight");

        let resolved = resolve_storage_paths_with(
            None,
            checkout_root(&unrelated).as_deref(),
            || Ok(tmp.0.join("roaming").join("kinglight").join("shows")),
            || Ok(tmp.0.join("local").join("kinglight").join("webview")),
        )
        .expect("installed storage resolves");

        assert!(checkout_root(&fake_other.join("src-tauri")).is_none());
        assert_eq!(
            resolved.shows_dir,
            tmp.0.join("roaming").join("kinglight").join("shows")
        );
        assert_eq!(
            resolved.webview_dir,
            tmp.0.join("local").join("kinglight").join("webview")
        );
    }

    #[test]
    fn absolute_env_override_wins_and_relative_env_is_rejected() {
        let tmp = TempDirGuard::new("kinglight-env");
        let repo = tmp.0.join("repo");
        make_fake_checkout(&repo, "kinglight");
        let exe_dir = repo.join("src-tauri").join("target").join("release");
        let override_dir = tmp.0.join("custom-data");

        let resolved = resolve_storage_paths_with(
            Some(override_dir.as_os_str()),
            checkout_root(&exe_dir).as_deref(),
            || Err("should not query installed shows dir".to_string()),
            || Err("should not query installed webview dir".to_string()),
        )
        .expect("absolute override succeeds");
        assert_eq!(resolved.shows_dir, override_dir.join("shows"));
        assert_eq!(resolved.webview_dir, override_dir.join("webview"));
        assert!(resolved.shows_dir.is_dir());
        assert!(resolved.webview_dir.is_dir());

        let relative = OsStr::new("relative/kinglight-data");
        let err = resolve_storage_paths_with(
            Some(relative),
            checkout_root(&exe_dir).as_deref(),
            || Ok(PathBuf::from(r"C:\unused")),
            || Ok(PathBuf::from(r"C:\unused")),
        )
        .expect_err("relative override must fail");
        assert!(err.contains("KINGLIGHT_DATA_DIR"));
    }
}

pub struct Runtime {
    engine: Arc<Engine>,
    output: Arc<artnet::OutputController>,
    status: Arc<RwLock<OutputStatusCore>>,
    channels: Arc<StdRwLock<Vec<Channel<FrameSnapshot>>>>,
    storage_root: PathBuf,
}

impl Runtime {
    pub fn new(storage_root: PathBuf) -> Self {
        let status = Arc::new(RwLock::new(OutputStatusCore::default()));
        let engine = Arc::new(Engine::new());
        let frames = Arc::new(RwLock::new(engine.frame()));
        let output = Arc::new(artnet::OutputController::start(
            frames.clone(),
            status.clone(),
        ));
        Self {
            engine,
            output,
            status,
            channels: Arc::new(StdRwLock::new(Vec::new())),
            storage_root,
        }
    }

    pub fn engine(&self) -> &Arc<Engine> {
        &self.engine
    }

    pub fn output(&self) -> &Arc<artnet::OutputController> {
        &self.output
    }

    pub fn storage_root(&self) -> &PathBuf {
        &self.storage_root
    }

    pub async fn status(&self) -> OutputStatusCore {
        self.status.read().await.clone()
    }

    pub async fn snapshot(&self) -> FrameSnapshot {
        let status = self.status.read().await.clone();
        self.engine.snapshot(&status)
    }

    pub fn spawn_engine_tick(self: &Arc<Self>) {
        let runtime = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            let mut next = tokio::time::Instant::now();
            let mut last_publish = next - Duration::from_millis(200);
            loop {
                tokio::time::sleep_until(next).await;
                let started = tokio::time::Instant::now();
                let lag = started.saturating_duration_since(next);
                runtime
                    .engine
                    .advance(ENGINE_TICK_MS as u128 + lag.as_millis() as u128);
                next += Duration::from_millis(ENGINE_TICK_MS);
                if next < tokio::time::Instant::now() {
                    next = tokio::time::Instant::now() + Duration::from_millis(ENGINE_TICK_MS);
                }
                if last_publish.elapsed() >= PUBLISH_INTERVAL {
                    runtime.publish().await;
                    last_publish = tokio::time::Instant::now();
                }
            }
        });
    }

    pub async fn subscribe(&self, channel: Channel<FrameSnapshot>) {
        {
            let mut channels = match self.channels.write() {
                Ok(guard) => guard,
                Err(error) => {
                    eprintln!("[kinglight] error=frame_channels_poisoned detail={error}");
                    return;
                }
            };
            channels.push(channel.clone());
        }
        if channel.send(self.snapshot().await).is_err() {
            self.remove_channels(&[channel.id()]);
        }
    }

    async fn publish(&self) {
        let snapshot = self.snapshot().await;
        let channels = match self.channels.read() {
            Ok(guard) => guard.clone(),
            Err(error) => {
                eprintln!("[kinglight] error=frame_channels_poisoned detail={error}");
                return;
            }
        };
        let mut dead = Vec::new();
        for channel in &channels {
            if channel.send(snapshot.clone()).is_err() {
                dead.push(channel.id());
            }
        }
        if !dead.is_empty() {
            self.remove_channels(&dead);
        }
    }

    fn remove_channels(&self, ids: &[u32]) {
        let mut channels = match self.channels.write() {
            Ok(guard) => guard,
            Err(error) => {
                eprintln!("[kinglight] error=frame_channels_poisoned detail={error}");
                return;
            }
        };
        channels.retain(|channel| !ids.contains(&channel.id()));
    }

    pub fn shutdown(&self) {
        self.output.shutdown();
    }
}
