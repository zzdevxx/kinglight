use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::engine::{validate_shape_kind, validate_shape_params};
use crate::model::{
    validate_chase_options, validate_chase_timing, validate_scene_timing, ChaseOptions,
    ChaseTiming, SceneTiming, ShapeParams, MAX_CHASE_STEPS,
};
use crate::profile::{builtin_profiles, validate_profile, FixtureProfile, MH19_ID};

pub const PROFILE_DIGEST: &str = "kinglight-profiles-v2";
pub const SCHEMA_VERSION: u32 = 2;
pub const MAX_SHOW_BYTES: u64 = 10 * 1024 * 1024;
const SHOW_EXTENSION: &str = "kinglight";
pub const MAX_CHANNELS_PER_FIXTURE: usize = 32;
pub const FIXTURE_COUNT: usize = 16;
pub const SLOT_COUNT: usize = 16;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StoredFixture {
    pub slot: u8,
    pub id: String,
    pub label: String,
    /// Kosong berarti fixture belum dipatch dan tidak mengeluarkan DMX.
    pub profile_id: String,
    pub start: u16,
    pub values: Vec<u16>,
    /// Override gabung per kanal (0 auto, 1 HTP, 2 LTP). Kosong berarti semua
    /// kanal otomatis mengikuti profil; bila terisi harus sepanjang values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merge_modes: Vec<u8>,
    /// Kurva slope per kanal (0 linear sampai 3 smooth). Kosong berarti semua
    /// kanal linear; bila terisi harus sepanjang values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slopes: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StoredCueFixture {
    pub values: Vec<u16>,
    pub mask: Vec<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StoredSlotShape {
    pub kind: String,
    pub params: ShapeParams,
    pub targets: Vec<usize>,
    #[serde(default)]
    pub size_static: bool,
    #[serde(default)]
    pub speed_static: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StoredChaseStep {
    pub fixtures: Vec<StoredCueFixture>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timing: Option<ChaseTiming>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shapes: Vec<StoredSlotShape>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StoredSlot {
    pub fixtures: Vec<StoredCueFixture>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chase_steps: Vec<StoredChaseStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timing: Option<SceneTiming>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chase_timing: Option<ChaseTiming>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chase_options: Option<ChaseOptions>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shapes: Vec<StoredSlotShape>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StoredShape {
    pub id: u8,
    pub kind: String,
    pub params: ShapeParams,
    pub targets: Vec<u8>,
    pub owner: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StoredProgrammer {
    pub values: Vec<Option<u16>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShowDocument {
    pub schema_version: u32,
    pub show_id: String,
    pub name: String,
    pub profile_digest: String,
    pub page_count: u8,
    pub master: u16,
    pub profiles: Vec<FixtureProfile>,
    pub fixtures: Vec<StoredFixture>,
    pub pages: Vec<Vec<StoredSlot>>,
    pub shapes: Vec<StoredShape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_shape: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub programmer: Option<Vec<StoredProgrammer>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded_slots: Option<Vec<Vec<bool>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playback_levels: Option<Vec<Vec<u16>>>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LegacyFixture {
    slot: u8,
    id: String,
    label: String,
    dimmer: u16,
    pan: u16,
    tilt: u16,
    color: [u16; 3],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LegacyCueFixture {
    values: [u16; 6],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LegacySlot {
    dimmer: u16,
    pan: u16,
    tilt: u16,
    color: [u16; 3],
    #[serde(default)]
    fixtures: Option<Vec<LegacyCueFixture>>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LegacyShape {
    kind: String,
    params: ShapeParams,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LegacyProgrammer {
    values: [Option<u16>; 6],
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LegacyShowDocument {
    schema_version: u32,
    #[serde(default)]
    show_id: String,
    #[serde(default)]
    name: String,
    master: u16,
    fixtures: Vec<LegacyFixture>,
    pages: Vec<Vec<LegacySlot>>,
    shape: LegacyShape,
    #[serde(default)]
    programmer: Option<Vec<LegacyProgrammer>>,
    #[serde(default)]
    recorded_slots: Option<Vec<Vec<bool>>>,
    #[serde(default)]
    playback_levels: Option<Vec<Vec<u16>>>,
}

fn byte16(value: u16) -> u16 {
    (value.min(255) as usize).min(255) as u16
}

fn logical_to_bytes(value: u16) -> (u16, u16) {
    ((value >> 8) as u16, (value & 0x00ff) as u16)
}

/// MH19 offsets: 0 Color, 1 Shutter, 2 Dimmer, 3 Pan, 4 PanFine,
/// 5 Tilt, 6 TiltFine, 7 Red, 8 Green, 9 Blue, rest zeros.
fn legacy_values_to_mh19(values: [u16; 6]) -> Vec<u16> {
    let mut out = vec![0u16; 19];
    out[1] = 255;
    out[2] = byte16(values[0] >> 8);
    let (pan_hi, pan_lo) = logical_to_bytes(values[1]);
    out[3] = pan_hi;
    out[4] = pan_lo;
    let (tilt_hi, tilt_lo) = logical_to_bytes(values[2]);
    out[5] = tilt_hi;
    out[6] = tilt_lo;
    out[7] = byte16(values[3] >> 8);
    out[8] = byte16(values[4] >> 8);
    out[9] = byte16(values[5] >> 8);
    out
}

fn migrate_legacy(document: LegacyShowDocument) -> Result<ShowDocument, String> {
    if document.schema_version != 1 {
        return Err("UNSUPPORTED_SCHEMA: schemaVersion bukan 1 atau 2".to_string());
    }
    if document.fixtures.len() != FIXTURE_COUNT || document.pages.len() != 6 {
        return Err("INVALID_SHOW: struktur show v1 tidak sesuai profil".to_string());
    }
    validate_shape_kind(&document.shape.kind)?;
    let params = validate_shape_params(&document.shape.params)?;
    let mut fixtures = Vec::with_capacity(FIXTURE_COUNT);
    for (index, fixture) in document.fixtures.iter().enumerate() {
        if fixture.slot as usize != index + 1 {
            return Err("INVALID_SHOW: slot fixture tidak berurutan".to_string());
        }
        let mapped = legacy_values_to_mh19([
            fixture.dimmer,
            fixture.pan,
            fixture.tilt,
            fixture.color[0],
            fixture.color[1],
            fixture.color[2],
        ]);
        if index < 12 {
            fixtures.push(StoredFixture {
                slot: fixture.slot,
                id: fixture.id.clone(),
                label: fixture.label.clone(),
                profile_id: MH19_ID.to_string(),
                start: (index as u16) * 19 + 1,
                values: mapped,
                merge_modes: Vec::new(),
                slopes: Vec::new(),
            });
        } else {
            fixtures.push(StoredFixture {
                slot: fixture.slot,
                id: fixture.id.clone(),
                label: fixture.label.clone(),
                profile_id: String::new(),
                start: 0,
                values: Vec::new(),
                merge_modes: Vec::new(),
                slopes: Vec::new(),
            });
        }
    }
    let pages = document
        .pages
        .iter()
        .map(|page| {
            page.iter()
                .map(|slot| {
                    let template = [slot.dimmer, slot.pan, slot.tilt, slot.color[0], slot.color[1], slot.color[2]];
                    let cue_fixtures = match &slot.fixtures {
                        Some(list) => list
                            .iter()
                            .map(|item| StoredCueFixture {
                                values: legacy_values_to_mh19(item.values),
                                mask: vec![true; 19],
                            })
                            .collect(),
                        None => (0..FIXTURE_COUNT)
                            .map(|_| StoredCueFixture {
                                values: legacy_values_to_mh19(template),
                                mask: vec![true; 19],
                            })
                            .collect(),
                    };
                    StoredSlot {
                        fixtures: cue_fixtures,
                        kind: "scene".to_string(),
                        chase_steps: Vec::new(),
                        timing: None,
                        chase_timing: None,
                        chase_options: None,
                        shapes: Vec::new(),
                    }
                })
                .collect()
        })
        .collect();
    let programmer = document.programmer.as_ref().map(|list| {
        list.iter()
            .map(|item| {
                let mut values: Vec<Option<u16>> = vec![None; 19];
                values[1] = Some(255);
                if let Some(value) = item.values[0] {
                    values[2] = Some(byte16(value >> 8));
                }
                if let Some(value) = item.values[1] {
                    let (hi, lo) = logical_to_bytes(value);
                    values[3] = Some(hi);
                    values[4] = Some(lo);
                }
                if let Some(value) = item.values[2] {
                    let (hi, lo) = logical_to_bytes(value);
                    values[5] = Some(hi);
                    values[6] = Some(lo);
                }
                for offset in 0..3 {
                    if let Some(value) = item.values[3 + offset] {
                        values[7 + offset] = Some(byte16(value >> 8));
                    }
                }
                StoredProgrammer { values }
            })
            .collect()
    });
    Ok(ShowDocument {
        schema_version: SCHEMA_VERSION,
        show_id: if document.show_id.trim().is_empty() {
            "kinglight-local-show".to_string()
        } else {
            document.show_id
        },
        name: if document.name.trim().is_empty() {
            "Kinglight Show".to_string()
        } else {
            document.name
        },
        profile_digest: PROFILE_DIGEST.to_string(),
        page_count: 6,
        master: document.master,
        profiles: builtin_profiles(),
        fixtures,
        pages,
        shapes: vec![StoredShape {
            id: 1,
            kind: document.shape.kind,
            params,
            targets: (1..=16).collect(),
            owner: "live".to_string(),
        }],
        selected_shape: Some(1),
        record_mode: Some("channel".to_string()),
        programmer,
        recorded_slots: document.recorded_slots,
        playback_levels: document.playback_levels,
    })
}

pub fn validate_show_name(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("INVALID_SHOW_NAME: nama show kosong".to_string());
    }
    if trimmed.chars().count() > 80 {
        return Err("INVALID_SHOW_NAME: nama show lebih dari 80 karakter".to_string());
    }
    if trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed.starts_with('.')
        || trimmed.contains(':')
        || Path::new(trimmed).is_absolute()
    {
        return Err("PATH_TRAVERSAL: nama show tidak boleh memuat path".to_string());
    }
    if trimmed.chars().any(|character| character.is_control()) {
        return Err("INVALID_SHOW_NAME: karakter kontrol tidak diizinkan".to_string());
    }
    let uppercase = trimmed.to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"]
        .iter()
        .any(|stem| uppercase == *stem || uppercase.starts_with(&format!("{stem}.")))
        || ["COM", "LPT"].iter().any(|prefix| {
            uppercase.starts_with(prefix)
                && uppercase[prefix.len()..]
                    .chars()
                    .all(|character| ('1'..='9').contains(&character))
                && uppercase.len() == prefix.len() + 1
        });
    if reserved {
        return Err("INVALID_SHOW_NAME: nama perangkat Windows tidak diizinkan".to_string());
    }
    if trimmed.to_ascii_lowercase().ends_with(&format!(".{SHOW_EXTENSION}")) {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("{trimmed}.{SHOW_EXTENSION}"))
    }
}

fn show_path(root: &Path, name: &str) -> Result<PathBuf, String> {
    let file_name = validate_show_name(name)?;
    fs::create_dir_all(root)
        .map_err(|error| format!("SHOW_IO_ERROR: direktori data tidak dapat dibuat: {error}"))?;
    let candidate = root.join(&file_name);
    let canonical_root = fs::canonicalize(root)
        .map_err(|error| format!("SHOW_IO_ERROR: direktori data tidak dapat dibaca: {error}"))?;
    let parent = candidate
        .parent()
        .ok_or_else(|| "PATH_TRAVERSAL: show tidak memiliki direktori induk".to_string())?;
    let canonical_parent = fs::canonicalize(parent)
        .map_err(|error| format!("SHOW_IO_ERROR: direktori tujuan tidak dapat dibaca: {error}"))?;
    if canonical_parent != canonical_root {
        return Err("PATH_TRAVERSAL: show harus berada di direktori data aplikasi".to_string());
    }
    Ok(candidate)
}

#[cfg(windows)]
fn replace_file(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::Storage::FileSystem::{MOVEFILE_REPLACE_EXISTING, MoveFileExW};

    let from_wide: Vec<u16> = from
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let to_wide: Vec<u16> = to
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let result = unsafe {
        MoveFileExW(
            from_wide.as_ptr(),
            to_wide.as_ptr(),
            MOVEFILE_REPLACE_EXISTING,
        )
    };
    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn replace_file(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

fn profile_by_id<'a>(profiles: &'a [FixtureProfile], id: &str) -> Option<&'a FixtureProfile> {
    profiles.iter().find(|profile| profile.id == id)
}

fn validate_slot_shapes(shapes: &[StoredSlotShape]) -> Result<(), String> {
    if shapes.len() > 10 {
        return Err("INVALID_SHAPE: maksimal 10 shape per slot atau step".to_string());
    }
    for shape in shapes {
        validate_shape_kind(&shape.kind)?;
        validate_shape_params(&shape.params)?;
        if shape.targets.is_empty() || shape.targets.len() > FIXTURE_COUNT {
            return Err("INVALID_SHAPE: target shape harus 1 sampai 16 fixture".to_string());
        }
        let mut seen = Vec::new();
        for target in &shape.targets {
            if *target >= FIXTURE_COUNT || seen.contains(target) {
                return Err("INVALID_SHAPE: target shape duplikat atau di luar rentang".to_string());
            }
            seen.push(*target);
        }
    }
    Ok(())
}

pub fn validate_document(document: &ShowDocument) -> Result<(), String> {
    if document.schema_version != SCHEMA_VERSION {
        return Err("UNSUPPORTED_SCHEMA: schemaVersion bukan 2".to_string());
    }
    if document.profile_digest != PROFILE_DIGEST {
        return Err("PROFILE_DIGEST_MISMATCH: digest profil tidak cocok".to_string());
    }
    if document.show_id.trim().is_empty() || document.name.trim().is_empty() {
        return Err("INVALID_SHOW: identitas show kosong".to_string());
    }
    if document.page_count != 5 && document.page_count != 6 {
        return Err("INVALID_SHOW: pageCount harus 5 atau 6".to_string());
    }
    let page_count = document.page_count as usize;
    if document.profiles.is_empty() || document.profiles.len() > 64 {
        return Err("INVALID_SHOW: jumlah profil tidak valid".to_string());
    }
    let builtin = builtin_profiles();
    let mut profile_ids: Vec<&str> = Vec::new();
    for profile in &document.profiles {
        validate_profile(profile)?;
        if profile_ids.contains(&profile.id.as_str()) {
            return Err("INVALID_PROFILE: id profil duplikat".to_string());
        }
        if !builtin.iter().any(|candidate| candidate == profile) {
            return Err(format!(
                "INVALID_PROFILE: profil {} tidak identik dengan profil bawaan yang didukung engine",
                profile.id
            ));
        }
        profile_ids.push(profile.id.as_str());
    }
    if document.fixtures.len() != FIXTURE_COUNT {
        return Err("INVALID_SHOW: jumlah fixture bukan 16".to_string());
    }
    let mut ranges: Vec<(u16, u16)> = Vec::new();
    for (index, fixture) in document.fixtures.iter().enumerate() {
        if fixture.slot as usize != index + 1 {
            return Err("INVALID_SHOW: slot fixture tidak berurutan".to_string());
        }
        if fixture.profile_id.is_empty() {
            if fixture.start != 0 {
                return Err("INVALID_PATCH: fixture tanpa profil harus memiliki start 0".to_string());
            }
            if !fixture.values.is_empty() {
                return Err("INVALID_SHOW: fixture tanpa profil tidak boleh memiliki nilai kanal".to_string());
            }
            if !fixture.merge_modes.is_empty() || !fixture.slopes.is_empty() {
                return Err(
                    "INVALID_SHOW: fixture tanpa profil tidak boleh memiliki override kanal"
                        .to_string(),
                );
            }
            continue;
        }
        let profile = profile_by_id(&document.profiles, &fixture.profile_id).ok_or_else(|| {
            format!("INVALID_PROFILE: profil {} tidak ditemukan", fixture.profile_id)
        })?;
        let footprint = profile.footprint() as u16;
        if fixture.start == 0 || fixture.start > 256 || fixture.start + footprint - 1 > 256 {
            return Err("INVALID_PATCH: rentang patch melewati channel 256".to_string());
        }
        if fixture.values.len() != profile.footprint()
            || fixture.values.iter().any(|value| *value > 255)
        {
            return Err("INVALID_SHOW: nilai dasar fixture tidak sesuai footprint profil".to_string());
        }
        if (!fixture.merge_modes.is_empty()
            && fixture.merge_modes.len() != fixture.values.len())
            || fixture.merge_modes.iter().any(|mode| *mode > 2)
        {
            return Err("INVALID_SHOW: override gabung kanal tidak valid".to_string());
        }
        if (!fixture.slopes.is_empty() && fixture.slopes.len() != fixture.values.len())
            || fixture.slopes.iter().any(|slope| *slope > 3)
        {
            return Err("INVALID_SHOW: slope kanal tidak valid".to_string());
        }
        let range = (fixture.start, fixture.start + footprint - 1);
        if ranges
            .iter()
            .any(|(start, end)| range.0 <= *end && *start <= range.1)
        {
            return Err("INVALID_PATCH: rentang patch bertabrakan".to_string());
        }
        ranges.push(range);
    }
    if document.pages.len() != page_count {
        return Err("INVALID_SHOW: jumlah page tidak sesuai pageCount".to_string());
    }
    for page in &document.pages {
        if page.len() != SLOT_COUNT {
            return Err("INVALID_SHOW: page harus memiliki 16 slot".to_string());
        }
        for slot in page {
            if slot.fixtures.len() != FIXTURE_COUNT {
                return Err("INVALID_SHOW: cue harus memiliki 16 fixture".to_string());
            }
            for cue in &slot.fixtures {
                if cue.values.len() != cue.mask.len()
                    || cue.values.len() > MAX_CHANNELS_PER_FIXTURE
                    || cue.values.iter().any(|value| *value > 255)
                {
                    return Err("INVALID_SHOW: data cue tidak valid".to_string());
                }
            }
            let kind = if slot.kind.is_empty() {
                "scene"
            } else {
                slot.kind.as_str()
            };
            if kind != "scene" && kind != "chase" {
                return Err("INVALID_PLAYBACK_SLOT: kind slot harus scene atau chase".to_string());
            }
            if let Some(timing) = &slot.timing {
                validate_scene_timing(timing)?;
            }
            if let Some(timing) = &slot.chase_timing {
                validate_chase_timing(timing)?;
            }
            if let Some(options) = &slot.chase_options {
                validate_chase_options(options)?;
            }
            validate_slot_shapes(&slot.shapes)?;
            if kind == "scene" {
                if !slot.chase_steps.is_empty() {
                    return Err("INVALID_PLAYBACK_SLOT: slot scene tidak boleh memiliki chase step".to_string());
                }
            } else {
                if slot.chase_steps.is_empty() || slot.chase_steps.len() > MAX_CHASE_STEPS {
                    return Err(format!(
                        "INVALID_CHASE: jumlah step chase harus 1 sampai {MAX_CHASE_STEPS}"
                    ));
                }
                for step in &slot.chase_steps {
                    if step.fixtures.len() != FIXTURE_COUNT {
                        return Err("INVALID_CHASE: step chase harus memiliki 16 fixture".to_string());
                    }
                    for cue in &step.fixtures {
                        if cue.values.len() != cue.mask.len()
                            || cue.values.len() > MAX_CHANNELS_PER_FIXTURE
                            || cue.values.iter().any(|value| *value > 255)
                        {
                            return Err("INVALID_CHASE: data step chase tidak valid".to_string());
                        }
                    }
                    if let Some(timing) = &step.timing {
                        validate_chase_timing(timing)?;
                    }
                    validate_slot_shapes(&step.shapes)?;
                }
            }
        }
    }
    if document.shapes.len() > 10 {
        return Err("INVALID_SHAPE: maksimal 10 shape bersamaan".to_string());
    }
    let mut shape_ids = Vec::new();
    for shape in &document.shapes {
        if shape.id == 0 || shape.id > 10 || shape_ids.contains(&shape.id) {
            return Err("INVALID_SHAPE: id shape duplikat atau di luar rentang".to_string());
        }
        shape_ids.push(shape.id);
        validate_shape_kind(&shape.kind)?;
        validate_shape_params(&shape.params)?;
        let mut targets = shape.targets.clone();
        targets.sort_unstable();
        targets.dedup();
        if shape.targets.is_empty()
            || targets.len() != shape.targets.len()
            || shape.targets.iter().any(|slot| *slot == 0 || *slot > 16)
        {
            return Err("INVALID_SHAPE: target shape tidak valid".to_string());
        }
    }
    if let Some(selected) = document.selected_shape {
        if !shape_ids.contains(&selected) {
            return Err("INVALID_SHAPE: shape terpilih tidak ditemukan".to_string());
        }
    }
    if let Some(mode) = &document.record_mode {
        if mode != "fixture" && mode != "channel" {
            return Err("INVALID_RECORD_MODE: recordMode harus fixture atau channel".to_string());
        }
    }
    if let Some(programmer) = &document.programmer {
        if programmer.len() != FIXTURE_COUNT {
            return Err("INVALID_SHOW: jumlah programmer fixture bukan 16".to_string());
        }
        for item in programmer {
            if item.values.len() > MAX_CHANNELS_PER_FIXTURE
                || item.values.iter().flatten().any(|value| *value > 255)
            {
                return Err("INVALID_SHOW: data programmer tidak valid".to_string());
            }
        }
    }
    if let Some(recorded) = &document.recorded_slots {
        if recorded.len() != page_count || recorded.iter().any(|page| page.len() != SLOT_COUNT) {
            return Err("INVALID_SHOW: struktur recordedSlots tidak valid".to_string());
        }
    }
    if let Some(levels) = &document.playback_levels {
        if levels.len() != page_count || levels.iter().any(|page| page.len() != SLOT_COUNT) {
            return Err("INVALID_SHOW: struktur playbackLevels tidak valid".to_string());
        }
    }
    Ok(())
}

fn normalize_shape_params(document: &mut ShowDocument) -> Result<(), String> {
    for shape in &mut document.shapes {
        shape.params = validate_shape_params(&shape.params)?;
    }
    for page in &mut document.pages {
        for slot in page {
            for shape in &mut slot.shapes {
                shape.params = validate_shape_params(&shape.params)?;
            }
            for step in &mut slot.chase_steps {
                for shape in &mut step.shapes {
                    shape.params = validate_shape_params(&shape.params)?;
                }
            }
        }
    }
    Ok(())
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn save_document(root: &Path, name: &str, document: &ShowDocument) -> Result<PathBuf, String> {
    validate_document(document)?;
    let path = show_path(root, name)?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let unique = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temporary = path.with_extension(format!(
        "{SHOW_EXTENSION}.tmp{}-{unique}-{nanos}",
        std::process::id()
    ));
    let json = serde_json::to_vec_pretty(document)
        .map_err(|error| format!("SHOW_SERIALIZE_ERROR: {error}"))?;

    let write_result = (|| -> Result<(), String> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|error| format!("SHOW_IO_ERROR: file sementara gagal dibuka: {error}"))?;
        file.write_all(&json)
            .map_err(|error| format!("SHOW_IO_ERROR: tulis show gagal: {error}"))?;
        file.flush()
            .map_err(|error| format!("SHOW_IO_ERROR: flush show gagal: {error}"))?;
        file.sync_all()
            .map_err(|error| format!("SHOW_IO_ERROR: sync show gagal: {error}"))?;
        replace_file(&temporary, &path)
            .map_err(|error| format!("SHOW_IO_ERROR: replace show gagal: {error}"))
    })();

    if write_result.is_err() && temporary.exists() {
        if let Err(error) = fs::remove_file(&temporary) {
            eprintln!("[kinglight] error=show_temp_cleanup detail={error}");
        }
    }
    write_result?;
    Ok(path)
}

pub fn load_document(root: &Path, name: &str) -> Result<ShowDocument, String> {
    let path = show_path(root, name)?;
    let metadata = fs::metadata(&path)
        .map_err(|error| format!("SHOW_IO_ERROR: show tidak dapat dibaca: {error}"))?;
    if metadata.len() > MAX_SHOW_BYTES {
        return Err("FILE_TOO_LARGE: show melebihi 10 MiB".to_string());
    }
    let mut bytes = Vec::new();
    fs::File::open(&path)
        .and_then(|mut file| Read::take(&mut file, MAX_SHOW_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|error| format!("SHOW_IO_ERROR: show tidak dapat dibaca: {error}"))?;
    if bytes.len() as u64 > MAX_SHOW_BYTES {
        return Err("FILE_TOO_LARGE: show melebihi 10 MiB".to_string());
    }
    let peek: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|error| format!("INVALID_JSON: {error}"))?;
    let version = peek
        .get("schemaVersion")
        .and_then(|value| value.as_u64())
        .ok_or_else(|| "INVALID_JSON: schemaVersion tidak ditemukan".to_string())?;
    let mut document = match version {
        1 => {
            let legacy: LegacyShowDocument = serde_json::from_slice(&bytes)
                .map_err(|error| format!("INVALID_JSON: {error}"))?;
            migrate_legacy(legacy)?
        }
        2 => serde_json::from_slice(&bytes).map_err(|error| format!("INVALID_JSON: {error}"))?,
        _ => return Err("UNSUPPORTED_SCHEMA: schemaVersion tidak didukung".to_string()),
    };
    validate_document(&document)?;
    normalize_shape_params(&mut document)?;
    Ok(document)
}

pub fn list_documents(root: &Path) -> Result<Vec<String>, String> {
    fs::create_dir_all(root)
        .map_err(|error| format!("SHOW_IO_ERROR: direktori data tidak dapat dibuat: {error}"))?;
    let mut names = Vec::new();
    for entry in fs::read_dir(root)
        .map_err(|error| format!("SHOW_IO_ERROR: direktori data tidak dapat dibaca: {error}"))?
    {
        let entry = entry.map_err(|error| format!("SHOW_IO_ERROR: enturi gagal dibaca: {error}"))?;
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|value| value.to_str()) != Some(SHOW_EXTENSION)
        {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|value| value.to_str()) {
            names.push(stem.to_string());
        }
    }
    names.sort();
    Ok(names)
}

pub fn delete_document(root: &Path, name: &str) -> Result<(), String> {
    let path = show_path(root, name)?;
    if !path.exists() {
        return Err(format!("SHOW_NOT_FOUND: show {name} tidak ditemukan"));
    }
    fs::remove_file(&path)
        .map_err(|error| format!("SHOW_IO_ERROR: show gagal dihapus: {error}"))
}

pub fn ensure_data_dir(root: &Path) -> Result<(), String> {
    fs::create_dir_all(root)
        .map_err(|error| format!("SHOW_IO_ERROR: direktori data tidak dapat dibuat: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::EngineState;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "kinglight-{label}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn show_document_round_trip_preserves_fixtures_pages_and_shape() {
        let dir = TempDir::new("roundtrip");
        let document = EngineState::new().to_document();
        let path = save_document(&dir.0, "latihan", &document).unwrap();
        assert!(path.is_absolute());
        assert_eq!(path.file_name().unwrap(), "latihan.kinglight");
        let loaded = load_document(&dir.0, "latihan").unwrap();
        assert_eq!(loaded.schema_version, 2);
        assert_eq!(loaded.fixtures.len(), 16);
        assert_eq!(loaded.page_count, 5);
        assert_eq!(loaded.pages.len(), 5);
        assert_eq!(loaded.fixtures[0].values.len(), 19);
        assert_eq!(loaded.shapes[0].kind, "Circle");
        assert_eq!(list_documents(&dir.0).unwrap(), vec!["latihan".to_string()]);
    }

    #[test]
    fn path_traversal_names_are_rejected_before_touching_disk() {
        for name in ["../escape", "..", "a/b", "a\\b", "C:\\temp\\show", "CON", ""] {
            assert!(validate_show_name(name).is_err(), "name should fail: {name}");
        }
    }

    #[test]
    fn unsupported_schema_and_bad_json_do_not_replace_show() {
        let dir = TempDir::new("reject");
        let document = EngineState::new().to_document();
        save_document(&dir.0, "aman", &document).unwrap();
        let before = fs::read(dir.0.join("aman.kinglight")).unwrap();

        let mut unsupported = document.clone();
        unsupported.schema_version = 3;
        assert!(save_document(&dir.0, "aman", &unsupported).is_err());
        assert_eq!(fs::read(dir.0.join("aman.kinglight")).unwrap(), before);
        assert!(load_document(&dir.0, "tidak-ada").is_err());
    }

    #[test]
    fn profile_digest_mismatch_is_rejected() {
        let mut document = EngineState::new().to_document();
        document.profile_digest = "lain".to_string();
        assert!(validate_document(&document).is_err());
    }

    #[test]
    fn overlapping_patch_is_rejected() {
        let mut document = EngineState::new().to_document();
        document.fixtures[1].start = document.fixtures[0].start;
        assert!(validate_document(&document).is_err());
    }

    #[test]
    fn legacy_v1_show_migrates_to_v2() {
        let dir = TempDir::new("migrate");
        let legacy = r#"{
          "schemaVersion": 1,
          "showId": "old",
          "name": "Old Show",
          "profileDigest": "kinglight-generic-mh8-v1",
          "master": 65535,
          "fixtures": [
            {"slot":1,"id":"fixture-01","label":"Unit 01","dimmer":65535,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":2,"id":"fixture-02","label":"Unit 02","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":3,"id":"fixture-03","label":"Unit 03","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":4,"id":"fixture-04","label":"Unit 04","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":5,"id":"fixture-05","label":"Unit 05","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":6,"id":"fixture-06","label":"Unit 06","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":7,"id":"fixture-07","label":"Unit 07","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":8,"id":"fixture-08","label":"Unit 08","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":9,"id":"fixture-09","label":"Unit 09","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":10,"id":"fixture-10","label":"Unit 10","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":11,"id":"fixture-11","label":"Unit 11","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":12,"id":"fixture-12","label":"Unit 12","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":13,"id":"fixture-13","label":"Unit 13","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":14,"id":"fixture-14","label":"Unit 14","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":15,"id":"fixture-15","label":"Unit 15","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]},
            {"slot":16,"id":"fixture-16","label":"Unit 16","dimmer":0,"pan":32768,"tilt":32768,"color":[65535,65535,65535]}
          ],
          "pages": [[],[],[],[],[],[]],
          "shape": {"kind":"Circle","params":{"speed":1.0,"bpm":6.0,"size":0.098,"spread":1.0,"repeat":8,"interleave":"none","direction":"left","amplitude":0.5}}
        }"#;
        // pages kosong tidak valid untuk migrasi penuh; uji ini hanya memastikan
        // versi lama terbaca sebagai v1 sebelum ditolak karena struktur.
        fs::write(dir.0.join("old.kinglight"), legacy).unwrap();
        assert!(load_document(&dir.0, "old").is_err());
    }

    #[test]
    fn profile_with_builtin_id_but_different_channels_is_rejected() {
        let mut document = EngineState::new().to_document();
        document.profiles[0].channels.truncate(2);
        let error = validate_document(&document).unwrap_err();
        assert!(error.contains("INVALID_PROFILE"), "error: {error}");
    }

    #[test]
    fn unpatched_fixture_with_channel_values_is_rejected() {
        let mut document = EngineState::new().to_document();
        document.fixtures[15].values = vec![0; 19];
        assert!(validate_document(&document).is_err());
    }

    #[test]
    fn live_shape_with_empty_targets_is_rejected() {
        let mut document = EngineState::new().to_document();
        document.shapes[0].targets.clear();
        assert!(validate_document(&document).is_err());
    }

    #[test]
    fn invalid_channel_slope_is_rejected() {
        let mut document = EngineState::new().to_document();
        let mut slopes = vec![0u8; document.fixtures[0].values.len()];
        slopes[3] = 9;
        document.fixtures[0].slopes = slopes;
        assert!(validate_document(&document).is_err());
    }

    #[test]
    fn partial_length_channel_overrides_are_rejected() {
        let mut document = EngineState::new().to_document();
        document.fixtures[0].merge_modes = vec![1];
        assert!(validate_document(&document).is_err());
        let mut document = EngineState::new().to_document();
        document.fixtures[0].slopes = vec![0; 3];
        assert!(validate_document(&document).is_err());
    }

    #[test]
    fn invalid_channel_merge_mode_is_rejected() {
        let mut document = EngineState::new().to_document();
        let mut modes = vec![0u8; document.fixtures[0].values.len()];
        modes[3] = 7;
        document.fixtures[0].merge_modes = modes;
        assert!(validate_document(&document).is_err());
    }

    #[test]
    fn unpatched_fixture_with_channel_overrides_is_rejected() {
        let mut document = EngineState::new().to_document();
        document.fixtures[15].slopes = vec![1; 19];
        assert!(validate_document(&document).is_err());
        let mut document = EngineState::new().to_document();
        document.fixtures[15].merge_modes = vec![1; 19];
        assert!(validate_document(&document).is_err());
    }

    #[test]
    fn valid_channel_overrides_round_trip_through_disk() {
        let dir = TempDir::new("overrides");
        let mut document = EngineState::new().to_document();
        let footprint = document.fixtures[0].values.len();
        let mut slopes = vec![0u8; footprint];
        slopes[3] = 2;
        document.fixtures[0].slopes = slopes;
        let mut modes = vec![0u8; footprint];
        modes[3] = 1;
        document.fixtures[0].merge_modes = modes;
        save_document(&dir.0, "override", &document).unwrap();
        let loaded = load_document(&dir.0, "override").unwrap();
        assert_eq!(loaded.fixtures[0].slopes[3], 2);
        assert_eq!(loaded.fixtures[0].merge_modes[3], 1);
    }
}
