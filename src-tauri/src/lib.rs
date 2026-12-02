pub mod artnet;
pub mod commands;
pub mod engine;
pub mod model;
pub mod storage;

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
pub const FIXTURE_FOOTPRINT: usize = 8;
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
        let output = Arc::new(artnet::OutputController::start(frames.clone(), status.clone()));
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

// Shows belong to the installation they are created next to, not to the Windows
// profile: the launcher built from the repo keeps its shows in <repo>/shows so
// the project folder stays self-contained. A bundled installer build sits outside
// any repo and keeps the legacy app_data_dir, so shows saved by earlier versions
// are never orphaned. Requiring the app's own package.json keeps a stray directory
// that happens to share the repo's folder names from capturing the storage root.
fn project_data_dir(start: &Path) -> Option<PathBuf> {
    let mut dir = Some(start);
    while let Some(current) = dir {
        if is_repo_root(current) {
            return Some(current.join(SHOWS_DIR));
        }
        dir = current.parent();
    }
    None
}

fn resolve_storage_root(app: &tauri::App) -> Result<PathBuf, String> {
    if let Some(configured) = std::env::var_os(DATA_DIR_ENV) {
        let candidate = PathBuf::from(configured);
        if !candidate.is_absolute() {
            return Err(format!("{DATA_DIR_ENV} harus berupa path absolut"));
        }
        return Ok(candidate);
    }

    let executable_dir = std::env::current_exe()
        .map_err(|error| format!("EXE_DIR: {error}"))?
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "EXE_DIR: executable tidak memiliki direktori induk".to_string())?;

    if let Some(shows_dir) = project_data_dir(&executable_dir) {
        return Ok(shows_dir);
    }

    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("APP_DATA_DIR: {error}"))?;
    Ok(data_dir)
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let show_dir = resolve_storage_root(app)?;
            storage::ensure_data_dir(&show_dir)?;
            let runtime = Arc::new(Runtime::new(show_dir));
            runtime.spawn_engine_tick();
            app.manage(runtime);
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
            commands::set_bank,
            commands::set_fader,
            commands::set_encoder,
            commands::set_shape,
            commands::shape_play,
            commands::set_blackout,
            commands::set_playing,
            commands::console_action,
            commands::set_playback,
            commands::configure_output,
            commands::arm_output,
            commands::stop_output,
            commands::save_show,
            commands::load_show,
            commands::list_shows,
        ])
        .run(tauri::generate_context!())
        .expect("Kinglight gagal memulai aplikasi");
}
