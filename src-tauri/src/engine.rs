use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, RwLock};

use crate::model::{
    slope_curve, validate_chase_options, validate_chase_timing, validate_scene_timing,
    ChannelRow, ChaseOptions, ChaseSnapshot, ChaseTiming, EncoderMode, FixtureSnapshot,
    FrameSnapshot, Interleave, OutputStatusCore, PatchChannel, PatchedFixture, RecordMode,
    SceneTiming, ShapeDirection, ShapeParams, ShapeSnapshot, SlotShapeSnapshot,
    CHASE_TEMPO_MAX, CHASE_TEMPO_MIN, MAX_CHASE_STEPS, MERGE_AUTO, MERGE_HTP, MERGE_LTP,
    SLOPE_LINEAR, SLOPE_SMOOTH,
};
#[cfg(test)]
use crate::model::{SLOPE_EASE_IN, SLOPE_EASE_OUT};
use crate::profile::{find_profile, ChannelKind, FixtureProfile, MH19_ID};
use crate::storage::{
    ShowDocument, StoredChaseStep, StoredCueFixture, StoredFixture, StoredProgrammer, StoredShape,
    StoredSlot, StoredSlotShape, MAX_CHANNELS_PER_FIXTURE, PROFILE_DIGEST, SCHEMA_VERSION,
};
use crate::{DMX_LEN, FIXTURE_COUNT};

pub const SHAPE_KINDS: [&str; 11] = [
    "Circle",
    "CircleTwoWay",
    "Figure8",
    "Spiral",
    "Square",
    "Diamond",
    "PanSwing",
    "TiltSwing",
    "Dimmer",
    "RGB",
    "Color",
];

pub const PAGE_CAPACITY: usize = 6;
pub const SLOT_COUNT: usize = 16;
pub const MAX_SHAPES: usize = 10;
pub const FADER_COUNT: usize = 16;
pub const MAX_DMX_CHANNELS: u16 = 256;
pub const MAX_TIMING_MS: u32 = crate::model::MAX_TIMING_MS;

#[derive(Clone, Debug)]
pub struct FixtureState {
    pub slot: u8,
    pub id: String,
    pub label: String,
    pub selected: bool,
    pub profile_id: String,
    pub start: u16,
    pub values: Vec<u16>,
    pub programmer: Vec<Option<u16>>,
    /// Override gabung per kanal sejajar values: 0 auto, 1 HTP, 2 LTP.
    pub merge_modes: Vec<u8>,
    /// Kurva slope per kanal sejajar values: 0 linear sampai 3 smooth.
    pub slopes: Vec<u8>,
}

impl FixtureState {
    fn new(slot: usize) -> Self {
        let profile = find_profile(MH19_ID).expect("profil MH19 tersedia");
        if slot > 12 {
            return Self {
                slot: slot as u8,
                id: format!("fixture-{slot:02}"),
                label: format!("Unit {slot:02}"),
                selected: false,
                profile_id: String::new(),
                start: 0,
                values: Vec::new(),
                programmer: Vec::new(),
                merge_modes: Vec::new(),
                slopes: Vec::new(),
            };
        }
        let pan: u16 = {
            let spread = (slot - 1) as f64 / 11.0;
            to_byte(0.08 + 0.84 * spread)
        };
        let mut values = vec![0u16; profile.footprint()];
        values[1] = 255;
        values[2] = 255;
        values[3] = pan;
        values[5] = 128;
        values[7] = 255;
        values[8] = 255;
        values[9] = 255;
        Self {
            slot: slot as u8,
            id: format!("fixture-{slot:02}"),
            label: format!("Unit {slot:02}"),
            selected: false,
            profile_id: profile.id.clone(),
            start: (slot as u16 - 1) * 19 + 1,
            programmer: vec![None; values.len()],
            merge_modes: vec![MERGE_AUTO; values.len()],
            slopes: vec![SLOPE_LINEAR; values.len()],
            values,
        }
    }

    fn footprint(&self) -> usize {
        self.values.len()
    }

    fn profile(&self) -> Option<FixtureProfile> {
        if self.profile_id.is_empty() {
            return None;
        }
        find_profile(&self.profile_id)
    }

    fn is_patched(&self) -> bool {
        !self.profile_id.is_empty() && self.start > 0 && !self.values.is_empty()
    }

    fn channel_kind(&self, index: usize) -> Option<ChannelKind> {
        self.profile()
            .and_then(|profile| profile.channels.get(index).map(|channel| channel.kind))
    }

    fn merge_mode_at(&self, index: usize) -> u8 {
        self.merge_modes.get(index).copied().unwrap_or(MERGE_AUTO)
    }

    fn slope_at(&self, index: usize) -> u8 {
        self.slopes.get(index).copied().unwrap_or(SLOPE_LINEAR)
    }

    fn merge_label_at(&self, index: usize) -> &'static str {
        match self.merge_mode_at(index) {
            MERGE_HTP => "htp",
            MERGE_LTP => "ltp",
            _ => "auto",
        }
    }

    /// Kanal efektif HTP: override patch menang atas flag htp profil
    /// (termasuk fallback gobo pada profil tanpa dimmer).
    fn channel_is_htp(&self, index: usize) -> bool {
        match self.merge_mode_at(index) {
            MERGE_HTP => true,
            MERGE_LTP => false,
            _ => self
                .profile()
                .and_then(|profile| {
                    profile
                        .channels
                        .get(index)
                        .map(|channel| channel.htp)
                })
                .unwrap_or_else(|| {
                    self.channel_kind(index)
                        .map(|kind| kind.is_intensity())
                        .unwrap_or(false)
                }),
        }
    }

    fn cumulative_indices(&self, kind: ChannelKind) -> Vec<usize> {
        match self.profile() {
            Some(profile) => profile
                .channels
                .iter()
                .enumerate()
                .filter_map(|(index, channel)| (channel.kind == kind).then_some(index))
                .collect(),
            None => Vec::new(),
        }
    }

    fn first_index(&self, kind: ChannelKind) -> Option<usize> {
        self.cumulative_indices(kind).into_iter().next()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SlotKind {
    #[default]
    Scene,
    Chase,
}

impl SlotKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Scene => "scene",
            Self::Chase => "chase",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "scene" => Some(Self::Scene),
            "chase" => Some(Self::Chase),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SlotShapeState {
    pub kind: String,
    pub params: ShapeParams,
    pub targets: Vec<usize>,
    pub size_static: bool,
    pub speed_static: bool,
}

impl SlotShapeState {
    pub fn signature(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}|{:?}",
            self.kind,
            self.params.speed.to_bits(),
            self.params.bpm.map(f64::to_bits).unwrap_or(0),
            self.params.repeat,
            self.params.interleave as u8,
            self.params.direction as u8,
            self.params.size.to_bits(),
            self.params.spread.to_bits(),
            self.params.amplitude.to_bits(),
            self.targets
        )
    }
}

#[derive(Clone, Debug)]
pub struct ChaseStepState {
    pub cue: SlotState,
    pub timing: Option<ChaseTiming>,
    pub shapes: Vec<SlotShapeState>,
}

#[derive(Clone, Debug)]
pub struct SlotState {
    pub fixtures: Vec<[u16; MAX_CHANNELS_PER_FIXTURE]>,
    pub mask: Vec<[bool; MAX_CHANNELS_PER_FIXTURE]>,
    pub lengths: Vec<u16>,
    pub kind: SlotKind,
    pub chase_steps: Vec<ChaseStepState>,
    pub timing: SceneTiming,
    pub chase_timing: ChaseTiming,
    pub chase_options: ChaseOptions,
    pub shapes: Vec<SlotShapeState>,
}

impl SlotState {
    fn blank() -> Self {
        Self {
            fixtures: vec![[0u16; MAX_CHANNELS_PER_FIXTURE]; FIXTURE_COUNT],
            mask: vec![[false; MAX_CHANNELS_PER_FIXTURE]; FIXTURE_COUNT],
            lengths: vec![0u16; FIXTURE_COUNT],
            kind: SlotKind::Scene,
            chase_steps: Vec::new(),
            timing: SceneTiming::default(),
            chase_timing: ChaseTiming::default(),
            chase_options: ChaseOptions::default(),
            shapes: Vec::new(),
        }
    }

    fn from_fixtures(fixtures: &[FixtureState]) -> Self {
        let mut slot = Self::blank();
        for (index, fixture) in fixtures.iter().enumerate() {
            slot.lengths[index] = fixture.footprint() as u16;
            for (channel, value) in fixture.values.iter().enumerate().take(MAX_CHANNELS_PER_FIXTURE) {
                slot.fixtures[index][channel] = *value;
                slot.mask[index][channel] = true;
            }
        }
        slot
    }

    fn value(&self, fixture: usize, channel: usize) -> u16 {
        self.fixtures
            .get(fixture)
            .and_then(|row| row.get(channel).copied())
            .unwrap_or(0)
    }

    fn masked(&self, fixture: usize, channel: usize) -> bool {
        self.mask
            .get(fixture)
            .and_then(|row| row.get(channel).copied())
            .unwrap_or(false)
    }
}

#[derive(Clone, Debug)]
pub struct ShapeState {
    pub id: u8,
    pub kind: String,
    pub params: ShapeParams,
    pub playing: bool,
    pub phase_ms: u128,
    pub targets: Vec<usize>,
    pub owner: String,
}

impl ShapeState {
    fn new(id: u8, kind: &str, params: ShapeParams) -> Self {
        Self {
            id,
            kind: kind.to_string(),
            params,
            playing: false,
            phase_ms: 0,
            targets: (0..FIXTURE_COUNT).collect(),
            owner: "live".to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FadePhase {
    #[default]
    Idle,
    WaitIn,
    FadeIn,
    Active,
    WaitOut,
    FadeOut,
}

#[derive(Clone, Debug)]
pub struct SceneFadeState {
    pub htp_env: f64,
    pub ltp_env: f64,
    pub htp_phase: FadePhase,
    pub ltp_phase: FadePhase,
    pub htp_elapsed_ms: u128,
    pub ltp_elapsed_ms: u128,
}

impl Default for SceneFadeState {
    fn default() -> Self {
        Self {
            htp_env: 0.0,
            ltp_env: 0.0,
            htp_phase: FadePhase::Idle,
            ltp_phase: FadePhase::Idle,
            htp_elapsed_ms: 0,
            ltp_elapsed_ms: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ChaseRuntime {
    pub step: usize,
    pub elapsed_ms: u128,
    pub active: bool,
    pub waiting_link: bool,
    pub finished: bool,
    pub from_step: Option<usize>,
    /// Sisa milidetik pecahan dari skala tempo agar tempo non-bulat tidak
    /// kehilangan waktu pada tick kecil.
    pub frac_ms: f64,
}

impl ChaseRuntime {
    fn new() -> Self {
        Self {
            step: 0,
            elapsed_ms: 0,
            active: true,
            waiting_link: false,
            finished: false,
            from_step: None,
            frac_ms: 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct EngineState {
    pub fixtures: Vec<FixtureState>,
    pub pages: Vec<Vec<SlotState>>,
    pub levels: Vec<Vec<u16>>,
    pub recorded: Vec<Vec<bool>>,
    pub revisions: Vec<u64>,
    pub page_count: u8,
    pub active_page: u8,
    pub channel_bank: u8,
    pub active_group: u8,
    pub encoder_mode: EncoderMode,
    pub record_mode: RecordMode,
    pub master: u16,
    pub blackout: bool,
    pub latch: Option<Vec<u16>>,
    pub shapes: Vec<ShapeState>,
    pub selected_shape: u8,
    pub playing: bool,
    pub frame_id: u64,
    pub scene_fades: Vec<Vec<SceneFadeState>>,
    pub chase_runtime: Vec<Vec<Option<ChaseRuntime>>>,
    pub slot_shape_phase: HashMap<(u8, u8, String), u128>,
    /// Chase yang sedang terhubung ke kontrol playback (manual 8.3),
    /// sebagai (page, slot) indeks nol. Hanya runtime, tidak disimpan.
    pub connected_chase: Option<(usize, usize)>,
    /// Tempo hidup chase terhubung per (page, slot). Hanya runtime;
    /// SaveSpeed membakar tempo ke waktu global chase.
    pub chase_tempos: HashMap<(usize, usize), f64>,
    flash_saved_levels: HashMap<(usize, usize), u16>,
}

#[derive(Clone, Debug)]
pub struct FrameBundle {
    pub frame_id: u64,
    pub dmx: [u8; DMX_LEN],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShapeEffect {
    pub dimmer: Option<u16>,
    pub pan: Option<u16>,
    pub tilt: Option<u16>,
    pub color: Option<[u16; 3]>,
}

pub fn htp(values: &[u16]) -> u16 {
    values.iter().copied().max().unwrap_or(0)
}

pub fn scale_intensity(value: u16, master: u16) -> u16 {
    ((value as u32 * master as u32) / u16::MAX as u32) as u16
}

pub fn encoder_step(mode: EncoderMode) -> i64 {
    match mode {
        EncoderMode::Normal => 1024,
        EncoderMode::Fine => 128,
        EncoderMode::Ultra => 16,
    }
}

pub fn scale_level_env(value: u16, level: u16, env: f64) -> u16 {
    let env = env.clamp(0.0, 1.0);
    ((value as f64 * level as f64 * env) / u16::MAX as f64).round() as u16
}

pub fn lerp_u16(from: u16, to: u16, progress: f64) -> u16 {
    let progress = progress.clamp(0.0, 1.0);
    (from as f64 + (to as f64 - from as f64) * progress).round() as u16
}

fn advance_envelope(
    env: &mut f64,
    phase: &mut FadePhase,
    elapsed_ms: &mut u128,
    active: bool,
    wait_ms: u32,
    fade_ms: u32,
    delta_ms: u128,
) {
    let wait = u128::from(wait_ms);
    let fade = u128::from(fade_ms);
    if active {
        match *phase {
            FadePhase::Idle | FadePhase::WaitOut | FadePhase::FadeOut => {
                *phase = FadePhase::WaitIn;
                *elapsed_ms = 0;
            }
            FadePhase::Active => {
                *env = 1.0;
                return;
            }
            FadePhase::WaitIn | FadePhase::FadeIn => {}
        }
        if *phase == FadePhase::WaitIn {
            if wait > 0 {
                *elapsed_ms = elapsed_ms.saturating_add(delta_ms);
                if *elapsed_ms < wait {
                    return;
                }
                *phase = FadePhase::FadeIn;
                *elapsed_ms = 0;
            } else {
                *phase = FadePhase::FadeIn;
                *elapsed_ms = 0;
            }
        }
        if *phase == FadePhase::FadeIn {
            if fade == 0 {
                *env = 1.0;
                *phase = FadePhase::Active;
                return;
            }
            *env = (*env + delta_ms as f64 / fade as f64).min(1.0);
            if *env >= 1.0 {
                *env = 1.0;
                *phase = FadePhase::Active;
            }
        }
    } else {
        match *phase {
            FadePhase::Active | FadePhase::FadeIn | FadePhase::WaitIn => {
                *phase = FadePhase::WaitOut;
                *elapsed_ms = 0;
            }
            FadePhase::Idle => {
                *env = 0.0;
                return;
            }
            FadePhase::WaitOut | FadePhase::FadeOut => {}
        }
        if *phase == FadePhase::WaitOut {
            if wait > 0 {
                *elapsed_ms = elapsed_ms.saturating_add(delta_ms);
                if *elapsed_ms < wait {
                    return;
                }
                *phase = FadePhase::FadeOut;
                *elapsed_ms = 0;
            } else {
                *phase = FadePhase::FadeOut;
                *elapsed_ms = 0;
            }
        }
        if *phase == FadePhase::FadeOut {
            if fade == 0 {
                *env = 0.0;
                *phase = FadePhase::Idle;
                return;
            }
            *env = (*env - delta_ms as f64 / fade as f64).max(0.0);
            if *env <= 0.0 {
                *env = 0.0;
                *phase = FadePhase::Idle;
            }
        }
    }
}

pub fn chase_progress(elapsed_ms: u128, wait_ms: u32, fade_ms: u32) -> f64 {
    let wait = u128::from(wait_ms);
    if elapsed_ms < wait {
        return 0.0;
    }
    if fade_ms == 0 {
        return 1.0;
    }
    ((elapsed_ms - wait) as f64 / fade_ms as f64).clamp(0.0, 1.0)
}

pub fn chase_step_total(timing: &ChaseTiming) -> u128 {
    let htp = u128::from(timing.hw_ms) + u128::from(timing.hf_ms);
    let ltp = u128::from(timing.lw_ms) + u128::from(timing.lf_ms);
    htp.max(ltp)
}

pub fn validate_shape_kind(kind: &str) -> Result<(), String> {
    if SHAPE_KINDS.contains(&kind) {
        Ok(())
    } else {
        Err(format!("INVALID_SHAPE: bentuk {kind} tidak dikenal"))
    }
}

pub fn validate_shape_params(params: &ShapeParams) -> Result<ShapeParams, String> {
    if !params.speed.is_finite()
        || !params.size.is_finite()
        || !params.spread.is_finite()
        || !params.amplitude.is_finite()
        || params.bpm.is_some_and(|bpm| !bpm.is_finite())
    {
        return Err("INVALID_SHAPE: parameter mengandung nilai tidak hingga".to_string());
    }
    Ok(ShapeParams {
        speed: params.speed.clamp(0.01, 8.0),
        bpm: params.bpm.filter(|bpm| *bpm > 0.0),
        size: params.size.clamp(0.0, 1.0),
        spread: params.spread.clamp(0.0, 1.0),
        repeat: params.repeat.clamp(0, 16),
        interleave: params.interleave,
        direction: params.direction,
        amplitude: params.amplitude.clamp(0.0, 1.0),
    })
}

fn shape_phase(
    params: &ShapeParams,
    phase_ms: u128,
    position: usize,
    target_count: usize,
) -> f64 {
    let cycle_ms = match params.bpm.filter(|bpm| *bpm > 0.0) {
        Some(bpm) => 60_000.0 / bpm,
        None => 2_000.0 / params.speed.clamp(0.01, 8.0),
    };
    let temporal = phase_ms as f64 / cycle_ms.max(1.0);
    let repeats = params.repeat.clamp(0, 16) as f64;
    let positioned = match params.interleave {
        Interleave::None => position as f64,
        Interleave::Even => (position / 2) as f64,
        Interleave::Odd => ((position + 1) / 2) as f64,
    };
    let spatial = (positioned / target_count.max(1) as f64)
        * params.spread.clamp(0.0, 1.0)
        * (repeats / 16.0);
    let mut t = (temporal + spatial).rem_euclid(1.0);
    t = match params.direction {
        ShapeDirection::Left => t,
        ShapeDirection::Right => 1.0 - t,
        ShapeDirection::Bounce => {
            if t < 0.5 {
                t * 2.0
            } else {
                (1.0 - t) * 2.0
            }
        }
        ShapeDirection::Cross => {
            if position % 2 == 1 {
                1.0 - t
            } else {
                t
            }
        }
    };
    t
}

pub fn shape_values_for(
    kind: &str,
    params: &ShapeParams,
    phase_ms: u128,
    position: usize,
    target_count: usize,
) -> (u16, u16) {
    let t = shape_phase(params, phase_ms, position, target_count);
    let size = params.size.clamp(0.0, 1.0) * 0.5;
    let amplitude = params.amplitude.clamp(0.0, 1.0) * 0.5;
    let tau = std::f64::consts::TAU;
    let (pan, tilt) = match kind {
        "CircleTwoWay" => {
            let folded = if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 };
            let angle = tau * folded;
            (0.5 + size * angle.cos(), 0.5 + size * angle.sin())
        }
        "Figure8" => (
            0.5 + size * (tau * t).sin(),
            0.5 + size * (2.0 * tau * t).sin() * 0.75,
        ),
        "Spiral" => {
            let radius = size * t;
            let angle = 2.0 * tau * t;
            (0.5 + radius * angle.cos(), 0.5 + radius * angle.sin())
        }
        "Square" => square_path(t, size),
        "Diamond" => diamond_path(t, size),
        "PanSwing" => (0.5 + amplitude * (tau * t).sin(), 0.5),
        "TiltSwing" => (0.5, 0.5 + amplitude * (tau * t).sin()),
        _ => {
            let angle = tau * t;
            (0.5 + size * angle.cos(), 0.5 + size * angle.sin())
        }
    };
    (to_u16(pan), to_u16(tilt))
}

pub fn shape_values(kind: &str, params: &ShapeParams, phase_ms: u128, index: usize) -> (u16, u16) {
    shape_values_for(kind, params, phase_ms, index, FIXTURE_COUNT)
}

pub fn shape_effect(
    kind: &str,
    params: &ShapeParams,
    phase_ms: u128,
    position: usize,
    target_count: usize,
) -> ShapeEffect {
    let t = shape_phase(params, phase_ms, position, target_count);
    let tau = std::f64::consts::TAU;
    match kind {
        "Dimmer" => {
            let wave = 0.5 + params.amplitude.clamp(0.0, 1.0) * 0.5 * (tau * t).sin();
            ShapeEffect {
                dimmer: Some(to_u16(wave)),
                ..ShapeEffect::default()
            }
        }
        "RGB" => {
            let wave = |phase: f64| to_u16(0.5 + 0.5 * (tau * t + phase).sin());
            ShapeEffect {
                dimmer: Some(u16::MAX),
                color: Some([wave(0.0), wave(tau / 3.0), wave(2.0 * tau / 3.0)]),
                ..ShapeEffect::default()
            }
        }
        "Color" => {
            const PALETTE: [[u16; 3]; 6] = [
                [u16::MAX, u16::MAX, u16::MAX],
                [u16::MAX, 0, 0],
                [0, u16::MAX, 0],
                [0, 0, u16::MAX],
                [u16::MAX, u16::MAX, 0],
                [0, u16::MAX, u16::MAX],
            ];
            let step = ((t * PALETTE.len() as f64).floor() as usize) % PALETTE.len();
            ShapeEffect {
                dimmer: Some(u16::MAX),
                color: Some(PALETTE[step]),
                ..ShapeEffect::default()
            }
        }
        _ => {
            let (pan, tilt) = shape_values_for(kind, params, phase_ms, position, target_count);
            ShapeEffect {
                pan: Some(pan),
                tilt: Some(tilt),
                ..ShapeEffect::default()
            }
        }
    }
}

fn square_path(t: f64, size: f64) -> (f64, f64) {
    let segment = (t * 4.0).floor() as usize;
    let local = (t * 4.0) - segment as f64;
    match segment.min(3) {
        0 => (0.5 + size, 0.5 - size + local * size * 2.0),
        1 => (0.5 + size - local * size * 2.0, 0.5 + size),
        2 => (0.5 - size, 0.5 + size - local * size * 2.0),
        _ => (0.5 - size + local * size * 2.0, 0.5 - size),
    }
}

fn diamond_path(t: f64, size: f64) -> (f64, f64) {
    let segment = (t * 4.0).floor() as usize;
    let local = (t * 4.0) - segment as f64;
    match segment.min(3) {
        0 => (0.5 + local * size, 0.5 - size + local * size),
        1 => (0.5 + size - local * size, 0.5 + local * size),
        2 => (0.5 - local * size, 0.5 + size - local * size),
        _ => (0.5 - size + local * size, 0.5 - local * size),
    }
}

fn to_u16(value: f64) -> u16 {
    (value.clamp(0.0, 1.0) * u16::MAX as f64).round() as u16
}

fn to_byte(value: f64) -> u16 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u16
}

fn validate_slot(slot: u8) -> Result<usize, String> {
    if slot == 0 || slot as usize > SLOT_COUNT {
        return Err(format!("INVALID_SLOT: slot {slot} di luar rentang 1..16"));
    }
    Ok(slot as usize - 1)
}

fn validate_shape_id(shapes: &[ShapeState], id: u8) -> Result<usize, String> {
    shapes
        .iter()
        .position(|shape| shape.id == id)
        .ok_or_else(|| format!("INVALID_SHAPE: shape {id} tidak ditemukan"))
}

impl Default for EngineState {
    fn default() -> Self {
        Self::new()
    }
}

impl EngineState {
    pub fn new() -> Self {
        let fixtures: Vec<FixtureState> = (1..=FIXTURE_COUNT).map(FixtureState::new).collect();
        let template = SlotState::from_fixtures(&fixtures);
        let pages = (0..PAGE_CAPACITY)
            .map(|_| vec![template.clone(); SLOT_COUNT])
            .collect();
        Self {
            levels: vec![vec![0u16; SLOT_COUNT]; PAGE_CAPACITY],
            recorded: vec![vec![false; SLOT_COUNT]; PAGE_CAPACITY],
            revisions: vec![1; PAGE_CAPACITY],
            fixtures,
            pages,
            page_count: 5,
            active_page: 1,
            channel_bank: 1,
            active_group: 0,
            encoder_mode: EncoderMode::Normal,
            record_mode: RecordMode::Channel,
            master: u16::MAX,
            blackout: false,
            latch: None,
            shapes: vec![ShapeState::new(1, SHAPE_KINDS[0], ShapeParams::default())],
            selected_shape: 1,
            playing: false,
            frame_id: 0,
            scene_fades: vec![vec![SceneFadeState::default(); SLOT_COUNT]; PAGE_CAPACITY],
            chase_runtime: vec![vec![None; SLOT_COUNT]; PAGE_CAPACITY],
            slot_shape_phase: HashMap::new(),
            connected_chase: None,
            chase_tempos: HashMap::new(),
            flash_saved_levels: HashMap::new(),
        }
    }

    fn page_index(&self) -> usize {
        self.active_page.saturating_sub(1) as usize
    }

    fn page_limit(&self) -> usize {
        self.page_count.clamp(1, PAGE_CAPACITY as u8) as usize
    }

    pub(crate) fn selected_indices(&self) -> Vec<usize> {
        self.fixtures
            .iter()
            .enumerate()
            .filter_map(|(index, fixture)| fixture.selected.then_some(index))
            .collect()
    }

    pub(crate) fn target_indices(&self) -> Vec<usize> {
        if self.active_group > 0 {
            let start = (self.active_group as usize - 1) * 4;
            return (start..start + 4).collect();
        }
        let selected = self.selected_indices();
        if selected.is_empty() {
            (0..FIXTURE_COUNT).collect()
        } else {
            selected
        }
    }

    fn shape_targets(&self) -> Vec<usize> {
        let selected = self.selected_indices();
        if selected.is_empty() {
            (0..FIXTURE_COUNT).collect()
        } else {
            selected
        }
    }

    fn shape_mut(&mut self, id: u8) -> Result<&mut ShapeState, String> {
        let index = validate_shape_id(&self.shapes, id)?;
        Ok(&mut self.shapes[index])
    }

    fn set_programmer_channel(&mut self, index: usize, channel: usize, value: u16) {
        if let Some(slot) = self.fixtures[index].programmer.get_mut(channel) {
            *slot = Some(value.min(255));
        }
    }

    fn combined_16(&self, index: usize, coarse: ChannelKind, fine: ChannelKind) -> u16 {
        let fixture = &self.fixtures[index];
        let coarse_value = fixture
            .first_index(coarse)
            .and_then(|offset| fixture.programmer[offset].or(Some(fixture.values[offset])))
            .unwrap_or(128);
        let fine_value = fixture
            .first_index(fine)
            .and_then(|offset| fixture.programmer[offset].or(Some(fixture.values[offset])))
            .unwrap_or(0);
        (coarse_value << 8) | (fine_value & 0x00ff)
    }

    fn set_combined_16(
        &mut self,
        index: usize,
        coarse: ChannelKind,
        fine: ChannelKind,
        value16: u16,
    ) {
        let coarse_offset = self.fixtures[index].first_index(coarse);
        let fine_offset = self.fixtures[index].first_index(fine);
        if let Some(offset) = coarse_offset {
            self.set_programmer_channel(index, offset, value16 >> 8);
        }
        if let Some(offset) = fine_offset {
            self.set_programmer_channel(index, offset, value16 & 0x00ff);
        }
    }

    fn effective_chase_timing(&self, page: usize, slot: usize, step: usize) -> ChaseTiming {
        let store = &self.pages[page][slot];
        store
            .chase_steps
            .get(step)
            .and_then(|step| step.timing.clone())
            .unwrap_or_else(|| store.chase_timing.clone())
    }

    fn start_chase_runtime(&self, page: usize, slot: usize) -> ChaseRuntime {
        let store = &self.pages[page][slot];
        let timing = self.effective_chase_timing(page, slot, 0);
        let mut runtime = ChaseRuntime::new();
        runtime.elapsed_ms = match store.chase_options.skip_first {
            1 => u128::from(timing.hw_ms).max(u128::from(timing.lw_ms)),
            2 => chase_step_total(&timing),
            _ => 0,
        };
        runtime
    }

    fn sync_scene_fade(&mut self, page: usize, slot: usize) {
        if self.pages[page][slot].kind != SlotKind::Scene {
            return;
        }
        let timing = self.pages[page][slot].timing.clone();
        let fade = &mut self.scene_fades[page][slot];
        let active = self.playing && self.recorded[page][slot] && self.levels[page][slot] > 0;
        if timing.mode == 0 {
            fade.htp_env = if active { 1.0 } else { 0.0 };
            fade.ltp_env = if active { 1.0 } else { 0.0 };
            fade.htp_phase = if active { FadePhase::Active } else { FadePhase::Idle };
            fade.ltp_phase = if active { FadePhase::Active } else { FadePhase::Idle };
            fade.htp_elapsed_ms = 0;
            fade.ltp_elapsed_ms = 0;
        }
    }

    pub fn advance_timers(&mut self, delta_ms: u128) {
        self.advance_scene_fades(delta_ms);
        self.advance_chases(delta_ms);
        self.advance_slot_shape_phases(delta_ms);
    }

    fn advance_slot_shape_phases(&mut self, delta_ms: u128) {
        if !self.playing {
            return;
        }
        let mut active: Vec<(u8, u8, String)> = Vec::new();
        for page in 0..self.page_limit() {
            for slot in 0..SLOT_COUNT {
                if self.levels[page][slot] == 0 || !self.recorded[page][slot] {
                    continue;
                }
                let store = &self.pages[page][slot];
                let shapes: &[SlotShapeState] = if store.kind == SlotKind::Chase {
                    let step_index = self.chase_runtime[page][slot]
                        .as_ref()
                        .map(|runtime| runtime.step)
                        .unwrap_or(0);
                    store
                        .chase_steps
                        .get(step_index)
                        .map(|step| step.shapes.as_slice())
                        .unwrap_or(&[])
                } else {
                    &store.shapes
                };
                for shape in shapes {
                    active.push((page as u8, slot as u8, shape.signature()));
                }
            }
        }
        for key in active {
            *self.slot_shape_phase.entry(key).or_insert(0) += delta_ms;
        }
    }

    fn advance_scene_fades(&mut self, delta_ms: u128) {
        for page in 0..PAGE_CAPACITY {
            for slot in 0..SLOT_COUNT {
                if self.pages[page][slot].kind != SlotKind::Scene || !self.recorded[page][slot] {
                    self.scene_fades[page][slot] = SceneFadeState::default();
                    continue;
                }
                let timing = self.pages[page][slot].timing.clone();
                let level = self.levels[page][slot];
                let active = self.playing && level > 0;
                if timing.mode == 0 {
                    let fade = &mut self.scene_fades[page][slot];
                    fade.htp_env = if active { 1.0 } else { 0.0 };
                    fade.ltp_env = if active { 1.0 } else { 0.0 };
                    fade.htp_phase = if active { FadePhase::Active } else { FadePhase::Idle };
                    fade.ltp_phase = if active { FadePhase::Active } else { FadePhase::Idle };
                    fade.htp_elapsed_ms = 0;
                    fade.ltp_elapsed_ms = 0;
                    continue;
                }
                let fade = &mut self.scene_fades[page][slot];
                advance_envelope(
                    &mut fade.htp_env,
                    &mut fade.htp_phase,
                    &mut fade.htp_elapsed_ms,
                    active,
                    timing.hw_ms,
                    timing.hf_ms,
                    delta_ms,
                );
                if timing.mode == 1 {
                    advance_envelope(
                        &mut fade.ltp_env,
                        &mut fade.ltp_phase,
                        &mut fade.ltp_elapsed_ms,
                        active,
                        timing.lw_ms,
                        timing.lf_ms,
                        delta_ms,
                    );
                } else {
                    fade.ltp_env = if active { f64::from(level) / f64::from(u16::MAX) } else { 0.0 };
                    fade.ltp_phase = if active { FadePhase::Active } else { FadePhase::Idle };
                    fade.ltp_elapsed_ms = 0;
                }
            }
        }
    }

    fn advance_chases(&mut self, delta_ms: u128) {
        for page in 0..PAGE_CAPACITY {
            for slot in 0..SLOT_COUNT {
                let (steps_len, options) = {
                    let store = &self.pages[page][slot];
                    (store.chase_steps.len(), store.chase_options.clone())
                };
                if self.pages[page][slot].kind != SlotKind::Chase
                    || !self.recorded[page][slot]
                    || steps_len == 0
                {
                    self.chase_runtime[page][slot] = None;
                    continue;
                }
                if !self.playing || self.levels[page][slot] == 0 {
                    self.chase_runtime[page][slot] = None;
                    continue;
                }
                if self.chase_runtime[page][slot].is_none() {
                    self.chase_runtime[page][slot] = Some(self.start_chase_runtime(page, slot));
                }
                let tempo = self.chase_tempo(page, slot);
                if let Some(runtime) = &mut self.chase_runtime[page][slot] {
                    let scaled = delta_ms as f64 * tempo + runtime.frac_ms;
                    let whole = scaled.trunc();
                    runtime.frac_ms = scaled - whole;
                    runtime.elapsed_ms = runtime.elapsed_ms.saturating_add(whole as u128);
                }
                for _ in 0..=steps_len {
                    let (step, elapsed_ms, waiting_link, finished) = {
                        let runtime = self.chase_runtime[page][slot].as_ref().expect("chase runtime");
                        (
                            runtime.step,
                            runtime.elapsed_ms,
                            runtime.waiting_link,
                            runtime.finished,
                        )
                    };
                    if waiting_link || finished {
                        break;
                    }
                    let timing = self.effective_chase_timing(page, slot, step);
                    let total = chase_step_total(&timing);
                    if elapsed_ms < total {
                        break;
                    }
                    let remaining = elapsed_ms - total;
                    let runtime = self.chase_runtime[page][slot].as_mut().expect("chase runtime");
                    if !timing.link {
                        runtime.waiting_link = true;
                        runtime.elapsed_ms = total;
                        break;
                    }
                    let finished_now = if runtime.step + 1 < steps_len {
                        runtime.step += 1;
                        runtime.from_step = None;
                        false
                    } else if options.loop_playback {
                        runtime.from_step = Some(runtime.step);
                        runtime.step = 0;
                        false
                    } else {
                        runtime.finished = true;
                        true
                    };
                    runtime.elapsed_ms = if finished_now { total } else { remaining };
                    if finished_now || total == 0 {
                        break;
                    }
                }
            }
        }
    }

    pub fn chase_advance(&mut self, slot: u8) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        let store = &self.pages[page][index];
        if store.kind != SlotKind::Chase || !self.recorded[page][index] || store.chase_steps.is_empty() {
            return Err(format!("INVALID_CHASE: slot {slot} bukan chase yang direkam"));
        }
        let steps_len = store.chase_steps.len();
        let options = store.chase_options.clone();
        if self.chase_runtime[page][index].is_none() {
            self.chase_runtime[page][index] = Some(self.start_chase_runtime(page, index));
            return Ok(());
        }
        let finished = self.chase_runtime[page][index]
            .as_ref()
            .map(|runtime| runtime.finished)
            .unwrap_or(false);
        if finished {
            self.chase_runtime[page][index] = Some(self.start_chase_runtime(page, index));
            return Ok(());
        }
        let runtime = self.chase_runtime[page][index].as_mut().expect("chase runtime");
        if runtime.waiting_link {
            runtime.waiting_link = false;
            runtime.elapsed_ms = 0;
            if runtime.step + 1 < steps_len {
                runtime.step += 1;
                runtime.from_step = None;
            } else if options.loop_playback {
                runtime.from_step = Some(runtime.step);
                runtime.step = 0;
            } else {
                runtime.finished = true;
            }
        }
        Ok(())
    }

    fn chase_layer(
        &self,
        page: usize,
        slot: usize,
        fixture: usize,
        channel: usize,
        is_htp: bool,
    ) -> Option<u16> {
        let store = &self.pages[page][slot];
        if store.kind != SlotKind::Chase || store.chase_steps.is_empty() {
            return None;
        }
        let (step, elapsed_ms, from_step) = self.chase_runtime[page][slot]
            .as_ref()
            .map(|runtime| (runtime.step, runtime.elapsed_ms, runtime.from_step))
            .unwrap_or((0, 0, None));
        let step = step.min(store.chase_steps.len() - 1);
        let timing = self.effective_chase_timing(page, slot, step);
        let current = &store.chase_steps[step].cue;
        let base = self.fixtures[fixture]
            .values
            .get(channel)
            .copied()
            .unwrap_or(0);
        let current_masked = current.masked(fixture, channel);
        let target = if current_masked {
            current.value(fixture, channel)
        } else {
            base
        };
        let previous_index = if step > 0 { Some(step - 1) } else { from_step };
        if !current_masked && previous_index.is_none() {
            return None;
        }
        let from_value = match previous_index.and_then(|previous| store.chase_steps.get(previous)) {
            Some(previous_step) => {
                let previous_cue = &previous_step.cue;
                if previous_cue.masked(fixture, channel) {
                    previous_cue.value(fixture, channel)
                } else if is_htp {
                    0
                } else {
                    base
                }
            }
            None => {
                if is_htp {
                    0
                } else {
                    base
                }
            }
        };
        let progress = if is_htp {
            chase_progress(elapsed_ms, timing.hw_ms, timing.hf_ms)
        } else {
            chase_progress(elapsed_ms, timing.lw_ms, timing.lf_ms)
        };
        let progress = slope_curve(self.fixtures[fixture].slope_at(channel), progress);
        Some(lerp_u16(from_value, target, progress))
    }

    fn playback_layer(&self, fixture: usize, channel: usize, is_htp: bool) -> Option<u16> {
        if !self.playing {
            return None;
        }
        let slope = self.fixtures[fixture].slope_at(channel);
        let mut intensity: Vec<u16> = Vec::new();
        let mut latest: Option<((u64, u64), u16)> = None;
        for page in 0..self.page_limit() {
            for slot in 0..SLOT_COUNT {
                let level = self.levels[page][slot];
                if level == 0 || !self.recorded[page][slot] {
                    continue;
                }
                let store = &self.pages[page][slot];
                if store.kind == SlotKind::Chase {
                    if let Some(value) = self.chase_layer(page, slot, fixture, channel, is_htp) {
                        if is_htp {
                            intensity.push(scale_intensity(value, level));
                        } else {
                            let priority = (self.revisions[page], u64::from(level));
                            if latest.is_none_or(|(current, _)| priority >= current) {
                                latest = Some((priority, value));
                            }
                        }
                    }
                    continue;
                }
                if !store.masked(fixture, channel) {
                    continue;
                }
                let value = store.value(fixture, channel);
                if is_htp {
                    let env = if store.timing.mode == 0 {
                        1.0
                    } else {
                        self.scene_fades[page][slot].htp_env
                    };
                    intensity.push(scale_level_env(value, level, slope_curve(slope, env)));
                } else {
                    let base = self.fixtures[fixture]
                        .values
                        .get(channel)
                        .copied()
                        .unwrap_or(0);
                    let (start, env) = match store.timing.mode {
                        0 => (value, 1.0),
                        3 => (0, self.scene_fades[page][slot].ltp_env),
                        _ => (base, self.scene_fades[page][slot].ltp_env),
                    };
                    if env <= 0.0 {
                        continue;
                    }
                    let resolved = lerp_u16(start, value, slope_curve(slope, env));
                    let priority = (self.revisions[page], u64::from(level));
                    if latest.is_none_or(|(current, _)| priority >= current) {
                        latest = Some((priority, resolved));
                    }
                }
            }
        }
        if is_htp {
            if intensity.is_empty() {
                None
            } else {
                Some(htp(&intensity))
            }
        } else {
            latest.map(|(_, value)| value)
        }
    }

    fn apply_shape_effect(
        &self,
        values: &mut [u16],
        fixture: &FixtureState,
        effect: ShapeEffect,
    ) {
        let untouched = |kind: ChannelKind| -> bool {
            fixture
                .cumulative_indices(kind)
                .iter()
                .all(|offset| fixture.programmer.get(*offset).copied().flatten().is_none())
        };
        if let Some(dimmer) = effect.dimmer {
            if let Some(offset) = fixture.first_index(ChannelKind::Dimmer) {
                if fixture.programmer.get(offset).copied().flatten().is_none() {
                    if let Some(value) = values.get_mut(offset) {
                        *value = dimmer >> 8;
                    }
                }
            }
        }
        if let (Some(pan), true) = (effect.pan, untouched(ChannelKind::Pan)) {
            if let Some(offset) = fixture.first_index(ChannelKind::Pan) {
                if let Some(value) = values.get_mut(offset) {
                    *value = pan >> 8;
                }
            }
            if let Some(offset) = fixture.first_index(ChannelKind::PanFine) {
                if let Some(value) = values.get_mut(offset) {
                    *value = pan & 0x00ff;
                }
            }
        }
        if let (Some(tilt), true) = (effect.tilt, untouched(ChannelKind::Tilt)) {
            if let Some(offset) = fixture.first_index(ChannelKind::Tilt) {
                if let Some(value) = values.get_mut(offset) {
                    *value = tilt >> 8;
                }
            }
            if let Some(offset) = fixture.first_index(ChannelKind::TiltFine) {
                if let Some(value) = values.get_mut(offset) {
                    *value = tilt & 0x00ff;
                }
            }
        }
        if let Some(color) = effect.color {
            let touched = [ChannelKind::Red, ChannelKind::Green, ChannelKind::Blue]
                .iter()
                .any(|kind| !untouched(*kind));
            if !touched {
                for (channel, kind) in [ChannelKind::Red, ChannelKind::Green, ChannelKind::Blue]
                    .into_iter()
                    .enumerate()
                {
                    if let Some(offset) = fixture.first_index(kind) {
                        if let Some(value) = values.get_mut(offset) {
                            *value = color[channel] >> 8;
                        }
                    }
                }
            }
        }
    }

    fn resolved_fixture(&self, index: usize) -> Vec<u16> {
        let fixture = &self.fixtures[index];
        let footprint = fixture.footprint();
        let mut values = if fixture.is_patched() {
            fixture.values.clone()
        } else {
            Vec::new()
        };
        if values.is_empty() {
            return values;
        }
        for (channel, value) in values.iter_mut().enumerate() {
            if let Some(playback) = self.playback_layer(index, channel, fixture.channel_is_htp(channel)) {
                *value = playback;
            }
            if let Some(programmer) = fixture.programmer.get(channel).copied().flatten() {
                *value = programmer;
            }
        }

        for shape in &self.shapes {
            if !shape.playing {
                continue;
            }
            let Some(position) = shape.targets.iter().position(|target| *target == index) else {
                continue;
            };
            let effect = shape_effect(
                &shape.kind,
                &shape.params,
                shape.phase_ms,
                position,
                shape.targets.len(),
            );
            self.apply_shape_effect(&mut values, fixture, effect);
        }

        if self.playing {
            for page in 0..self.page_limit() {
                for slot in 0..SLOT_COUNT {
                    let level = self.levels[page][slot];
                    if level == 0 || !self.recorded[page][slot] {
                        continue;
                    }
                    let store = &self.pages[page][slot];
                    let (shapes, env_htp, env_ltp): (&[SlotShapeState], f64, f64) =
                        if store.kind == SlotKind::Chase {
                            let Some(runtime) = self.chase_runtime[page][slot].as_ref() else {
                                continue;
                            };
                            let step_index = runtime.step.min(
                                store.chase_steps.len().saturating_sub(1),
                            );
                            let timing = self.effective_chase_timing(page, slot, step_index);
                            let Some(step) = store.chase_steps.get(step_index) else {
                                continue;
                            };
                            (
                                &step.shapes,
                                chase_progress(runtime.elapsed_ms, timing.hw_ms, timing.hf_ms),
                                chase_progress(runtime.elapsed_ms, timing.lw_ms, timing.lf_ms),
                            )
                        } else {
                            let fade = &self.scene_fades[page][slot];
                            let (env_htp, env_ltp) = if store.timing.mode == 0 {
                                (1.0, 1.0)
                            } else {
                                (fade.htp_env, fade.ltp_env)
                            };
                            (&store.shapes, env_htp, env_ltp)
                        };
                    if shapes.is_empty() {
                        continue;
                    }
                    let level_frac = f64::from(level) / f64::from(u16::MAX);
                    for shape in shapes {
                        let Some(position) =
                            shape.targets.iter().position(|target| *target == index)
                        else {
                            continue;
                        };
                        let phase = self
                            .slot_shape_phase
                            .get(&(page as u8, slot as u8, shape.signature()))
                            .copied()
                            .unwrap_or(0);
                        let mut params = shape.params.clone();
                        if !shape.size_static {
                            params.size *= env_ltp;
                        }
                        let effective_phase = if shape.speed_static {
                            phase
                        } else {
                            (phase as f64 * env_ltp) as u128
                        };
                        let mut effect = shape_effect(
                            &shape.kind,
                            &params,
                            effective_phase,
                            position,
                            shape.targets.len(),
                        );
                        if let Some(dimmer) = effect.dimmer {
                            let mut scaled = f64::from(dimmer) * level_frac;
                            if !shape.size_static {
                                scaled *= env_htp;
                            }
                            effect.dimmer =
                                Some(scaled.round().clamp(0.0, 65535.0) as u16);
                        }
                        self.apply_shape_effect(&mut values, fixture, effect);
                    }
                }
            }
        }

        if self.blackout {
            let latch = self.latch.as_ref();
            for (channel, value) in values.iter_mut().enumerate() {
                let kind = fixture
                    .channel_kind(channel)
                    .unwrap_or(ChannelKind::Generic);
                if kind.is_intensity() {
                    *value = 0;
                    continue;
                }
                if (kind.is_movement() || kind.is_color())
                    && latch
                        .and_then(|latched| latched.get(index * MAX_CHANNELS_PER_FIXTURE + channel))
                        .is_some()
                {
                    *value = latch.unwrap()[index * MAX_CHANNELS_PER_FIXTURE + channel];
                }
            }
        }

        for (channel, value) in values.iter_mut().enumerate() {
            let kind = fixture
                .channel_kind(channel)
                .unwrap_or(ChannelKind::Generic);
            if kind.is_intensity() {
                *value = scale_intensity(*value, self.master);
            }
        }

        debug_assert_eq!(values.len(), footprint);
        values
    }

    fn resolved_all(&self) -> Vec<Vec<u16>> {
        (0..self.fixtures.len())
            .map(|index| self.resolved_fixture(index))
            .collect()
    }

    pub fn resolved_all_values(&self) -> Vec<Vec<u16>> {
        self.resolved_all()
    }

    fn build_frame(&self) -> FrameBundle {
        let mut dmx = [0u8; DMX_LEN];
        for (index, fixture) in self.fixtures.iter().enumerate() {
            if !fixture.is_patched() {
                continue;
            }
            let values = self.resolved_fixture(index);
            for (channel, value) in values.iter().enumerate() {
                let address = fixture.start as usize - 1 + channel;
                if address < DMX_LEN {
                    dmx[address] = *value as u8;
                }
            }
        }
        FrameBundle {
            frame_id: self.frame_id,
            dmx,
        }
    }

    fn channel_rows(&self, bundle: &FrameBundle) -> Vec<ChannelRow> {
        let Some(index) = self
            .fixtures
            .iter()
            .position(|fixture| fixture.selected && fixture.is_patched())
        else {
            return Vec::new();
        };
        let fixture = &self.fixtures[index];
        let profile = match fixture.profile() {
            Some(profile) => profile,
            None => return Vec::new(),
        };
        profile
            .channels
            .iter()
            .enumerate()
            .map(|(offset, channel)| ChannelRow {
                channel: offset as u16 + 1,
                address: fixture.start + offset as u16,
                name: channel.name.clone(),
                kind: channel.kind.id().to_string(),
                merge: fixture.merge_label_at(offset).to_string(),
                slope: fixture.slope_at(offset),
                value: bundle
                    .dmx
                    .get(fixture.start as usize - 1 + offset)
                    .copied()
                    .unwrap_or(0),
                edited: fixture
                    .programmer
                    .get(offset)
                    .copied()
                    .flatten()
                    .is_some(),
            })
            .collect()
    }

    fn fader_view(&self, bundle: &FrameBundle) -> (Vec<String>, Vec<u8>, Vec<bool>) {
        let mut labels = Vec::with_capacity(FADER_COUNT);
        let mut values = Vec::with_capacity(FADER_COUNT);
        let mut edits = Vec::with_capacity(FADER_COUNT);
        let selected = self
            .fixtures
            .iter()
            .position(|fixture| fixture.selected && fixture.is_patched());
        let first_channel = if self.channel_bank == 2 { 16 } else { 0 };
        for offset in 0..FADER_COUNT {
            match selected {
                Some(index) => {
                    let fixture = &self.fixtures[index];
                    let channel = first_channel + offset;
                    if channel < fixture.footprint() {
                        labels.push(format!("{:03}", fixture.start + channel as u16));
                        values.push(
                            bundle
                                .dmx
                                .get(fixture.start as usize - 1 + channel)
                                .copied()
                                .unwrap_or(0),
                        );
                        edits.push(
                            fixture
                                .programmer
                                .get(channel)
                                .copied()
                                .flatten()
                                .is_some(),
                        );
                    } else {
                        labels.push("---".to_string());
                        values.push(0);
                        edits.push(false);
                    }
                }
                None => {
                    labels.push("---".to_string());
                    values.push(0);
                    edits.push(false);
                }
            }
        }
        (labels, values, edits)
    }

    fn snapshot(&self, output: &OutputStatusCore, bundle: &FrameBundle) -> FrameSnapshot {
        let resolved = self.resolved_all();
        let fixtures = resolved
            .iter()
            .enumerate()
            .map(|(index, values)| {
                let fixture = &self.fixtures[index];
                let pick = |kind: ChannelKind| -> f64 {
                    fixture
                        .first_index(kind)
                        .and_then(|offset| values.get(offset).copied())
                        .map(|value| value as f64 / 255.0)
                        .unwrap_or(0.0)
                };
                let pan = fixture
                    .first_index(ChannelKind::Pan)
                    .and_then(|offset| values.get(offset).copied())
                    .map(|coarse| {
                        let fine = fixture
                            .first_index(ChannelKind::PanFine)
                            .and_then(|offset| values.get(offset).copied())
                            .unwrap_or(0);
                        ((coarse << 8) | fine) as f64 / u16::MAX as f64
                    })
                    .unwrap_or(0.0);
                let tilt = fixture
                    .first_index(ChannelKind::Tilt)
                    .and_then(|offset| values.get(offset).copied())
                    .map(|coarse| {
                        let fine = fixture
                            .first_index(ChannelKind::TiltFine)
                            .and_then(|offset| values.get(offset).copied())
                            .unwrap_or(0);
                        ((coarse << 8) | fine) as f64 / u16::MAX as f64
                    })
                    .unwrap_or(0.0);
                FixtureSnapshot {
                    slot: fixture.slot,
                    id: fixture.id.clone(),
                    label: fixture.label.clone(),
                    selected: fixture.selected,
                    patched: fixture.is_patched(),
                    pan,
                    tilt,
                    dimmer: pick(ChannelKind::Dimmer),
                    color: [
                        pick(ChannelKind::Red),
                        pick(ChannelKind::Green),
                        pick(ChannelKind::Blue),
                    ],
                }
            })
            .collect();

        let page = self.page_index();
        let (fader_labels, fader_values, fader_edits) = self.fader_view(bundle);
        let channel_values = {
            let mut list = vec![0u8; 32];
            if let Some(index) = self
                .fixtures
                .iter()
                .position(|fixture| fixture.selected && fixture.is_patched())
            {
                for offset in 0..32 {
                    list[offset] = bundle
                        .dmx
                        .get(self.fixtures[index].start as usize - 1 + offset)
                        .copied()
                        .unwrap_or(0);
                }
            }
            list
        };

        FrameSnapshot {
            frame_id: bundle.frame_id,
            fixtures,
            dmx: bundle.dmx.to_vec(),
            output: output.to_api(self.blackout, self.playing),
            page_count: self.page_count,
            active_page: self.active_page,
            channel_bank: self.channel_bank,
            active_group: self.active_group,
            encoder_mode: self.encoder_mode,
            master: self.master,
            playback_levels: self.levels[page].clone(),
            recorded_slots: self.recorded[page].clone(),
            playback_kinds: self.recorded[page]
                .iter()
                .zip(self.pages[page].iter())
                .map(|(recorded, slot)| {
                    if *recorded {
                        slot.kind.id()
                    } else {
                        "empty"
                    }
                })
                .map(str::to_string)
                .collect(),
            programmer_active: self
                .fixtures
                .iter()
                .any(|fixture| fixture.programmer.iter().any(Option::is_some)),
            channel_values,
            patches: self.patches(),
            channel_rows: self.channel_rows(bundle),
            record_mode: self.record_mode.id().to_string(),
            shapes: self
                .shapes
                .iter()
                .map(|shape| ShapeSnapshot {
                    id: shape.id,
                    kind: shape.kind.clone(),
                    params: shape.params.clone(),
                    playing: shape.playing,
                    targets: shape.targets.iter().map(|index| *index as u8 + 1).collect(),
                    owner: shape.owner.clone(),
                    selected: shape.id == self.selected_shape,
                })
                .collect(),
            selected_shape: Some(self.selected_shape),
            fader_labels,
            fader_values,
            fader_edits,
            timings: self.pages[page]
                .iter()
                .map(|slot| slot.timing.clone())
                .collect(),
            chases: self.pages[page]
                .iter()
                .enumerate()
                .filter_map(|(slot, store)| {
                    if store.kind != SlotKind::Chase || !self.recorded[page][slot] {
                        return None;
                    }
                    let runtime = self.chase_runtime[page][slot].as_ref();
                    Some(ChaseSnapshot {
                        slot: slot as u8 + 1,
                        steps: store.chase_steps.len() as u8,
                        current_step: runtime.map(|value| value.step as u8 + 1).unwrap_or(0),
                        playing: runtime.map(|value| value.active).unwrap_or(false)
                            && self.playing
                            && self.levels[page][slot] > 0,
                        waiting_link: runtime.map(|value| value.waiting_link).unwrap_or(false),
                        finished: runtime.map(|value| value.finished).unwrap_or(false),
                        timing: store.chase_timing.clone(),
                        options: store.chase_options.clone(),
                        step_timing: runtime
                            .and_then(|value| store.chase_steps.get(value.step))
                            .and_then(|step| step.timing.clone()),
                        connected: self.connected_chase == Some((page, slot)),
                        tempo: self.chase_tempo(page, slot),
                    })
                })
                .collect(),
            slot_shapes: self.pages[page]
                .iter()
                .enumerate()
                .flat_map(|(slot, store)| {
                    let shapes: &[SlotShapeState] = if store.kind == SlotKind::Chase {
                        let step_index = self.chase_runtime[page][slot]
                            .as_ref()
                            .map(|runtime| runtime.step)
                            .unwrap_or(0);
                        store
                            .chase_steps
                            .get(step_index)
                            .map(|step| step.shapes.as_slice())
                            .unwrap_or(&[])
                    } else if self.recorded[page][slot] {
                        &store.shapes
                    } else {
                        &[]
                    };
                    shapes
                        .iter()
                        .enumerate()
                        .map(move |(shape_index, shape)| SlotShapeSnapshot {
                            slot: slot as u8 + 1,
                            shape_index: shape_index as u8,
                            kind: shape.kind.clone(),
                            targets: shape
                                .targets
                                .iter()
                                .map(|index| *index as u8 + 1)
                                .collect(),
                            size_static: shape.size_static,
                            speed_static: shape.speed_static,
                        })
                        .collect::<Vec<_>>()
                })
                .collect(),
        }
    }

    pub fn patches(&self) -> Vec<PatchedFixture> {
        self.fixtures
            .iter()
            .map(|fixture| {
                let profile = fixture.profile();
                let footprint = profile
                    .as_ref()
                    .map(|prof| prof.footprint() as u16)
                    .unwrap_or(0);
                let channels = match &profile {
                    Some(profile) if fixture.is_patched() => profile
                        .channels
                        .iter()
                        .enumerate()
                        .map(|(offset, channel)| PatchChannel {
                            channel: offset as u16 + 1,
                            name: channel.name.clone(),
                            kind: channel.kind.id().to_string(),
                            merge: fixture.merge_label_at(offset).to_string(),
                            slope: fixture.slope_at(offset),
                        })
                        .collect(),
                    _ => Vec::new(),
                };
                PatchedFixture {
                    slot: fixture.slot,
                    label: fixture.label.clone(),
                    patched: fixture.is_patched(),
                    profile_id: fixture.profile_id.clone(),
                    profile_name: profile
                        .map(|prof| prof.name)
                        .unwrap_or_else(|| "Unpatched".to_string()),
                    footprint,
                    start: fixture.start,
                    end: if fixture.is_patched() {
                        fixture.start + footprint - 1
                    } else {
                        0
                    },
                    channels,
                }
            })
            .collect()
    }

    pub fn toggle_fixture(&mut self, slot: u8) -> Result<(), String> {
        let index = validate_slot(slot)?;
        if self.active_group > 0 {
            for fixture in &mut self.fixtures {
                fixture.selected = false;
            }
            self.active_group = 0;
        }
        self.fixtures[index].selected = !self.fixtures[index].selected;
        Ok(())
    }

    pub fn set_group(&mut self, group: u8) -> Result<(), String> {
        if group > 4 {
            return Err("INVALID_GROUP: group harus 0 sampai 4".to_string());
        }
        self.active_group = group;
        for fixture in &mut self.fixtures {
            fixture.selected = false;
        }
        if group > 0 {
            let start = (group as usize - 1) * 4;
            for fixture in &mut self.fixtures[start..start + 4] {
                fixture.selected = true;
            }
        }
        Ok(())
    }

    pub fn set_page(&mut self, page: u8) -> Result<(), String> {
        if page == 0 || page as usize > self.page_limit() {
            return Err(format!(
                "INVALID_PAGE: page harus 1 sampai {}",
                self.page_count
            ));
        }
        self.active_page = page;
        let revision = self.revisions.iter().copied().max().unwrap_or(0) + 1;
        self.revisions[page as usize - 1] = revision;
        Ok(())
    }

    pub fn set_bank(&mut self, bank: u8) -> Result<(), String> {
        if bank == 0 || bank > 2 {
            return Err("INVALID_BANK: bank harus 1 atau 2".to_string());
        }
        self.channel_bank = bank;
        Ok(())
    }

    pub fn set_record_mode(&mut self, mode: RecordMode) {
        self.record_mode = mode;
    }

    pub fn set_master(&mut self, value: u16) {
        self.master = value;
    }

    pub fn apply_patch(&mut self, slot: u8, profile_id: &str, start: u16) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let profile = find_profile(profile_id)
            .ok_or_else(|| format!("INVALID_PROFILE: profil {profile_id} tidak dikenal"))?;
        let footprint = profile.footprint() as u16;
        if start == 0 || start > MAX_DMX_CHANNELS || start + footprint - 1 > MAX_DMX_CHANNELS {
            return Err(format!(
                "INVALID_PATCH: {start}+{footprint}-1 melewati channel 256"
            ));
        }
        for (other, fixture) in self.fixtures.iter().enumerate() {
            if other == index || !fixture.is_patched() {
                continue;
            }
            let end = fixture.start + fixture.footprint() as u16 - 1;
            if start <= end && fixture.start <= start + footprint - 1 {
                return Err(format!(
                    "INVALID_PATCH: bertabrakan dengan unit {} pada {}-{}",
                    fixture.slot, fixture.start, end
                ));
            }
        }
        let fixture = &mut self.fixtures[index];
        let previous_values = fixture.values.clone();
        let mut values = vec![0u16; profile.footprint()];
        for (offset, channel) in profile.channels.iter().enumerate() {
            values[offset] = match channel.kind {
                ChannelKind::Dimmer | ChannelKind::Red | ChannelKind::Green | ChannelKind::Blue
                    if previous_values
                        .get(offset)
                        .copied()
                        .unwrap_or(0)
                        > 0 =>
                {
                    previous_values[offset]
                }
                ChannelKind::Shutter => 255,
                ChannelKind::Pan | ChannelKind::Tilt => 128,
                ChannelKind::ColorWheel => 0,
                _ => 0,
            };
        }
        fixture.profile_id = profile.id.clone();
        fixture.start = start;
        fixture.values = values.clone();
        fixture.programmer = vec![None; values.len()];
        fixture.merge_modes = vec![MERGE_AUTO; values.len()];
        fixture.slopes = vec![SLOPE_LINEAR; values.len()];
        for page in 0..PAGE_CAPACITY {
            for slot_state in &mut self.pages[page] {
                slot_state.lengths[index] = values.len() as u16;
                for channel in values.len()..MAX_CHANNELS_PER_FIXTURE {
                    slot_state.mask[index][channel] = false;
                }
                for step in &mut slot_state.chase_steps {
                    step.cue.lengths[index] = values.len() as u16;
                    for channel in values.len()..MAX_CHANNELS_PER_FIXTURE {
                        step.cue.mask[index][channel] = false;
                    }
                }
            }
        }
        Ok(())
    }

    pub fn clear_patch(&mut self, slot: u8) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let fixture = &mut self.fixtures[index];
        fixture.profile_id.clear();
        fixture.start = 0;
        fixture.values.clear();
        fixture.programmer.clear();
        fixture.merge_modes.clear();
        fixture.slopes.clear();
        fixture.selected = false;
        Ok(())
    }

    fn channel_override_target(
        &mut self,
        slot: u8,
        channel: u16,
    ) -> Result<(usize, usize), String> {
        let index = validate_slot(slot)?;
        let fixture = &self.fixtures[index];
        if !fixture.is_patched() {
            return Err(format!("INVALID_PATCH: unit {slot} belum terpatch"));
        }
        if channel == 0 || channel as usize > fixture.footprint() {
            return Err(format!(
                "INVALID_CHANNEL: channel {channel} di luar rentang 1..={}",
                fixture.footprint()
            ));
        }
        Ok((index, channel as usize - 1))
    }

    pub fn set_channel_merge_mode(
        &mut self,
        slot: u8,
        channel: u16,
        mode: u8,
    ) -> Result<(), String> {
        if mode > MERGE_LTP {
            return Err("INVALID_MERGE_MODE: mode harus 0 (auto), 1 (HTP), atau 2 (LTP)".to_string());
        }
        let (index, offset) = self.channel_override_target(slot, channel)?;
        if offset >= self.fixtures[index].merge_modes.len() {
            self.fixtures[index].merge_modes = vec![MERGE_AUTO; self.fixtures[index].footprint()];
        }
        self.fixtures[index].merge_modes[offset] = mode;
        Ok(())
    }

    pub fn set_channel_slope(&mut self, slot: u8, channel: u16, slope: u8) -> Result<(), String> {
        if slope > SLOPE_SMOOTH {
            return Err("INVALID_SLOPE: slope harus 0 sampai 3".to_string());
        }
        let (index, offset) = self.channel_override_target(slot, channel)?;
        if offset >= self.fixtures[index].slopes.len() {
            self.fixtures[index].slopes = vec![SLOPE_LINEAR; self.fixtures[index].footprint()];
        }
        self.fixtures[index].slopes[offset] = slope;
        Ok(())
    }

    pub fn set_named_fader(&mut self, attribute: &str, value: u16) -> Result<(), String> {
        let normalized = attribute.to_ascii_lowercase().replace(['_', '-'], "");
        if normalized == "master" {
            self.master = value;
            return Ok(());
        }
        let indices = self.target_indices();
        match normalized.as_str() {
            "pan" | "pancoarse" => {
                for index in indices {
                    let next = (value.min(255)) << 8 | (self.combined_16(index, ChannelKind::Pan, ChannelKind::PanFine) & 0x00ff);
                    self.set_combined_16(index, ChannelKind::Pan, ChannelKind::PanFine, next);
                }
                return Ok(());
            }
            "panfine" => {
                for index in indices {
                    let coarse = self.combined_16(index, ChannelKind::Pan, ChannelKind::PanFine) & 0xff00;
                    self.set_combined_16(index, ChannelKind::Pan, ChannelKind::PanFine, coarse | value.min(255));
                }
                return Ok(());
            }
            "tilt" | "tiltcoarse" => {
                for index in indices {
                    let next = (value.min(255)) << 8 | (self.combined_16(index, ChannelKind::Tilt, ChannelKind::TiltFine) & 0x00ff);
                    self.set_combined_16(index, ChannelKind::Tilt, ChannelKind::TiltFine, next);
                }
                return Ok(());
            }
            "tiltfine" => {
                for index in indices {
                    let coarse = self.combined_16(index, ChannelKind::Tilt, ChannelKind::TiltFine) & 0xff00;
                    self.set_combined_16(index, ChannelKind::Tilt, ChannelKind::TiltFine, coarse | value.min(255));
                }
                return Ok(());
            }
            _ => {}
        }
        let kind = ChannelKind::parse(&normalized)
            .ok_or_else(|| format!("INVALID_ATTRIBUTE: atribut {attribute} tidak dikenal"))?;
        for index in indices {
            if let Some(offset) = self.fixtures[index].first_index(kind) {
                self.set_programmer_channel(index, offset, value);
            } else if matches!(kind, ChannelKind::Dimmer) {
                if let Some(offset) = self.fixtures[index].first_index(ChannelKind::Red) {
                    self.set_programmer_channel(index, offset, value);
                }
            }
        }
        Ok(())
    }

    pub fn set_channel_fader(&mut self, channel: u16, value: u16) -> Result<(), String> {
        if channel == 0 || channel as usize > MAX_CHANNELS_PER_FIXTURE {
            return Err(format!(
                "INVALID_CHANNEL: channel {channel} di luar rentang 1..32"
            ));
        }
        let index = self
            .selected_indices()
            .into_iter()
            .find(|index| self.fixtures[*index].is_patched())
            .ok_or_else(|| {
                "INVALID_CHANNEL: pilih fixture terpatch sebelum mengatur fader channel".to_string()
            })?;
        let offset = channel as usize - 1;
        if offset >= self.fixtures[index].footprint() {
            return Err(format!(
                "INVALID_CHANNEL: channel {channel} di luar footprint fixture yang dipilih"
            ));
        }
        self.set_programmer_channel(index, offset, value);
        Ok(())
    }

    pub fn set_fader_attribute(&mut self, attribute: &str, value: u16) -> Result<(), String> {
        let normalized: String = attribute
            .chars()
            .filter(|character| !matches!(character, '.' | '_' | '-'))
            .collect::<String>()
            .to_ascii_lowercase();
        let channel_digits = normalized
            .strip_prefix("channel")
            .or_else(|| normalized.strip_prefix("ch"));
        if let Some(digits) = channel_digits {
            if !digits.is_empty() {
                let channel = digits.parse::<u16>().map_err(|_| {
                    format!("INVALID_CHANNEL: atribut {attribute} bukan channel valid")
                })?;
                return self.set_channel_fader(channel, value);
            }
        }
        if let Some(rest) = normalized.strip_prefix("playback") {
            let mut parts = rest.splitn(2, '.');
            let page = parts.next().unwrap_or("");
            let slot = parts.next().unwrap_or("");
            if !page.is_empty() && !slot.is_empty() {
                // Format playback.<page>.<slot> dipakai UI untuk fader playback.
                return Err(format!(
                    "INVALID_ATTRIBUTE: gunakan set_playback untuk {page}.{slot}"
                ));
            }
        }
        self.set_named_fader(attribute, value)
    }

    pub fn encoder_tick(
        &mut self,
        axis: &str,
        delta: i32,
        mode: EncoderMode,
    ) -> Result<(), String> {
        let normalized = axis.to_ascii_lowercase();
        if normalized != "a" && normalized != "b" {
            return Err("INVALID_ENCODER_AXIS: axis harus a atau b".to_string());
        }
        self.encoder_mode = mode;
        if delta == 0 {
            return Ok(());
        }
        let step = encoder_step(mode);
        let (coarse, fine) = if normalized == "a" {
            (ChannelKind::Pan, ChannelKind::PanFine)
        } else {
            (ChannelKind::Tilt, ChannelKind::TiltFine)
        };
        let indices = self.target_indices();
        for index in indices {
            let current = i64::from(self.combined_16(index, coarse, fine));
            let next = (current + i64::from(delta) * step).clamp(0, i64::from(u16::MAX));
            self.set_combined_16(index, coarse, fine, next as u16);
        }
        Ok(())
    }

    pub fn select_shape(&mut self, id: u8) -> Result<(), String> {
        validate_shape_id(&self.shapes, id)?;
        self.selected_shape = id;
        Ok(())
    }

    pub fn apply_shape(&mut self, kind: &str, params: ShapeParams) -> Result<(), String> {
        let id = self.selected_shape;
        self.apply_shape_to(id, kind, params)
    }

    pub fn apply_shape_to(&mut self, id: u8, kind: &str, params: ShapeParams) -> Result<(), String> {
        validate_shape_kind(kind)?;
        let params = validate_shape_params(&params)?;
        let targets = self.shape_targets();
        let shape = self.shape_mut(id)?;
        if shape.kind != kind {
            shape.phase_ms = 0;
        }
        shape.kind = kind.to_string();
        shape.params = params;
        shape.targets = targets;
        Ok(())
    }

    pub fn add_shape(&mut self, kind: &str, params: ShapeParams) -> Result<u8, String> {
        if self.shapes.len() >= MAX_SHAPES {
            return Err(format!("INVALID_SHAPE: maksimal {MAX_SHAPES} shape bersamaan"));
        }
        validate_shape_kind(kind)?;
        let params = validate_shape_params(&params)?;
        let next_id = (1..=MAX_SHAPES as u8)
            .find(|id| !self.shapes.iter().any(|shape| shape.id == *id))
            .ok_or_else(|| "INVALID_SHAPE: tidak ada id shape kosong".to_string())?;
        let mut shape = ShapeState::new(next_id, kind, params);
        shape.targets = self.shape_targets();
        self.shapes.push(shape);
        self.shapes.sort_by_key(|shape| shape.id);
        self.selected_shape = next_id;
        Ok(next_id)
    }

    pub fn delete_shape(&mut self, id: u8) -> Result<(), String> {
        let index = validate_shape_id(&self.shapes, id)?;
        self.shapes.remove(index);
        if self.selected_shape == id {
            self.selected_shape = self.shapes.first().map(|shape| shape.id).unwrap_or(0);
        }
        Ok(())
    }

    pub fn shape_play(&mut self, active: bool) -> Result<(), String> {
        let id = self.selected_shape;
        let targets = self.shape_targets();
        let index = validate_shape_id(&self.shapes, id)?;
        let shape = &mut self.shapes[index];
        if active && !shape.playing {
            shape.phase_ms = 0;
            shape.targets = targets;
        }
        shape.playing = active;
        Ok(())
    }

    pub fn shape_play_id(&mut self, id: u8, active: bool) -> Result<(), String> {
        let index = validate_shape_id(&self.shapes, id)?;
        let targets = self.shape_targets();
        let shape = &mut self.shapes[index];
        if active && !shape.playing {
            shape.phase_ms = 0;
            shape.targets = targets;
        }
        shape.playing = active;
        Ok(())
    }

    pub fn set_blackout(&mut self, active: bool) {
        if active && !self.blackout {
            let resolved = self.resolved_all();
            let mut latched = vec![0u16; FIXTURE_COUNT * MAX_CHANNELS_PER_FIXTURE];
            for (index, values) in resolved.iter().enumerate() {
                for (channel, value) in values.iter().enumerate() {
                    latched[index * MAX_CHANNELS_PER_FIXTURE + channel] = *value;
                }
            }
            self.latch = Some(latched);
        }
        if !active {
            self.latch = None;
        }
        self.blackout = active;
    }

    pub fn set_playing(&mut self, active: bool) {
        self.playing = active;
        if !active {
            for page in &mut self.levels {
                for level in page {
                    *level = 0;
                }
            }
            for row in &mut self.chase_runtime {
                for runtime in row {
                    *runtime = None;
                }
            }
            self.connected_chase = None;
        }
    }

    fn sync_playback_runtime(&mut self, page: usize, slot: usize) {
        self.sync_scene_fade(page, slot);
        if self.pages[page][slot].kind == SlotKind::Chase {
            if self.levels[page][slot] > 0 && self.recorded[page][slot] {
                if self.chase_runtime[page][slot].is_none() {
                    self.chase_runtime[page][slot] = Some(self.start_chase_runtime(page, slot));
                }
            } else if self.levels[page][slot] == 0 {
                self.chase_runtime[page][slot] = None;
            }
        }
        if self.pages[page][slot].kind == SlotKind::Chase
            && self.recorded[page][slot]
            && self.levels[page][slot] > 0
        {
            self.connected_chase = Some((page, slot));
        } else if self.connected_chase == Some((page, slot)) && self.levels[page][slot] == 0 {
            self.connected_chase = None;
        }
    }

    pub fn set_playback(&mut self, slot: u8, value: u16) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        if value > 0 && !self.recorded[page][index] {
            return Err(format!("EMPTY_SLOT: slot {} belum direkam", index + 1));
        }
        self.flash_saved_levels.remove(&(page, index));
        self.levels[page][index] = value;
        if value > 0 {
            self.playing = true;
            let revision = self.revisions.iter().copied().max().unwrap_or(0) + 1;
            self.revisions[page] = revision;
        }
        self.sync_playback_runtime(page, index);
        Ok(())
    }

    pub fn set_flash(&mut self, slot: u8, active: bool) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        if !self.recorded[page][index] {
            return Err(format!("EMPTY_SLOT: slot {} belum direkam", index + 1));
        }
        if active {
            self.flash_saved_levels
                .entry((page, index))
                .or_insert(self.levels[page][index]);
            self.levels[page][index] = u16::MAX;
            self.playing = true;
            let revision = self.revisions.iter().copied().max().unwrap_or(0) + 1;
            self.revisions[page] = revision;
        } else {
            let restored = self
                .flash_saved_levels
                .remove(&(page, index))
                .unwrap_or(0);
            self.levels[page][index] = restored;
        }
        self.sync_playback_runtime(page, index);
        Ok(())
    }

    pub fn toggle_playback(&mut self, slot: u8) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        self.flash_saved_levels.remove(&(page, index));
        if self.levels[page][index] > 0 {
            self.levels[page][index] = 0;
        } else {
            if !self.recorded[page][index] {
                return Err(format!("EMPTY_SLOT: slot {} belum direkam", index + 1));
            }
            self.levels[page][index] = u16::MAX;
            self.playing = true;
            let revision = self.revisions.iter().copied().max().unwrap_or(0) + 1;
            self.revisions[page] = revision;
        }
        self.sync_playback_runtime(page, index);
        Ok(())
    }

    pub fn toggle_blackout(&mut self) {
        let next = !self.blackout;
        self.set_blackout(next);
    }

    pub fn set_scene_timing(&mut self, slot: u8, timing: SceneTiming) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        let timing = validate_scene_timing(&timing)?;
        self.pages[page][index].timing = timing;
        self.sync_scene_fade(page, index);
        Ok(())
    }

    pub fn set_chase_timing(
        &mut self,
        slot: u8,
        timing: ChaseTiming,
        options: ChaseOptions,
    ) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        let timing = validate_chase_timing(&timing)?;
        let options = validate_chase_options(&options)?;
        let store = &mut self.pages[page][index];
        if store.kind != SlotKind::Chase {
            return Err(format!("INVALID_CHASE: slot {slot} bukan chase"));
        }
        store.chase_timing = timing;
        store.chase_options = options;
        self.chase_runtime[page][index] = None;
        Ok(())
    }

    fn chase_step_index(
        &self,
        page: usize,
        slot: usize,
        step: u8,
    ) -> Result<usize, String> {
        let store = &self.pages[page][slot];
        if store.kind != SlotKind::Chase || !self.recorded[page][slot] {
            return Err(format!("INVALID_CHASE: slot {} bukan chase yang direkam", slot + 1));
        }
        if step == 0 || step as usize > store.chase_steps.len() {
            return Err(format!(
                "INVALID_CHASE_STEP: step {step} di luar rentang 1..{}",
                store.chase_steps.len()
            ));
        }
        Ok(step as usize - 1)
    }

    pub fn set_chase_step_timing(
        &mut self,
        slot: u8,
        step: u8,
        timing: Option<ChaseTiming>,
    ) -> Result<(), String> {
        let slot_index = validate_slot(slot)?;
        let page = self.page_index();
        let step_index = self.chase_step_index(page, slot_index, step)?;
        let timing = timing
            .as_ref()
            .map(validate_chase_timing)
            .transpose()?;
        self.pages[page][slot_index].chase_steps[step_index].timing = timing;
        self.chase_runtime[page][slot_index] = None;
        Ok(())
    }

    fn chase_tempo(&self, page: usize, slot: usize) -> f64 {
        self.chase_tempos.get(&(page, slot)).copied().unwrap_or(1.0)
    }

    fn require_recorded_chase(&self, page: usize, slot: usize) -> Result<(), String> {
        let store = &self.pages[page][slot];
        if store.kind != SlotKind::Chase || !self.recorded[page][slot] || store.chase_steps.is_empty() {
            return Err(format!(
                "INVALID_CHASE: slot {} bukan chase yang direkam",
                slot + 1
            ));
        }
        Ok(())
    }

    fn drop_chase_connection(&mut self, page: usize, slot: usize) {
        if self.connected_chase == Some((page, slot)) {
            self.connected_chase = None;
        }
        self.chase_tempos.remove(&(page, slot));
    }

    /// Hubungkan chase yang sedang berjalan ke kontrol playback (manual 8.3).
    /// Chase yang baru dijalankan otomatis terhubung lewat sync_playback_runtime.
    pub fn connect_chase(&mut self, slot: u8) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        self.require_recorded_chase(page, index)?;
        if self.levels[page][index] == 0 {
            return Err(format!(
                "CHASE_NOT_RUNNING: jalankan chase slot {slot} sebelum menghubungkannya"
            ));
        }
        self.connected_chase = Some((page, index));
        Ok(())
    }

    /// Atur tempo hidup chase (manual 8.3 dan 8.4). Tempo 1.0 berarti waktu
    /// tersimpan; nilai lain hanya berlaku selama sesi sampai SaveSpeed.
    pub fn set_chase_tempo(&mut self, slot: u8, tempo: f64) -> Result<(), String> {
        if !tempo.is_finite() || !(CHASE_TEMPO_MIN..=CHASE_TEMPO_MAX).contains(&tempo) {
            return Err(format!(
                "INVALID_TEMPO: tempo harus {CHASE_TEMPO_MIN} sampai {CHASE_TEMPO_MAX}"
            ));
        }
        let index = validate_slot(slot)?;
        let page = self.page_index();
        self.require_recorded_chase(page, index)?;
        self.chase_tempos.insert((page, index), tempo);
        Ok(())
    }

    /// Simpan tempo hidup saat ini ke waktu global chase (manual 8.4 langkah
    /// SaveSpeed). Waktu per step yang kompleks tidak diubah.
    pub fn save_chase_speed(&mut self, slot: u8) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        self.require_recorded_chase(page, index)?;
        let tempo = self.chase_tempo(page, index);
        if (tempo - 1.0).abs() > f64::EPSILON {
            let bake = |value: u32| -> u32 {
                ((value as f64 / tempo).round().clamp(0.0, MAX_TIMING_MS as f64)) as u32
            };
            let timing = &mut self.pages[page][index].chase_timing;
            timing.hw_ms = bake(timing.hw_ms);
            timing.hf_ms = bake(timing.hf_ms);
            timing.lw_ms = bake(timing.lw_ms);
            timing.lf_ms = bake(timing.lf_ms);
        }
        self.chase_tempos.remove(&(page, index));
        Ok(())
    }

    pub fn merge_chase_step(&mut self, slot: u8, step: u8) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        let step_index = self.chase_step_index(page, index, step)?;
        let captured = self.capture_slot();
        let captured_shapes = captured.shapes.clone();
        let step_state = &mut self.pages[page][index].chase_steps[step_index];
        for shape in captured_shapes {
            let signature = shape.signature();
            if let Some(existing) = step_state
                .shapes
                .iter_mut()
                .find(|existing| existing.signature() == signature)
            {
                existing.kind = shape.kind;
                existing.params = shape.params;
                existing.targets = shape.targets;
            } else if step_state.shapes.len() < MAX_SHAPES {
                step_state.shapes.push(shape);
            }
        }
        for fixture in 0..FIXTURE_COUNT {
            for channel in 0..MAX_CHANNELS_PER_FIXTURE {
                if captured.mask[fixture][channel] {
                    step_state.cue.fixtures[fixture][channel] = captured.fixtures[fixture][channel];
                    step_state.cue.mask[fixture][channel] = true;
                }
            }
            if captured.lengths[fixture] > 0 {
                step_state.cue.lengths[fixture] = captured.lengths[fixture];
            }
        }
        self.chase_runtime[page][index] = None;
        Ok(())
    }

    pub fn off_selected_fixtures(&mut self) -> Result<(), String> {
        if !self.fixtures.iter().any(|fixture| fixture.selected) {
            return Err("OFF: tidak ada fixture terpilih".to_string());
        }
        for fixture in &mut self.fixtures {
            if fixture.selected {
                for value in &mut fixture.programmer {
                    *value = None;
                }
            }
        }
        Ok(())
    }

    pub fn off_channel(&mut self, channel: u16) -> Result<(), String> {
        if !(1..=32).contains(&channel) {
            return Err("INVALID_CHANNEL: channel harus 1 sampai 32".to_string());
        }
        if !self.fixtures.iter().any(|fixture| fixture.selected) {
            return Err("OFF: tidak ada fixture terpilih".to_string());
        }
        let offset = (channel - 1) as usize;
        for fixture in &mut self.fixtures {
            if fixture.selected && offset < fixture.programmer.len() {
                fixture.programmer[offset] = None;
            }
        }
        Ok(())
    }

    pub fn wipe_playback(&mut self) {
        for page in 0..PAGE_CAPACITY {
            for slot in 0..SLOT_COUNT {
                self.pages[page][slot] = SlotState::blank();
                self.recorded[page][slot] = false;
                self.levels[page][slot] = 0;
                self.scene_fades[page][slot] = SceneFadeState::default();
                self.chase_runtime[page][slot] = None;
            }
        }
        self.slot_shape_phase.clear();
        self.flash_saved_levels.clear();
        self.connected_chase = None;
        self.chase_tempos.clear();
        for fixture in &mut self.fixtures {
            for value in &mut fixture.programmer {
                *value = None;
            }
            fixture.selected = false;
        }
        self.active_group = 0;
    }

    pub fn wipe_all(&mut self) {
        *self = Self::new();
    }

    pub fn set_slot_shape_playback(
        &mut self,
        slot: u8,
        shape_index: u8,
        size_static: bool,
        speed_static: bool,
    ) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        if !self.recorded[page][index] {
            return Err(format!("EMPTY_SLOT: slot {slot} belum direkam"));
        }
        let store = &mut self.pages[page][index];
        let shapes: &mut [SlotShapeState] = if store.kind == SlotKind::Chase {
            let step_index = self.chase_runtime[page][index]
                .as_ref()
                .map(|runtime| runtime.step)
                .unwrap_or(0);
            let Some(step) = store.chase_steps.get_mut(step_index) else {
                return Err("INVALID_CHASE: chase belum memiliki step".to_string());
            };
            &mut step.shapes
        } else {
            &mut store.shapes
        };
        let Some(shape) = shapes.get_mut(shape_index as usize) else {
            return Err(format!(
                "INVALID_SHAPE_INDEX: shape {} tidak ada pada slot {slot}",
                shape_index + 1
            ));
        };
        shape.size_static = size_static;
        shape.speed_static = speed_static;
        Ok(())
    }

    pub fn record_chase_step(&mut self, slot: u8) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        if self.recorded[page][index] && self.pages[page][index].kind == SlotKind::Scene {
            return Err(format!(
                "INVALID_PLAYBACK_SLOT: slot {slot} sudah berisi scene, hapus dulu sebelum merekam chase"
            ));
        }
        if self.pages[page][index].kind == SlotKind::Chase
            && self.pages[page][index].chase_steps.len() >= MAX_CHASE_STEPS
        {
            return Err(format!("INVALID_CHASE: maksimal {MAX_CHASE_STEPS} step per chase"));
        }
        let mut cue = self.capture_slot();
        let step_shapes = std::mem::take(&mut cue.shapes);
        let store = &mut self.pages[page][index];
        if store.kind != SlotKind::Chase {
            store.kind = SlotKind::Chase;
            store.chase_steps.clear();
            store.chase_timing = ChaseTiming::default();
            store.chase_options = ChaseOptions::default();
        }
        store.chase_steps.push(ChaseStepState {
            cue,
            timing: None,
            shapes: step_shapes,
        });
        self.recorded[page][index] = true;
        self.chase_runtime[page][index] = None;
        Ok(())
    }

    pub fn set_chase_step(&mut self, slot: u8, step: u8, insert: bool) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        if self.pages[page][index].kind != SlotKind::Chase || !self.recorded[page][index] {
            return Err(format!("INVALID_CHASE: slot {slot} bukan chase yang direkam"));
        }
        if step == 0 {
            return Err("INVALID_CHASE_STEP: step harus mulai dari 1".to_string());
        }
        let step_index = step as usize - 1;
        let len = self.pages[page][index].chase_steps.len();
        if insert {
            if step_index > len {
                return Err(format!("INVALID_CHASE_STEP: step {step} di luar rentang sisip 1..{}", len + 1));
            }
            if len >= MAX_CHASE_STEPS {
                return Err(format!("INVALID_CHASE: maksimal {MAX_CHASE_STEPS} step per chase"));
            }
            let mut cue = self.capture_slot();
            let step_shapes = std::mem::take(&mut cue.shapes);
            self.pages[page][index].chase_steps.insert(
                step_index,
                ChaseStepState {
                    cue,
                    timing: None,
                    shapes: step_shapes,
                },
            );
        } else {
            if step_index >= len {
                return Err(format!("INVALID_CHASE_STEP: step {step} di luar rentang 1..{len}"));
            }
            let mut cue = self.capture_slot();
            let step_shapes = std::mem::take(&mut cue.shapes);
            let step = &mut self.pages[page][index].chase_steps[step_index];
            step.cue = cue;
            step.shapes = step_shapes;
        }
        self.chase_runtime[page][index] = None;
        Ok(())
    }

    pub fn include_chase_step(&mut self, slot: u8, step: u8) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        let step_index = self.chase_step_index(page, index, step)?;
        let cue = self.pages[page][index].chase_steps[step_index].cue.clone();
        let step_shapes = self.pages[page][index].chase_steps[step_index].shapes.clone();
        for (fixture_index, fixture) in self.fixtures.iter_mut().enumerate() {
            for channel in 0..fixture.programmer.len() {
                if cue.masked(fixture_index, channel) {
                    fixture.programmer[channel] = Some(cue.value(fixture_index, channel));
                }
            }
        }
        self.load_slot_shapes_live(&step_shapes);
        Ok(())
    }

    pub fn delete_chase_step(&mut self, slot: u8, step: u8) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        let step_index = self.chase_step_index(page, index, step)?;
        self.pages[page][index].chase_steps.remove(step_index);
        if self.pages[page][index].chase_steps.is_empty() {
            self.pages[page][index] = SlotState::blank();
            self.recorded[page][index] = false;
            self.levels[page][index] = 0;
            self.drop_chase_connection(page, index);
        }
        self.chase_runtime[page][index] = None;
        Ok(())
    }

    pub fn clear_chase(&mut self, slot: u8) -> Result<(), String> {
        let index = validate_slot(slot)?;
        let page = self.page_index();
        self.pages[page][index] = SlotState::blank();
        self.recorded[page][index] = false;
        self.levels[page][index] = 0;
        self.scene_fades[page][index] = SceneFadeState::default();
        self.chase_runtime[page][index] = None;
        self.drop_chase_connection(page, index);
        Ok(())
    }

    fn load_slot_shapes_live(&mut self, shapes: &[SlotShapeState]) {
        for shape in shapes {
            if let Some(existing) = self
                .shapes
                .iter_mut()
                .find(|existing| existing.kind == shape.kind && existing.targets == shape.targets)
            {
                existing.params = shape.params.clone();
                existing.playing = true;
                continue;
            }
            if self.shapes.len() >= MAX_SHAPES {
                continue;
            }
            let next_id = (1..=MAX_SHAPES as u8)
                .find(|id| !self.shapes.iter().any(|existing| existing.id == *id))
                .unwrap_or(1);
            let mut state = ShapeState::new(next_id, &shape.kind, shape.params.clone());
            state.playing = true;
            state.targets = shape.targets.clone();
            self.shapes.push(state);
            self.shapes.sort_by_key(|existing| existing.id);
        }
    }

    fn capture_slot(&self) -> SlotState {
        let mut slot = SlotState::blank();
        let resolved = self.resolved_all();
        for (index, fixture) in self.fixtures.iter().enumerate() {
            if !fixture.is_patched() {
                continue;
            }
            let footprint = fixture.footprint();
            slot.lengths[index] = footprint as u16;
            let record_all = self.record_mode == RecordMode::Fixture
                && fixture.programmer.iter().any(Option::is_some);
            for channel in 0..footprint {
                let touched = fixture.programmer[channel].is_some();
                let include = record_all || touched;
                if include {
                    slot.fixtures[index][channel] =
                        resolved[index].get(channel).copied().unwrap_or(0);
                    slot.mask[index][channel] = true;
                }
            }
        }
        slot.shapes = self
            .shapes
            .iter()
            .filter(|shape| shape.playing)
            .map(|shape| SlotShapeState {
                kind: shape.kind.clone(),
                params: shape.params.clone(),
                targets: shape.targets.clone(),
                size_static: false,
                speed_static: false,
            })
            .take(MAX_SHAPES)
            .collect();
        slot
    }

    fn merge_slot(&mut self, page: usize, target: usize, replace: bool) {
        if replace {
            self.pages[page][target] = self.capture_slot();
            self.recorded[page][target] = true;
            return;
        }
        let captured = self.capture_slot();
        let captured_shapes = captured.shapes.clone();
        let slot = &mut self.pages[page][target];
        for shape in captured_shapes {
            let signature = shape.signature();
            if let Some(existing) = slot
                .shapes
                .iter_mut()
                .find(|existing| existing.signature() == signature)
            {
                existing.kind = shape.kind;
                existing.params = shape.params;
                existing.targets = shape.targets;
            } else if slot.shapes.len() < MAX_SHAPES {
                slot.shapes.push(shape);
            }
        }
        for fixture in 0..FIXTURE_COUNT {
            for channel in 0..MAX_CHANNELS_PER_FIXTURE {
                if captured.mask[fixture][channel] {
                    slot.fixtures[fixture][channel] = captured.fixtures[fixture][channel];
                    slot.mask[fixture][channel] = true;
                }
            }
            if captured.lengths[fixture] > 0 {
                slot.lengths[fixture] = captured.lengths[fixture];
            }
        }
        self.recorded[page][target] = true;
    }

    pub fn console_action(
        &mut self,
        action: &str,
        slot: Option<u8>,
        source: Option<u8>,
    ) -> Result<(), String> {
        self.console_action_with_mode(action, slot, source, None)
    }

    pub fn console_action_with_mode(
        &mut self,
        action: &str,
        slot: Option<u8>,
        source: Option<u8>,
        merge_mode: Option<&str>,
    ) -> Result<(), String> {
        if let Some(slot) = slot {
            validate_slot(slot)?;
        }
        if let Some(source) = source {
            validate_slot(source)?;
        }
        let action = action.trim().to_ascii_lowercase();
        if matches!(action.as_str(), "record" | "merge" | "replace" | "merge_scene") {
            if let Some(slot) = slot {
                let target = validate_slot(slot)?;
                let page = self.page_index();
                if self.pages[page][target].kind == SlotKind::Chase {
                    return Err(format!(
                        "INVALID_PLAYBACK_SLOT: slot {slot} berisi chase, gunakan record chase step"
                    ));
                }
            }
        }
        match action.as_str() {
            "clear" => {
                for fixture in &mut self.fixtures {
                    for value in &mut fixture.programmer {
                        *value = None;
                    }
                    fixture.selected = false;
                }
                self.active_group = 0;
            }
            "record" => {
                let target = require_slot(slot, &action)?;
                let page = self.page_index();
                self.merge_slot(page, target, true);
            }
            "merge" => {
                let target = require_slot(slot, &action)?;
                let page = self.page_index();
                self.merge_slot(page, target, false);
            }
            "replace" => {
                let target = require_slot(slot, &action)?;
                let page = self.page_index();
                self.merge_slot(page, target, true);
            }
            "include" => {
                let target = require_slot(slot, &action)?;
                let page = self.page_index();
                if !self.recorded[page][target] {
                    return Err(format!("EMPTY_SLOT: slot {} belum direkam", target + 1));
                }
                let (stored, stored_shapes) = {
                    let slot_state = &self.pages[page][target];
                    if slot_state.kind == SlotKind::Chase {
                        let step_index = self.chase_runtime[page][target]
                            .as_ref()
                            .map(|runtime| runtime.step)
                            .unwrap_or(0);
                        let step = slot_state.chase_steps.get(step_index);
                        (
                            step.map(|step| step.cue.clone())
                                .unwrap_or_else(|| slot_state.clone()),
                            step.map(|step| step.shapes.clone()).unwrap_or_default(),
                        )
                    } else {
                        (slot_state.clone(), slot_state.shapes.clone())
                    }
                };
                for (index, fixture) in self.fixtures.iter_mut().enumerate() {
                    for channel in 0..fixture.programmer.len() {
                        if stored.masked(index, channel) {
                            fixture.programmer[channel] = Some(stored.value(index, channel));
                        }
                    }
                }
                self.load_slot_shapes_live(&stored_shapes);
            }
            "copy" | "move" => {
                let target = require_slot(slot, &action)?;
                let from = source.ok_or_else(|| {
                    "INVALID_SOURCE: source wajib diisi untuk copy dan move".to_string()
                })?;
                let from = validate_slot(from)?;
                let page = self.page_index();
                if action == "move" && from == target {
                    return Ok(());
                }
                if !self.recorded[page][from] {
                    return Err(format!("EMPTY_SLOT: slot {} belum direkam", from + 1));
                }
                self.pages[page][target] = self.pages[page][from].clone();
                self.recorded[page][target] = true;
                self.chase_runtime[page][target] = None;
                self.scene_fades[page][target] = SceneFadeState::default();
                if action == "move" {
                    self.pages[page][from] = SlotState::blank();
                    self.recorded[page][from] = false;
                    self.levels[page][from] = 0;
                    self.chase_runtime[page][from] = None;
                    self.scene_fades[page][from] = SceneFadeState::default();
                }
            }
            "delete" => {
                let target = require_slot(slot, &action)?;
                let page = self.page_index();
                self.pages[page][target] = SlotState::blank();
                self.recorded[page][target] = false;
                self.levels[page][target] = 0;
                self.scene_fades[page][target] = SceneFadeState::default();
                self.chase_runtime[page][target] = None;
                self.drop_chase_connection(page, target);
            }
            "off" => {
                let target = require_slot(slot, &action)?;
                let page = self.page_index();
                self.levels[page][target] = 0;
                self.sync_playback_runtime(page, target);
            }
            "off_fixture" => {
                self.off_selected_fixtures()?;
            }
            "off_channel" => {
                let channel = source.ok_or_else(|| {
                    "INVALID_CHANNEL: source wajib diisi untuk off channel".to_string()
                })?;
                self.off_channel(u16::from(channel))?;
            }
            "select_all" => {
                self.active_group = 0;
                for fixture in &mut self.fixtures {
                    fixture.selected = true;
                }
            }
            "locate" => {
                let indices = self.target_indices();
                for index in indices {
                    if let Some(offset) = self.fixtures[index].first_index(ChannelKind::Dimmer) {
                        self.set_programmer_channel(index, offset, 255);
                    }
                    for kind in [ChannelKind::Pan, ChannelKind::Tilt] {
                        if let Some(offset) = self.fixtures[index].first_index(kind) {
                            self.set_programmer_channel(index, offset, 128);
                        }
                    }
                    for kind in [ChannelKind::PanFine, ChannelKind::TiltFine] {
                        if let Some(offset) = self.fixtures[index].first_index(kind) {
                            self.set_programmer_channel(index, offset, 0);
                        }
                    }
                }
            }
            "merge_scene" => {
                let target = require_slot(slot, &action)?;
                let page = self.page_index();
                self.merge_slot(page, target, false);
            }
            other => {
                if let Some(mode) = RecordMode::parse(other) {
                    let _ = mode;
                }
                return Err(format!("INVALID_CONSOLE_ACTION: aksi {action} tidak dikenal"));
            }
        }
        let _ = merge_mode;
        Ok(())
    }

    pub fn set_page_count(&mut self, page_count: u8) -> Result<(), String> {
        if page_count != 5 && page_count != 6 {
            return Err("INVALID_PAGE_COUNT: pageCount harus 5 atau 6".to_string());
        }
        self.page_count = page_count;
        if self.active_page > page_count {
            self.active_page = page_count;
        }
        Ok(())
    }

    fn stored_cue(slot: &SlotState) -> Vec<StoredCueFixture> {
        slot.fixtures
            .iter()
            .enumerate()
            .map(|(index, values)| {
                let length = slot.lengths[index] as usize;
                let mut stored = Vec::with_capacity(length);
                let mut mask = Vec::with_capacity(length);
                for channel in 0..length {
                    stored.push(values[channel]);
                    mask.push(slot.mask[index][channel]);
                }
                StoredCueFixture {
                    values: stored,
                    mask,
                }
            })
            .collect()
    }

    fn slot_from_stored(fixtures: &[StoredCueFixture]) -> SlotState {
        let mut slot = SlotState::blank();
        for (index, cue) in fixtures.iter().enumerate() {
            if index >= FIXTURE_COUNT {
                break;
            }
            slot.lengths[index] = cue.values.len() as u16;
            for (channel, value) in cue.values.iter().enumerate() {
                if channel >= MAX_CHANNELS_PER_FIXTURE {
                    break;
                }
                slot.fixtures[index][channel] = *value;
                slot.mask[index][channel] = cue.mask.get(channel).copied().unwrap_or(false);
            }
        }
        slot
    }

    pub fn to_document(&self) -> ShowDocument {
        ShowDocument {
            schema_version: SCHEMA_VERSION,
            show_id: "kinglight-local-show".to_string(),
            name: "Kinglight Show".to_string(),
            profile_digest: PROFILE_DIGEST.to_string(),
            page_count: self.page_count,
            master: self.master,
            profiles: crate::profile::builtin_profiles(),
            fixtures: self
                .fixtures
                .iter()
                .map(|fixture| StoredFixture {
                    slot: fixture.slot,
                    id: fixture.id.clone(),
                    label: fixture.label.clone(),
                    profile_id: fixture.profile_id.clone(),
                    start: fixture.start,
                    values: fixture.values.clone(),
                    merge_modes: if fixture.merge_modes.iter().any(|mode| *mode != MERGE_AUTO) {
                        fixture.merge_modes.clone()
                    } else {
                        Vec::new()
                    },
                    slopes: if fixture.slopes.iter().any(|slope| *slope != SLOPE_LINEAR) {
                        fixture.slopes.clone()
                    } else {
                        Vec::new()
                    },
                })
                .collect(),
            pages: self
                .pages
                .iter()
                .take(self.page_limit())
                .map(|page| {
                    page.iter()
                        .map(|slot| StoredSlot {
                            fixtures: Self::stored_cue(slot),
                            kind: slot.kind.id().to_string(),
                            chase_steps: slot
                                .chase_steps
                                .iter()
                                .map(|step| StoredChaseStep {
                                    fixtures: Self::stored_cue(&step.cue),
                                    timing: step.timing.clone(),
                                    shapes: step
                                        .shapes
                                        .iter()
                                        .map(|shape| StoredSlotShape {
                                            kind: shape.kind.clone(),
                                            params: shape.params.clone(),
                                            targets: shape.targets.clone(),
                                            size_static: shape.size_static,
                                            speed_static: shape.speed_static,
                                        })
                                        .collect(),
                                })
                                .collect(),
                            timing: if slot.timing == SceneTiming::default() {
                                None
                            } else {
                                Some(slot.timing.clone())
                            },
                            chase_timing: if slot.kind == SlotKind::Chase {
                                Some(slot.chase_timing.clone())
                            } else {
                                None
                            },
                            chase_options: if slot.kind == SlotKind::Chase {
                                Some(slot.chase_options.clone())
                            } else {
                                None
                            },
                            shapes: slot
                                .shapes
                                .iter()
                                .map(|shape| StoredSlotShape {
                                    kind: shape.kind.clone(),
                                    params: shape.params.clone(),
                                    targets: shape.targets.clone(),
                                    size_static: shape.size_static,
                                    speed_static: shape.speed_static,
                                })
                                .collect(),
                        })
                        .collect()
                })
                .collect(),
            shapes: self
                .shapes
                .iter()
                .map(|shape| StoredShape {
                    id: shape.id,
                    kind: shape.kind.clone(),
                    params: shape.params.clone(),
                    targets: shape.targets.iter().map(|index| *index as u8 + 1).collect(),
                    owner: shape.owner.clone(),
                })
                .collect(),
            selected_shape: Some(self.selected_shape),
            record_mode: Some(self.record_mode.id().to_string()),
            programmer: Some(
                self.fixtures
                    .iter()
                    .map(|fixture| StoredProgrammer {
                        values: fixture.programmer.clone(),
                    })
                    .collect(),
            ),
            recorded_slots: Some(self.recorded.iter().take(self.page_limit()).cloned().collect()),
            playback_levels: Some(self.levels.iter().take(self.page_limit()).cloned().collect()),
        }
    }

    pub fn replace_from_document(document: &ShowDocument) -> Result<Self, String> {
        let mut state = Self::new();
        state.page_count = document.page_count;
        state.active_page = 1;
        state.fixtures = document
            .fixtures
            .iter()
            .map(|stored| {
                let values = stored.values.clone();
                FixtureState {
                    slot: stored.slot,
                    id: stored.id.clone(),
                    label: stored.label.clone(),
                    selected: false,
                    profile_id: stored.profile_id.clone(),
                    start: stored.start,
                    programmer: vec![None; values.len()],
                    merge_modes: {
                        let mut modes = stored.merge_modes.clone();
                        modes.resize(values.len(), MERGE_AUTO);
                        modes
                    },
                    slopes: {
                        let mut slopes = stored.slopes.clone();
                        slopes.resize(values.len(), SLOPE_LINEAR);
                        slopes
                    },
                    values,
                }
            })
            .collect();
        state.pages = (0..PAGE_CAPACITY)
            .map(|page| {
                document
                    .pages
                    .get(page)
                    .map(|slots| {
                        slots
                            .iter()
                            .map(|stored| {
                                let mut slot = Self::slot_from_stored(&stored.fixtures);
                                slot.kind = SlotKind::parse(&stored.kind).unwrap_or_default();
                                slot.timing = stored.timing.clone().unwrap_or_default();
                                slot.chase_timing = stored.chase_timing.clone().unwrap_or_default();
                                slot.chase_options =
                                    stored.chase_options.clone().unwrap_or_default();
                                let to_stored = |shapes: &[StoredSlotShape]| -> Vec<SlotShapeState> {
                                    shapes
                                        .iter()
                                        .map(|shape| SlotShapeState {
                                            kind: shape.kind.clone(),
                                            params: shape.params.clone(),
                                            targets: shape.targets.clone(),
                                            size_static: shape.size_static,
                                            speed_static: shape.speed_static,
                                        })
                                        .collect()
                                };
                                slot.shapes = to_stored(&stored.shapes);
                                slot.chase_steps = stored
                                    .chase_steps
                                    .iter()
                                    .map(|step| ChaseStepState {
                                        cue: Self::slot_from_stored(&step.fixtures),
                                        timing: step.timing.clone(),
                                        shapes: to_stored(&step.shapes),
                                    })
                                    .collect();
                                slot
                            })
                            .collect()
                    })
                    .unwrap_or_else(|| vec![SlotState::blank(); SLOT_COUNT])
            })
            .collect();
        state.recorded = document
            .recorded_slots
            .clone()
            .unwrap_or_else(|| vec![vec![false; SLOT_COUNT]; PAGE_CAPACITY]);
        while state.recorded.len() < PAGE_CAPACITY {
            state.recorded.push(vec![false; SLOT_COUNT]);
        }
        state.levels = document
            .playback_levels
            .clone()
            .unwrap_or_else(|| vec![vec![0u16; SLOT_COUNT]; PAGE_CAPACITY]);
        while state.levels.len() < PAGE_CAPACITY {
            state.levels.push(vec![0u16; SLOT_COUNT]);
        }
        if let Some(programmer) = &document.programmer {
            for (index, stored) in programmer.iter().enumerate() {
                if index >= FIXTURE_COUNT {
                    break;
                }
                let fixture = &mut state.fixtures[index];
                fixture.programmer = (0..fixture.values.len())
                    .map(|channel| stored.values.get(channel).copied().flatten())
                    .collect();
            }
        }
        let mut shapes: Vec<ShapeState> = document
            .shapes
            .iter()
            .map(|stored| ShapeState {
                id: stored.id,
                kind: stored.kind.clone(),
                params: stored.params.clone(),
                playing: false,
                phase_ms: 0,
                targets: stored
                    .targets
                    .iter()
                    .filter_map(|slot| (*slot as usize).checked_sub(1))
                    .filter(|index| *index < FIXTURE_COUNT)
                    .collect(),
                owner: stored.owner.clone(),
            })
            .collect();
        if shapes.is_empty() {
            shapes.push(ShapeState::new(1, SHAPE_KINDS[0], ShapeParams::default()));
        }
        shapes.sort_by_key(|shape| shape.id);
        state.selected_shape = document
            .selected_shape
            .filter(|id| shapes.iter().any(|shape| shape.id == *id))
            .unwrap_or(shapes[0].id);
        state.shapes = shapes;
        state.record_mode = document
            .record_mode
            .as_deref()
            .and_then(RecordMode::parse)
            .unwrap_or_default();
        state.master = document.master;
        state.playing = state
            .levels
            .iter()
            .flatten()
            .any(|level| *level > 0);
        state.blackout = false;
        state.latch = None;
        state.frame_id = 0;
        Ok(state)
    }

    /// Ringkas isi show untuk diagnostik dan ekspor ringan.
    pub fn summary(&self) -> BTreeMap<String, usize> {
        let mut map = BTreeMap::new();
        map.insert("fixtures".to_string(), self.fixtures.len());
        map.insert(
            "patched".to_string(),
            self.fixtures.iter().filter(|f| f.is_patched()).count(),
        );
        map.insert(
            "recorded".to_string(),
            self.recorded.iter().flatten().filter(|flag| **flag).count(),
        );
        map.insert("shapes".to_string(), self.shapes.len());
        map
    }
}

fn require_slot(slot: Option<u8>, action: &str) -> Result<usize, String> {
    let slot = slot.ok_or_else(|| format!("INVALID_SLOT: aksi {action} memerlukan slot"))?;
    validate_slot(slot)
}

pub struct Engine {
    state: RwLock<EngineState>,
    latest: RwLock<Arc<FrameBundle>>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        let state = EngineState::new();
        let bundle = Arc::new(state.build_frame());
        Self {
            state: RwLock::new(state),
            latest: RwLock::new(bundle),
        }
    }

    pub fn advance(&self, delta_ms: u128) {
        let mut state = match self.state.write() {
            Ok(guard) => guard,
            Err(error) => {
                eprintln!("[kinglight] error=engine_state_poisoned detail={error}");
                return;
            }
        };
        for shape in &mut state.shapes {
            if shape.playing {
                shape.phase_ms = shape.phase_ms.saturating_add(delta_ms);
            }
        }
        state.advance_timers(delta_ms);
        state.frame_id = state.frame_id.wrapping_add(1);
        let bundle = Arc::new(state.build_frame());
        drop(state);
        self.publish_bundle(bundle);
    }

    pub fn shape_phase_ms(&self) -> u128 {
        match self.state.read() {
            Ok(guard) => guard
                .shapes
                .iter()
                .find(|shape| shape.id == guard.selected_shape)
                .map(|shape| shape.phase_ms)
                .unwrap_or(0),
            Err(error) => {
                eprintln!("[kinglight] error=engine_state_poisoned detail={error}");
                0
            }
        }
    }

    pub fn shape_phase_for(&self, id: u8) -> u128 {
        match self.state.read() {
            Ok(guard) => guard
                .shapes
                .iter()
                .find(|shape| shape.id == id)
                .map(|shape| shape.phase_ms)
                .unwrap_or(0),
            Err(_) => 0,
        }
    }

    fn publish_bundle(&self, bundle: Arc<FrameBundle>) {
        let mut latest = match self.latest.write() {
            Ok(guard) => guard,
            Err(error) => {
                eprintln!("[kinglight] error=engine_frame_poisoned detail={error}");
                return;
            }
        };
        *latest = bundle;
    }

    fn current_bundle(&self, state: &EngineState) -> Arc<FrameBundle> {
        Arc::new(state.build_frame())
    }

    pub fn mutate<F>(&self, output: &OutputStatusCore, mutate: F) -> Result<FrameSnapshot, String>
    where
        F: FnOnce(&mut EngineState) -> Result<(), String>,
    {
        let mut state = self.state.write().map_err(|error| {
            eprintln!("[kinglight] error=engine_state_poisoned detail={error}");
            "ENGINE_STATE_CORRUPT".to_string()
        })?;
        mutate(&mut state)?;
        state.frame_id = state.frame_id.wrapping_add(1);
        let bundle = self.current_bundle(&state);
        self.publish_bundle(bundle.clone());
        Ok(state.snapshot(output, &bundle))
    }

    pub fn snapshot(&self, output: &OutputStatusCore) -> FrameSnapshot {
        let state = match self.state.read() {
            Ok(guard) => guard,
            Err(error) => {
                eprintln!("[kinglight] error=engine_state_poisoned detail={error}");
                let fallback = EngineState::new();
                return fallback.snapshot(output, &fallback.build_frame());
            }
        };
        let bundle = self.current_bundle(&state);
        state.snapshot(output, &bundle)
    }

    pub fn document(&self) -> ShowDocument {
        match self.state.read() {
            Ok(guard) => guard.to_document(),
            Err(error) => {
                eprintln!("[kinglight] error=engine_state_poisoned detail={error}");
                EngineState::new().to_document()
            }
        }
    }

    pub fn frame(&self) -> Arc<FrameBundle> {
        match self.latest.read() {
            Ok(guard) => guard.clone(),
            Err(error) => {
                eprintln!("[kinglight] error=engine_frame_poisoned detail={error}");
                Arc::new(EngineState::new().build_frame())
            }
        }
    }

    pub fn stop_frame(&self) -> FrameBundle {
        let state = match self.state.read() {
            Ok(guard) => guard,
            Err(error) => {
                eprintln!("[kinglight] error=engine_state_poisoned detail={error}");
                return EngineState::new().build_frame();
            }
        };
        let mut blackout = state.clone();
        blackout.set_blackout(true);
        blackout.build_frame()
    }

    pub fn replace_show(&self, document: &ShowDocument) -> Result<(), String> {
        let next = EngineState::replace_from_document(document)?;
        let bundle = Arc::new(next.build_frame());
        let mut state = self.state.write().map_err(|error| {
            eprintln!("[kinglight] error=engine_state_poisoned detail={error}");
            "ENGINE_STATE_CORRUPT".to_string()
        })?;
        *state = next;
        drop(state);
        self.publish_bundle(bundle);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with_patch() -> EngineState {
        let mut state = EngineState::new();
        state.apply_patch(1, MH19_ID, 1).unwrap();
        state
    }

    #[test]
    fn htp_selects_highest_playback_and_programmer_overrides_absolutely() {
        let hp = [10u16, 200, 50];
        assert_eq!(htp(&hp), 200);
        let programmer = Some(80);
        assert_eq!(programmer.unwrap_or_else(|| htp(&hp)), 80);
    }

    #[test]
    fn patch_rejects_overlap_and_overflow() {
        let mut state = EngineState::new();
        state.apply_patch(1, MH19_ID, 1).unwrap();
        assert!(state.apply_patch(2, MH19_ID, 1).is_err());
        assert!(state.apply_patch(2, MH19_ID, 10).is_err());
        assert!(state.apply_patch(2, MH19_ID, 239).is_err());
        assert!(state.apply_patch(2, MH19_ID, 20).is_ok());
        assert!(state.apply_patch(1, "unknown", 1).is_err());
    }

    #[test]
    fn frame_only_writes_patched_ranges() {
        let mut state = EngineState::new();
        for slot in 1..=16 {
            state.clear_patch(slot).unwrap();
        }
        state.apply_patch(1, MH19_ID, 210).unwrap();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(3, 255).unwrap();
        let frame = state.build_frame();
        assert_eq!(frame.dmx[209 + 2], 255);
        assert_eq!(frame.dmx[0], 0);
        assert_eq!(frame.dmx[228], 0);
    }

    #[test]
    fn record_by_channel_stores_only_touched_channels() {
        let mut state = state_with_patch();
        state.set_record_mode(RecordMode::Channel);
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(3, 123).unwrap();
        state.console_action("record", Some(1), None).unwrap();
        let slot = &state.pages[0][0];
        assert!(slot.mask[0][2]);
        assert!(!slot.mask[0][7]);
        assert_eq!(slot.fixtures[0][2], 123);
    }

    #[test]
    fn record_by_fixture_stores_all_channels_of_changed_fixture() {
        let mut state = state_with_patch();
        state.set_record_mode(RecordMode::Fixture);
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(3, 123).unwrap();
        state.console_action("record", Some(1), None).unwrap();
        let slot = &state.pages[0][0];
        assert!(slot.mask[0][2]);
        assert!(slot.mask[0][7]);
        assert!(!slot.mask[1][2]);
    }

    #[test]
    fn shapes_can_run_in_parallel_with_separate_targets() {
        let mut state = state_with_patch();
        state.toggle_fixture(1).unwrap();
        state.apply_shape_to(1, "PanSwing", ShapeParams::default()).unwrap();
        state.shape_play_id(1, true).unwrap();
        state.toggle_fixture(1).unwrap();
        state.toggle_fixture(2).unwrap();
        let second = state.add_shape("Dimmer", ShapeParams::default()).unwrap();
        state.shape_play_id(second, true).unwrap();
        state.advance_ms(500);
        let values = state.resolved_all();
        assert_eq!(values[1][3], state.fixtures[1].values[3]);
        assert_ne!(values[0][3], state.fixtures[0].values[3]);
        assert_ne!(values[1][2], 255);
    }

    #[test]
    fn master_scales_only_intensity_channels() {
        let mut state = state_with_patch();
        state.toggle_fixture(1).unwrap();
        state.set_master(u16::MAX / 2);
        state.set_channel_fader(8, 255).unwrap();
        let values = state.resolved_fixture(0);
        assert_eq!(values[7], 127);
        assert_eq!(values[3], 128);
    }

    #[test]
    fn blackout_zeroes_intensity_and_keeps_movement() {
        let mut state = state_with_patch();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(4, 200).unwrap();
        let before = state.resolved_fixture(0);
        state.set_blackout(true);
        let after = state.resolved_fixture(0);
        assert_eq!(after[2], 0);
        assert_eq!(after[3], before[3]);
    }

    fn two_step_chase_state() -> EngineState {
        let mut state = state_with_patch();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(3, 100).unwrap();
        state.set_channel_fader(4, 40).unwrap();
        state.record_chase_step(1).unwrap();
        state.console_action("clear", None, None).unwrap();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(3, 200).unwrap();
        state.set_channel_fader(4, 200).unwrap();
        state.record_chase_step(1).unwrap();
        state.console_action("clear", None, None).unwrap();
        state
    }

    #[test]
    fn chase_advances_by_global_time_and_loops() {
        let mut state = two_step_chase_state();
        state
            .set_chase_timing(
                1,
                ChaseTiming {
                    hw_ms: 0,
                    hf_ms: 0,
                    lw_ms: 0,
                    lf_ms: 1000,
                    link: true,
                },
                ChaseOptions {
                    loop_playback: true,
                    skip_first: 0,
                },
            )
            .unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        assert_eq!(state.resolved_all()[0][2], 100);
        state.advance_timers(1000);
        assert_eq!(state.chase_runtime[0][0].as_ref().unwrap().step, 1);
        assert_eq!(state.resolved_all()[0][2], 200);
        assert_eq!(state.resolved_all()[0][3], 40);
        state.advance_timers(500);
        assert_eq!(state.resolved_all()[0][3], 120);
        state.advance_timers(500);
        assert_eq!(state.chase_runtime[0][0].as_ref().unwrap().step, 0);
        assert_eq!(state.resolved_all()[0][2], 100);
    }

    #[test]
    fn chase_link_off_waits_for_manual_advance() {
        let mut state = two_step_chase_state();
        state
            .set_chase_timing(
                1,
                ChaseTiming {
                    hw_ms: 0,
                    hf_ms: 0,
                    lw_ms: 0,
                    lf_ms: 1000,
                    link: false,
                },
                ChaseOptions::default(),
            )
            .unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        state.advance_timers(1000);
        let runtime = state.chase_runtime[0][0].as_ref().unwrap();
        assert!(runtime.waiting_link);
        assert_eq!(runtime.step, 0);
        state.chase_advance(1).unwrap();
        let runtime = state.chase_runtime[0][0].as_ref().unwrap();
        assert!(!runtime.waiting_link);
        assert_eq!(runtime.step, 1);
    }

    #[test]
    fn chase_stop_on_final_holds_last_step() {
        let mut state = two_step_chase_state();
        state
            .set_chase_timing(
                1,
                ChaseTiming {
                    hw_ms: 0,
                    hf_ms: 0,
                    lw_ms: 0,
                    lf_ms: 1000,
                    link: true,
                },
                ChaseOptions {
                    loop_playback: false,
                    skip_first: 0,
                },
            )
            .unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        state.advance_timers(1000);
        state.advance_timers(1000);
        let runtime = state.chase_runtime[0][0].as_ref().unwrap();
        assert!(runtime.finished);
        assert_eq!(runtime.step, 1);
        assert_eq!(state.resolved_all()[0][2], 200);
    }

    #[test]
    fn chase_step_timing_overrides_global_time() {
        let mut state = two_step_chase_state();
        state
            .set_chase_timing(
                1,
                ChaseTiming {
                    hw_ms: 0,
                    hf_ms: 0,
                    lw_ms: 0,
                    lf_ms: 0,
                    link: true,
                },
                ChaseOptions {
                    loop_playback: false,
                    skip_first: 0,
                },
            )
            .unwrap();
        state
            .set_chase_step_timing(
                1,
                2,
                Some(ChaseTiming {
                    hw_ms: 0,
                    hf_ms: 0,
                    lw_ms: 0,
                    lf_ms: 1000,
                    link: true,
                }),
            )
            .unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        state.advance_timers(1);
        assert_eq!(state.chase_runtime[0][0].as_ref().unwrap().step, 1);
        assert_eq!(state.resolved_all()[0][3], 40);
        state.advance_timers(500);
        assert_eq!(state.resolved_all()[0][3], 120);
        assert_eq!(state.resolved_all()[0][2], 200);
    }

    #[test]
    fn scene_timing_mode1_fades_htp_and_ltp() {
        let mut state = state_with_patch();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(3, 100).unwrap();
        state.set_channel_fader(4, 200).unwrap();
        state.console_action("record", Some(1), None).unwrap();
        state.console_action("clear", None, None).unwrap();
        state
            .set_scene_timing(
                1,
                SceneTiming {
                    mode: 1,
                    hw_ms: 0,
                    hf_ms: 1000,
                    lw_ms: 0,
                    lf_ms: 1000,
                },
            )
            .unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        assert_eq!(state.resolved_all()[0][2], 0);
        state.advance_timers(500);
        assert_eq!(state.resolved_all()[0][2], 50);
        assert_eq!(state.resolved_all()[0][3], 164);
    }

    fn state_with_playing_circle() -> EngineState {
        let mut state = state_with_patch();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(3, 100).unwrap();
        state.add_shape("Circle", ShapeParams::default()).unwrap();
        let shape_id = state.shapes.last().unwrap().id;
        state.shapes.last_mut().unwrap().targets = vec![0];
        state.shape_play_id(shape_id, true).unwrap();
        state.advance_timers(250);
        state
    }

    #[test]
    fn scene_record_captures_playing_shape_into_slot() {
        let mut state = state_with_playing_circle();
        state.console_action("record", Some(1), None).unwrap();
        assert_eq!(state.pages[0][0].shapes.len(), 1);
        assert_eq!(state.pages[0][0].shapes[0].kind, "Circle");
        assert_eq!(state.pages[0][0].shapes[0].targets, vec![0]);

        let shape_id = state.shapes[0].id;
        state.delete_shape(shape_id).unwrap();
        state.console_action("clear", None, None).unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        let first = state.resolved_all()[0][3];
        state.advance_timers(400);
        let second = state.resolved_all()[0][3];
        state.advance_timers(400);
        let third = state.resolved_all()[0][3];
        assert!(
            first != second || second != third,
            "shape slot harus menggerakkan pan fixture 1"
        );
    }

    #[test]
    fn timed_slot_shape_starts_smaller_than_static_shape() {
        let mut timed = state_with_playing_circle();
        timed.console_action("record", Some(1), None).unwrap();
        let shape_id = timed.shapes[0].id;
        timed.delete_shape(shape_id).unwrap();
        timed.console_action("clear", None, None).unwrap();
        timed
            .set_scene_timing(
                1,
                SceneTiming {
                    mode: 1,
                    hw_ms: 0,
                    hf_ms: 0,
                    lw_ms: 0,
                    lf_ms: 1000,
                },
            )
            .unwrap();
        timed.set_playback(1, u16::MAX).unwrap();
        timed.advance_timers(250);
        let timed_pan = timed.resolved_all()[0][3];

        let mut statik = state_with_playing_circle();
        statik.console_action("record", Some(1), None).unwrap();
        let shape_id = statik.shapes[0].id;
        statik.delete_shape(shape_id).unwrap();
        statik.console_action("clear", None, None).unwrap();
        statik
            .set_slot_shape_playback(1, 0, true, true)
            .unwrap();
        statik.set_playback(1, u16::MAX).unwrap();
        statik.advance_timers(250);
        let static_pan = statik.resolved_all()[0][3];

        let center = 128i32;
        assert!(
            (i32::from(static_pan) - center).abs() > (i32::from(timed_pan) - center).abs(),
            "static ({static_pan}) harus lebih jauh dari pusat daripada timed ({timed_pan})"
        );
    }

    #[test]
    fn chase_step_shape_runs_during_chase_playback() {
        let mut state = state_with_playing_circle();
        state.record_chase_step(1).unwrap();
        assert_eq!(state.pages[0][0].chase_steps[0].shapes.len(), 1);
        let shape_id = state.shapes[0].id;
        state.delete_shape(shape_id).unwrap();
        state.console_action("clear", None, None).unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        let first = state.resolved_all()[0][3];
        state.advance_timers(400);
        let second = state.resolved_all()[0][3];
        assert_ne!(first, second);
    }

    #[test]
    fn wipe_playback_clears_slots_but_keeps_patch() {
        let mut state = state_with_playing_circle();
        state.console_action("record", Some(1), None).unwrap();
        state.wipe_playback();
        assert!(!state.recorded[0][0]);
        assert!(state.pages[0][0].shapes.is_empty());
        assert_eq!(state.fixtures[0].footprint(), 19);
        state.wipe_all();
        assert_eq!(state.page_count, 5);
        assert!(!state.recorded.iter().flatten().any(|recorded| *recorded));
    }

    #[test]
    fn playback_on_empty_slot_is_rejected() {
        let mut state = state_with_patch();
        assert!(state.set_playback(3, u16::MAX).is_err());
        assert_eq!(state.levels[0][2], 0);
        state.set_playback(3, 0).unwrap();
    }

    #[test]
    fn flash_restores_previous_playback_level() {
        let mut state = state_with_patch();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(3, 200).unwrap();
        state.console_action("record", Some(1), None).unwrap();
        state.set_playback(1, 40_000).unwrap();
        state.set_flash(1, true).unwrap();
        assert_eq!(state.levels[0][0], u16::MAX);
        state.set_flash(1, true).unwrap();
        assert_eq!(state.levels[0][0], u16::MAX);
        state.set_flash(1, false).unwrap();
        assert_eq!(state.levels[0][0], 40_000);
    }

    #[test]
    fn flash_from_idle_restores_zero_and_toggle_playback_switches() {
        let mut state = state_with_patch();
        assert!(state.toggle_playback(3).is_err());
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(3, 200).unwrap();
        state.console_action("record", Some(1), None).unwrap();
        state.set_flash(1, true).unwrap();
        state.set_flash(1, false).unwrap();
        assert_eq!(state.levels[0][0], 0);
        state.toggle_playback(1).unwrap();
        assert_eq!(state.levels[0][0], u16::MAX);
        state.toggle_playback(1).unwrap();
        assert_eq!(state.levels[0][0], 0);
    }

    #[test]
    fn patch_start_overflow_is_rejected() {
        let mut state = state_with_patch();
        assert!(state.apply_patch(13, MH19_ID, u16::MAX).is_err());
        assert!(state.apply_patch(13, MH19_ID, 65_530).is_err());
        assert!(state.apply_patch(13, MH19_ID, 250).is_err());
        assert_eq!(state.fixtures[12].start, 0);
        assert!(state.fixtures[12].profile_id.is_empty());
    }

    #[test]
    fn toggle_blackout_twice_restores_intensity() {
        let mut state = state_with_patch();
        state.toggle_blackout();
        assert!(state.blackout);
        assert_eq!(state.resolved_all_values()[0][2], 0);
        state.toggle_blackout();
        assert!(!state.blackout);
        assert_eq!(state.resolved_all_values()[0][2], 255);
    }

    #[test]
    fn shape_play_without_any_shape_is_an_error() {
        let mut state = state_with_patch();
        state.delete_shape(1).unwrap();
        assert!(state.shape_play(true).is_err());
    }

    #[test]
    fn slope_curve_shapes_progress() {
        assert_eq!(slope_curve(SLOPE_LINEAR, 0.5), 0.5);
        assert!((slope_curve(SLOPE_EASE_IN, 0.5) - 0.25).abs() < 1e-9);
        assert!((slope_curve(SLOPE_EASE_OUT, 0.5) - 0.75).abs() < 1e-9);
        assert!((slope_curve(SLOPE_SMOOTH, 0.5) - 0.5).abs() < 1e-9);
        assert!((slope_curve(SLOPE_SMOOTH, 0.25) - 0.15625).abs() < 1e-9);
        assert_eq!(slope_curve(SLOPE_EASE_IN, 0.0), 0.0);
        assert_eq!(slope_curve(SLOPE_EASE_OUT, 1.0), 1.0);
        assert_eq!(slope_curve(99, 0.5), 0.5);
    }

    #[test]
    fn scene_fade_applies_channel_slope() {
        let mut state = state_with_patch();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(4, 200).unwrap();
        state.console_action("record", Some(1), None).unwrap();
        state.console_action("clear", None, None).unwrap();
        state.set_channel_slope(1, 4, SLOPE_EASE_IN).unwrap();
        state
            .set_scene_timing(
                1,
                SceneTiming {
                    mode: 1,
                    hw_ms: 0,
                    hf_ms: 1000,
                    lw_ms: 0,
                    lf_ms: 1000,
                },
            )
            .unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        state.advance_timers(500);
        assert_eq!(state.resolved_all()[0][3], 146);
    }

    #[test]
    fn chase_fade_applies_channel_slope() {
        let mut state = two_step_chase_state();
        state
            .set_chase_timing(
                1,
                ChaseTiming {
                    hw_ms: 0,
                    hf_ms: 0,
                    lw_ms: 0,
                    lf_ms: 1000,
                    link: true,
                },
                ChaseOptions {
                    loop_playback: true,
                    skip_first: 0,
                },
            )
            .unwrap();
        state.set_channel_slope(1, 4, SLOPE_EASE_OUT).unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        state.advance_timers(1000);
        state.advance_timers(500);
        assert_eq!(state.resolved_all()[0][3], 160);
    }

    #[test]
    fn channel_type_override_changes_merge_family() {
        let mut state = state_with_patch();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(4, 200).unwrap();
        state.console_action("record", Some(1), None).unwrap();
        state.console_action("clear", None, None).unwrap();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(4, 100).unwrap();
        state.console_action("record", Some(2), None).unwrap();
        state.console_action("clear", None, None).unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        state.set_playback(2, u16::MAX).unwrap();
        assert_eq!(state.resolved_all()[0][3], 100);
        state.set_channel_merge_mode(1, 4, MERGE_HTP).unwrap();
        assert_eq!(state.resolved_all()[0][3], 200);
        assert!(state.set_channel_merge_mode(1, 4, 3).is_err());
        assert!(state.set_channel_merge_mode(1, 0, MERGE_HTP).is_err());
        assert!(state.set_channel_merge_mode(1, 20, MERGE_HTP).is_err());
        assert!(state.set_channel_merge_mode(13, 1, MERGE_HTP).is_err());
        assert!(state.set_channel_slope(1, 4, 4).is_err());
        assert!(state.set_channel_slope(13, 1, SLOPE_EASE_IN).is_err());
    }

    #[test]
    fn merge_chase_step_merges_programmer_into_existing_step() {
        let mut state = two_step_chase_state();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(3, 150).unwrap();
        state.merge_chase_step(1, 1).unwrap();
        let step = &state.pages[0][0].chase_steps[0];
        assert_eq!(step.cue.value(0, 2), 150);
        assert_eq!(step.cue.value(0, 3), 40);
        assert!(step.cue.masked(0, 2));
        let next = &state.pages[0][0].chase_steps[1];
        assert_eq!(next.cue.value(0, 2), 200);
        assert!(state.merge_chase_step(1, 3).is_err());
        assert!(state.merge_chase_step(3, 1).is_err());
    }

    #[test]
    fn connected_chase_follows_last_started_chase_and_tempo_scales_time() {
        let mut state = two_step_chase_state();
        state
            .set_chase_timing(
                1,
                ChaseTiming {
                    hw_ms: 0,
                    hf_ms: 0,
                    lw_ms: 0,
                    lf_ms: 1000,
                    link: true,
                },
                ChaseOptions {
                    loop_playback: true,
                    skip_first: 0,
                },
            )
            .unwrap();
        state.toggle_fixture(1).unwrap();
        state.set_channel_fader(3, 77).unwrap();
        state.record_chase_step(2).unwrap();
        state.console_action("clear", None, None).unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        let snap = state.snapshot(&OutputStatusCore::default(), &state.build_frame());
        let chase1 = snap.chases.iter().find(|chase| chase.slot == 1).unwrap();
        assert!(chase1.connected);
        assert_eq!(chase1.tempo, 1.0);
        state.set_playback(2, u16::MAX).unwrap();
        state.connect_chase(1).unwrap();
        let snap = state.snapshot(&OutputStatusCore::default(), &state.build_frame());
        assert!(snap
            .chases
            .iter()
            .find(|chase| chase.slot == 1)
            .unwrap()
            .connected);
        assert!(!snap
            .chases
            .iter()
            .find(|chase| chase.slot == 2)
            .unwrap()
            .connected);
        assert!(state.connect_chase(3).is_err());
        state.set_chase_tempo(1, 2.0).unwrap();
        state.advance_timers(500);
        assert_eq!(state.chase_runtime[0][0].as_ref().unwrap().step, 1);
        assert!(state.set_chase_tempo(1, 0.1).is_err());
        assert!(state.set_chase_tempo(1, f64::NAN).is_err());
        assert!(state.set_chase_tempo(3, 1.5).is_err());
    }

    #[test]
    fn save_chase_speed_bakes_tempo_into_global_timing() {
        let mut state = two_step_chase_state();
        state
            .set_chase_timing(
                1,
                ChaseTiming {
                    hw_ms: 100,
                    hf_ms: 1000,
                    lw_ms: 200,
                    lf_ms: 1000,
                    link: true,
                },
                ChaseOptions {
                    loop_playback: true,
                    skip_first: 0,
                },
            )
            .unwrap();
        state.set_playback(1, u16::MAX).unwrap();
        state.set_chase_tempo(1, 2.0).unwrap();
        state.save_chase_speed(1).unwrap();
        let timing = &state.pages[0][0].chase_timing;
        assert_eq!(timing.hw_ms, 50);
        assert_eq!(timing.hf_ms, 500);
        assert_eq!(timing.lw_ms, 100);
        assert_eq!(timing.lf_ms, 500);
        assert_eq!(state.chase_tempo(0, 0), 1.0);
        assert!(state.save_chase_speed(3).is_err());
    }

    #[test]
    fn channel_overrides_survive_document_round_trip_and_patch_reset() {
        let mut state = state_with_patch();
        state.set_channel_slope(1, 4, SLOPE_EASE_OUT).unwrap();
        state.set_channel_merge_mode(1, 4, MERGE_HTP).unwrap();
        let restored = EngineState::replace_from_document(&state.to_document()).unwrap();
        assert_eq!(restored.fixtures[0].slopes[3], SLOPE_EASE_OUT);
        assert_eq!(restored.fixtures[0].merge_modes[3], MERGE_HTP);
        state.apply_patch(1, MH19_ID, 1).unwrap();
        assert_eq!(state.fixtures[0].slopes[3], SLOPE_LINEAR);
        assert_eq!(state.fixtures[0].merge_modes[3], MERGE_AUTO);
    }
}

impl EngineState {
    #[cfg(test)]
    fn advance_ms(&mut self, delta: u128) {
        for shape in &mut self.shapes {
            if shape.playing {
                shape.phase_ms = shape.phase_ms.saturating_add(delta);
            }
        }
        self.advance_timers(delta);
    }
}
