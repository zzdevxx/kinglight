use serde::{Deserialize, Serialize};

/// Jenis kanal mengikuti fungsi, bukan nomor kanal. Nomor kanal hanya berarti
/// setelah dipetakan oleh profil fixture pada alamat patch tertentu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChannelKind {
    Dimmer,
    Pan,
    PanFine,
    Tilt,
    TiltFine,
    Red,
    Green,
    Blue,
    White,
    Amber,
    Uv,
    Cyan,
    Magenta,
    Yellow,
    ColorWheel,
    Gobo,
    GoboRotation,
    Prism,
    PrismRotation,
    Shutter,
    Zoom,
    Focus,
    Frost,
    Speed,
    Macro,
    Generic,
}

impl ChannelKind {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Dimmer => "dimmer",
            Self::Pan => "pan",
            Self::PanFine => "pan-fine",
            Self::Tilt => "tilt",
            Self::TiltFine => "tilt-fine",
            Self::Red => "red",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::White => "white",
            Self::Amber => "amber",
            Self::Uv => "uv",
            Self::Cyan => "cyan",
            Self::Magenta => "magenta",
            Self::Yellow => "yellow",
            Self::ColorWheel => "color-wheel",
            Self::Gobo => "gobo",
            Self::GoboRotation => "gobo-rotation",
            Self::Prism => "prism",
            Self::PrismRotation => "prism-rotation",
            Self::Shutter => "shutter",
            Self::Zoom => "zoom",
            Self::Focus => "focus",
            Self::Frost => "frost",
            Self::Speed => "speed",
            Self::Macro => "macro",
            Self::Generic => "generic",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "dimmer" | "intensity" => Some(Self::Dimmer),
            "pan" => Some(Self::Pan),
            "pan-fine" | "panfine" => Some(Self::PanFine),
            "tilt" => Some(Self::Tilt),
            "tilt-fine" | "tiltfine" => Some(Self::TiltFine),
            "red" | "r" => Some(Self::Red),
            "green" | "g" => Some(Self::Green),
            "blue" | "b" => Some(Self::Blue),
            "white" | "w" => Some(Self::White),
            "amber" | "a" => Some(Self::Amber),
            "uv" => Some(Self::Uv),
            "cyan" | "c" => Some(Self::Cyan),
            "magenta" | "m" => Some(Self::Magenta),
            "yellow" | "y" => Some(Self::Yellow),
            "color" | "color-wheel" => Some(Self::ColorWheel),
            "gobo" => Some(Self::Gobo),
            "gobo-rotation" | "gobo-rot" => Some(Self::GoboRotation),
            "prism" => Some(Self::Prism),
            "prism-rotation" | "prism-rot" => Some(Self::PrismRotation),
            "shutter" | "strobe" => Some(Self::Shutter),
            "zoom" => Some(Self::Zoom),
            "focus" => Some(Self::Focus),
            "frost" => Some(Self::Frost),
            "speed" => Some(Self::Speed),
            "macro" => Some(Self::Macro),
            "generic" => Some(Self::Generic),
            _ => None,
        }
    }

    /// Kanal yang menyumbang cahaya. Kanal ini memakai HTP antar playback dan
    /// diskalakan oleh master serta dipadamkan blackout.
    pub const fn is_intensity(self) -> bool {
        matches!(
            self,
            Self::Dimmer
                | Self::Red
                | Self::Green
                | Self::Blue
                | Self::White
                | Self::Amber
                | Self::Uv
                | Self::Cyan
                | Self::Magenta
                | Self::Yellow
        )
    }

    pub const fn is_movement(self) -> bool {
        matches!(self, Self::Pan | Self::PanFine | Self::Tilt | Self::TiltFine)
    }

    pub const fn is_color(self) -> bool {
        matches!(
            self,
            Self::Red
                | Self::Green
                | Self::Blue
                | Self::White
                | Self::Amber
                | Self::Uv
                | Self::Cyan
                | Self::Magenta
                | Self::Yellow
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProfileChannel {
    pub kind: ChannelKind,
    pub name: String,
    /// HTP bila kanal menyumbang intensitas. Gobo menjadi HTP pada profil yang
    /// tidak memiliki kanal dimmer, supaya fixture tetap padam saat scene turun.
    pub htp: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureProfile {
    pub id: String,
    pub name: String,
    pub channels: Vec<ProfileChannel>,
}

impl FixtureProfile {
    pub fn footprint(&self) -> usize {
        self.channels.len()
    }

    pub fn channel_offset(&self, kind: ChannelKind) -> Option<usize> {
        self.channels
            .iter()
            .position(|channel| channel.kind == kind)
    }

    fn build(id: &str, name: &str, spec: &[(ChannelKind, &str)]) -> Self {
        let has_dimmer = spec
            .iter()
            .any(|(kind, _)| *kind == ChannelKind::Dimmer);
        let channels = spec
            .iter()
            .map(|(kind, label)| ProfileChannel {
                kind: *kind,
                name: (*label).to_string(),
                htp: kind.is_intensity()
                    || (!has_dimmer
                        && matches!(kind, ChannelKind::Gobo | ChannelKind::GoboRotation)),
            })
            .collect();
        Self {
            id: id.to_string(),
            name: name.to_string(),
            channels,
        }
    }
}

pub const MH19_ID: &str = "mh19-video";
pub const PAR8_ID: &str = "par8";
pub const GEN16_ID: &str = "generic-16ch";
pub const GEN32_ID: &str = "generic-32ch";

/// Profil 19 kanal mengikuti urutan yang terbaca pada video acuan: Color,
/// Shutter, Dimmer, lalu kanal gerak dan warna. Kanal 4 sampai 19 tidak
/// terbaca di video dan ditetapkan sebagai susunan implementasi Kinglight.
fn moving_head_19() -> FixtureProfile {
    use ChannelKind::*;
    FixtureProfile::build(
        MH19_ID,
        "Moving Head 19CH",
        &[
            (ColorWheel, "Color"),
            (Shutter, "Shutter"),
            (Dimmer, "Dimmer"),
            (Pan, "Pan"),
            (PanFine, "Pan Fine"),
            (Tilt, "Tilt"),
            (TiltFine, "Tilt Fine"),
            (Red, "Red"),
            (Green, "Green"),
            (Blue, "Blue"),
            (White, "White"),
            (Gobo, "Gobo"),
            (GoboRotation, "Gobo Rot"),
            (Prism, "Prism"),
            (PrismRotation, "Prism Rot"),
            (Zoom, "Zoom"),
            (Focus, "Focus"),
            (Speed, "Speed"),
            (Macro, "Macro"),
        ],
    )
}

fn par_8() -> FixtureProfile {
    use ChannelKind::*;
    FixtureProfile::build(
        PAR8_ID,
        "LED PAR 8CH",
        &[
            (Dimmer, "Dimmer"),
            (Red, "Red"),
            (Green, "Green"),
            (Blue, "Blue"),
            (White, "White"),
            (Shutter, "Shutter"),
            (Macro, "Macro"),
            (Speed, "Speed"),
        ],
    )
}

fn generic_16() -> FixtureProfile {
    use ChannelKind::*;
    FixtureProfile::build(
        GEN16_ID,
        "Generic 16CH",
        &[
            (Dimmer, "Dimmer"),
            (Pan, "Pan"),
            (PanFine, "Pan Fine"),
            (Tilt, "Tilt"),
            (TiltFine, "Tilt Fine"),
            (Red, "Red"),
            (Green, "Green"),
            (Blue, "Blue"),
            (White, "White"),
            (Gobo, "Gobo"),
            (GoboRotation, "Gobo Rot"),
            (Prism, "Prism"),
            (Shutter, "Shutter"),
            (Zoom, "Zoom"),
            (Focus, "Focus"),
            (Speed, "Speed"),
        ],
    )
}

fn generic_32() -> FixtureProfile {
    use ChannelKind::*;
    FixtureProfile::build(
        GEN32_ID,
        "Generic 32CH",
        &[
            (Dimmer, "Dimmer"),
            (Shutter, "Shutter"),
            (Shutter, "Strobe"),
            (Pan, "Pan"),
            (PanFine, "Pan Fine"),
            (Tilt, "Tilt"),
            (TiltFine, "Tilt Fine"),
            (Speed, "Speed"),
            (ColorWheel, "Color"),
            (Red, "Red"),
            (Green, "Green"),
            (Blue, "Blue"),
            (White, "White"),
            (Amber, "Amber"),
            (Uv, "UV"),
            (Cyan, "Cyan"),
            (Magenta, "Magenta"),
            (Yellow, "Yellow"),
            (Gobo, "Gobo 1"),
            (GoboRotation, "Gobo 1 Rot"),
            (Gobo, "Gobo 2"),
            (GoboRotation, "Gobo 2 Rot"),
            (Prism, "Prism"),
            (PrismRotation, "Prism Rot"),
            (Frost, "Frost"),
            (Zoom, "Zoom"),
            (Focus, "Focus"),
            (Macro, "Macro"),
            (Generic, "Effect"),
            (Generic, "Effect Speed"),
            (Generic, "Reset"),
            (Generic, "Lamp"),
        ],
    )
}

pub fn builtin_profiles() -> Vec<FixtureProfile> {
    vec![moving_head_19(), par_8(), generic_16(), generic_32()]
}

pub fn default_profile_id() -> &'static str {
    MH19_ID
}

pub fn find_profile(id: &str) -> Option<FixtureProfile> {
    builtin_profiles().into_iter().find(|profile| profile.id == id)
}

pub fn validate_profile(profile: &FixtureProfile) -> Result<(), String> {
    if profile.id.trim().is_empty() || profile.name.trim().is_empty() {
        return Err("INVALID_PROFILE: identitas profil kosong".to_string());
    }
    if profile.channels.is_empty() || profile.channels.len() > 32 {
        return Err("INVALID_PROFILE: footprint profil harus 1..32 kanal".to_string());
    }
    if profile
        .channels
        .iter()
        .any(|channel| channel.name.trim().is_empty())
    {
        return Err("INVALID_PROFILE: nama kanal kosong".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_profiles_have_unique_ids_and_valid_footprints() {
        let profiles = builtin_profiles();
        let mut ids: Vec<&str> = profiles.iter().map(|profile| profile.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), profiles.len());
        for profile in &profiles {
            validate_profile(profile).unwrap();
        }
    }

    #[test]
    fn moving_head_profile_matches_video_header_order() {
        let profile = find_profile(MH19_ID).unwrap();
        assert_eq!(profile.footprint(), 19);
        assert_eq!(profile.channels[0].name, "Color");
        assert_eq!(profile.channels[1].name, "Shutter");
        assert_eq!(profile.channels[2].name, "Dimmer");
        assert_eq!(profile.channels[2].kind, ChannelKind::Dimmer);
        assert!(profile.channels[2].htp);
    }

    #[test]
    fn gobo_is_htp_only_when_profile_has_no_dimmer() {
        let par = find_profile(PAR8_ID).unwrap();
        assert!(par.channels[0].htp);
        let head = find_profile(MH19_ID).unwrap();
        let gobo = head
            .channels
            .iter()
            .find(|channel| channel.kind == ChannelKind::Gobo)
            .unwrap();
        assert!(!gobo.htp);
    }

    #[test]
    fn channel_kind_round_trips_through_id() {
        for kind in [
            ChannelKind::Dimmer,
            ChannelKind::PanFine,
            ChannelKind::ColorWheel,
            ChannelKind::GoboRotation,
        ] {
            assert_eq!(ChannelKind::parse(kind.id()), Some(kind));
        }
    }
}
