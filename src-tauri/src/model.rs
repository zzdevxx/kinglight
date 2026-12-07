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
    pub sequence: u8,
    pub sent_frames: u64,
    pub last_error: Option<String>,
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
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChannelRow {
    pub channel: u16,
    pub address: u16,
    pub name: String,
    pub kind: String,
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
            sequence: self.sequence,
            sent_frames: self.sent_frames,
            last_error: self.last_error.clone(),
        }
    }
}
