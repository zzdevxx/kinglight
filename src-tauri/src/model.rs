use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EncoderMode {
    #[default]
    Normal,
    Fine,
    Ultra,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Interleave {
    #[default]
    None,
    Even,
    Odd,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShapeDirection {
    #[default]
    Left,
    Right,
    Bounce,
    Cross,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordMode {
    /// Semua kanal fixture yang berubah ikut direkam.
    Fixture,
    /// Hanya kanal yang tersentuh programmer yang direkam.
    #[default]
    Channel,
}

impl RecordMode {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Fixture => "fixture",
            Self::Channel => "channel",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "fixture" | "by-fixture" => Some(Self::Fixture),
            "channel" | "by-channel" => Some(Self::Channel),
            _ => None,
        }
    }
}

pub const MAX_TIMING_MS: u32 = 3_600_000;
pub const MAX_CHASE_STEPS: usize = 100;

/// Mode gabung kanal per fixture hasil override patch (manual 4.1 langkah 5).
/// Nilai 0 berarti otomatis mengikuti atribut profil.
pub const MERGE_AUTO: u8 = 0;
pub const MERGE_HTP: u8 = 1;
pub const MERGE_LTP: u8 = 2;

/// Kurva slope fade per kanal (manual 1.2 dan glossary 3.3): keseluruhan
/// perubahan bertahap nilai kanal selama fade memakai kurva ini.
pub const SLOPE_LINEAR: u8 = 0;
pub const SLOPE_EASE_IN: u8 = 1;
pub const SLOPE_EASE_OUT: u8 = 2;
pub const SLOPE_SMOOTH: u8 = 3;

/// Ubah kemajuan fade linear dengan kurva slope. Nilai slope di luar
/// 0 sampai 3 diperlakukan sebagai linear.
pub fn slope_curve(slope: u8, progress: f64) -> f64 {
    let t = progress.clamp(0.0, 1.0);
    match slope {
        SLOPE_EASE_IN => t * t,
        SLOPE_EASE_OUT => 1.0 - (1.0 - t) * (1.0 - t),
        SLOPE_SMOOTH => t * t * (3.0 - 2.0 * t),
        _ => t,
    }
}

/// Batas tempo chase terhubung (manual 8.3 dan 8.4).
pub const CHASE_TEMPO_MIN: f64 = 0.25;
pub const CHASE_TEMPO_MAX: f64 = 4.0;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SceneTiming {
    pub mode: u8,
    pub hw_ms: u32,
    pub hf_ms: u32,
    pub lw_ms: u32,
    pub lf_ms: u32,
}

impl Default for SceneTiming {
    fn default() -> Self {
        Self {
            mode: 0,
            hw_ms: 0,
            hf_ms: 0,
            lw_ms: 0,
            lf_ms: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChaseTiming {
    pub hw_ms: u32,
    pub hf_ms: u32,
    pub lw_ms: u32,
    pub lf_ms: u32,
    pub link: bool,
}

impl Default for ChaseTiming {
    fn default() -> Self {
        Self {
            hw_ms: 0,
            hf_ms: 0,
            lw_ms: 0,
            lf_ms: 500,
            link: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChaseOptions {
    pub loop_playback: bool,
    pub skip_first: u8,
}

impl Default for ChaseOptions {
    fn default() -> Self {
        Self {
            loop_playback: true,
            skip_first: 0,
        }
    }
}

pub fn validate_scene_timing(timing: &SceneTiming) -> Result<SceneTiming, String> {
    if timing.mode > 3 {
        return Err("INVALID_TIMING: mode scene harus 0 sampai 3".to_string());
    }
    if timing.hw_ms > MAX_TIMING_MS
        || timing.hf_ms > MAX_TIMING_MS
        || timing.lw_ms > MAX_TIMING_MS
        || timing.lf_ms > MAX_TIMING_MS
    {
        return Err(format!(
            "INVALID_TIMING: waktu fase melebihi {MAX_TIMING_MS} ms"
        ));
    }
    Ok(timing.clone())
}

pub fn validate_chase_timing(timing: &ChaseTiming) -> Result<ChaseTiming, String> {
    if timing.hw_ms > MAX_TIMING_MS
        || timing.hf_ms > MAX_TIMING_MS
        || timing.lw_ms > MAX_TIMING_MS
        || timing.lf_ms > MAX_TIMING_MS
    {
        return Err(format!(
            "INVALID_TIMING: waktu chase melebihi {MAX_TIMING_MS} ms"
        ));
    }
    Ok(timing.clone())
}

pub fn validate_chase_options(options: &ChaseOptions) -> Result<ChaseOptions, String> {
    if options.skip_first > 2 {
        return Err("INVALID_TIMING: skipFirst harus 0, 1, atau 2".to_string());
    }
    Ok(options.clone())
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShapeParams {
    pub speed: f64,
    pub bpm: Option<f64>,
    pub size: f64,
    pub spread: f64,
    pub repeat: u32,
    pub interleave: Interleave,
    pub direction: ShapeDirection,
    pub amplitude: f64,
}

impl Default for ShapeParams {
    fn default() -> Self {
        Self {
            speed: 1.0,
            bpm: Some(6.0),
            size: 25.0 / 255.0,
            spread: 1.0,
            repeat: 8,
            interleave: Interleave::None,
            direction: ShapeDirection::Left,
            amplitude: 0.5,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureSnapshot {
    pub slot: u8,
    pub id: String,
    pub label: String,
    pub selected: bool,
    pub patched: bool,
    pub pan: f64,
    pub tilt: f64,
    pub dimmer: f64,
    pub color: [f64; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OutputStatus {
    pub armed: bool,
    pub blackout: bool,
    pub playing: bool,
    pub target: String,
    pub port_address: u16,
    pub compat_zero: bool,
    pub sequence: u8,
    pub sent_frames: u64,
    pub last_error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PatchChannel {
    pub channel: u16,
    pub name: String,
    pub kind: String,
    /// Override gabung per kanal: "auto", "htp", atau "ltp".
    pub merge: String,
    /// Kurva slope per kanal: 0 linear, 1 ease in, 2 ease out, 3 smooth.
    pub slope: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PatchedFixture {
    pub slot: u8,
    pub label: String,
    pub patched: bool,
    pub profile_id: String,
    pub profile_name: String,
    pub footprint: u16,
    pub start: u16,
    pub end: u16,
    #[serde(default)]
    pub channels: Vec<PatchChannel>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChannelRow {
    pub channel: u16,
    pub address: u16,
    pub name: String,
    pub kind: String,
    pub merge: String,
    pub slope: u8,
    pub value: u8,
    pub edited: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShapeSnapshot {
    pub id: u8,
    pub kind: String,
    pub params: ShapeParams,
    pub playing: bool,
    pub targets: Vec<u8>,
    pub owner: String,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChaseSnapshot {
    pub slot: u8,
    pub steps: u8,
    pub current_step: u8,
    pub playing: bool,
    pub waiting_link: bool,
    pub finished: bool,
    pub timing: ChaseTiming,
    pub options: ChaseOptions,
    pub step_timing: Option<ChaseTiming>,
    pub connected: bool,
    pub tempo: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SlotShapeSnapshot {
    pub slot: u8,
    pub shape_index: u8,
    pub kind: String,
    pub targets: Vec<u8>,
    pub size_static: bool,
    pub speed_static: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FrameSnapshot {
    pub frame_id: u64,
    pub fixtures: Vec<FixtureSnapshot>,
    pub dmx: Vec<u8>,
    pub output: OutputStatus,
    pub page_count: u8,
    pub active_page: u8,
    pub channel_bank: u8,
    pub active_group: u8,
    pub encoder_mode: EncoderMode,
    pub master: u16,
    pub playback_levels: Vec<u16>,
    pub recorded_slots: Vec<bool>,
    pub playback_kinds: Vec<String>,
    pub programmer_active: bool,
    pub channel_values: Vec<u8>,
    pub patches: Vec<PatchedFixture>,
    pub channel_rows: Vec<ChannelRow>,
    pub record_mode: String,
    pub shapes: Vec<ShapeSnapshot>,
    pub selected_shape: Option<u8>,
    pub fader_labels: Vec<String>,
    pub fader_values: Vec<u8>,
    pub fader_edits: Vec<bool>,
    pub timings: Vec<SceneTiming>,
    pub chases: Vec<ChaseSnapshot>,
    pub slot_shapes: Vec<SlotShapeSnapshot>,
}

#[derive(Clone, Debug)]
pub struct OutputStatusCore {
    pub armed: bool,
    pub target: String,
    pub port_address: u16,
    pub compat_zero: bool,
    pub sequence: u8,
    pub sent_frames: u64,
    pub last_error: Option<String>,
}

impl Default for OutputStatusCore {
    fn default() -> Self {
        Self {
            armed: false,
            target: String::new(),
            port_address: 0,
            compat_zero: false,
            sequence: 1,
            sent_frames: 0,
            last_error: None,
        }
    }
}

impl OutputStatusCore {
    pub fn to_api(&self, blackout: bool, playing: bool) -> OutputStatus {
        OutputStatus {
            armed: self.armed,
            blackout,
            playing,
            target: self.target.clone(),
            port_address: self.port_address,
            compat_zero: self.compat_zero,
            sequence: self.sequence,
            sent_frames: self.sent_frames,
            last_error: self.last_error.clone(),
        }
    }
}
