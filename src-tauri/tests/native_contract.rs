use std::collections::HashSet;

use kinglight_lib::engine::{
    shape_values_for, validate_shape_kind, validate_shape_params, Engine, EngineState, SHAPE_KINDS,
};
use kinglight_lib::model::{
    ChaseOptions, ChaseTiming, EncoderMode, Interleave, OutputStatusCore, RecordMode,
    SceneTiming, ShapeDirection, ShapeParams,
};
use kinglight_lib::profile::{find_profile, MH19_ID, PAR8_ID};
use kinglight_lib::storage::{validate_document, ShowDocument};

fn output() -> OutputStatusCore {
    OutputStatusCore::default()
}

fn act<F>(engine: &Engine, change: F)
where
    F: FnOnce(&mut EngineState) -> Result<(), String>,
{
    engine.mutate(&output(), change).expect("mutate should succeed");
}

fn params(speed: f64) -> ShapeParams {
    ShapeParams {
        speed,
        bpm: None,
        size: 0.4,
        spread: 0.04,
        repeat: 1,
        interleave: Interleave::None,
        direction: ShapeDirection::Left,
        amplitude: 0.4,
    }
}

fn selected_and_edited(engine: &Engine) {
    act(engine, |state| state.toggle_fixture(1));
    act(engine, |state| state.set_channel_fader(3, 123));
    act(engine, |state| state.set_channel_fader(8, 60));
}

#[test]
fn startup_has_twelve_patched_fan_and_four_unpatched_tail() {
    let frame = Engine::new().snapshot(&output());
    assert_eq!(frame.fixtures.len(), 16);
    assert_eq!(frame.master, u16::MAX);
    assert_eq!(frame.page_count, 5);
    assert_eq!(frame.playback_levels, vec![0u16; 16]);
    assert_eq!(frame.recorded_slots, vec![false; 16]);
    assert!(!frame.programmer_active);
    assert!(!frame.output.armed);
    assert_eq!(frame.channel_values.len(), 32);
    assert_eq!(frame.fader_labels.len(), 16);
    assert_eq!(frame.fader_values.len(), 16);
    let shapes = &frame.shapes;
    assert_eq!(shapes.len(), 1);
    assert_eq!(shapes[0].kind, "Circle");
    assert_eq!(shapes[0].params.bpm, Some(6.0));
    assert!(!shapes[0].playing);

    for fixture in &frame.fixtures[..12] {
        assert!(fixture.patched);
        assert!(fixture.dimmer > 0.99);
        assert!(fixture.pan > 0.05 && fixture.pan < 0.95);
        assert_eq!(fixture.color, [1.0, 1.0, 1.0]);
    }
    for fixture in &frame.fixtures[12..] {
        assert!(!fixture.patched);
        assert_eq!(fixture.dimmer, 0.0);
    }
    let patch = &frame.patches;
    assert_eq!(patch.len(), 16);
    assert_eq!(patch[0].footprint, 19);
    assert_eq!(patch[0].start, 1);
    assert_eq!(patch[11].end, 228);
    assert!(patch[..12].iter().all(|item| item.patched));
    assert!(patch[12..].iter().all(|item| !item.patched));
    assert!(frame.fixtures.iter().all(|fixture| !fixture.selected));
}

#[test]
fn console_action_rejects_unknown_actions_and_out_of_range_slots() {
    let mut state = EngineState::new();
    assert!(state.console_action("bogus", None, None).is_err());
    assert!(state.console_action("record", Some(0), None).is_err());
    assert!(state.console_action("record", Some(17), None).is_err());
    assert!(state.console_action("include", None, None).is_err());
    assert!(state.console_action("copy", Some(2), Some(0)).is_err());
    assert!(state.console_action("move", Some(2), Some(17)).is_err());
    assert!(state.console_action("copy", Some(2), None).is_err());
    assert!(state.console_action("off", Some(2), None).is_ok());
}

#[test]
fn record_include_copy_move_delete_and_clear_keep_slot_integrity() {
    let engine = Engine::new();
    selected_and_edited(&engine);
    let edited = engine.snapshot(&output());
    assert!(edited.programmer_active);
    assert_eq!(edited.fixtures[0].dimmer, 123.0 / 255.0);
    assert_eq!(edited.channel_values[2], 123);
    assert!(edited.fader_edits[2]);

    act(&engine, |state| state.console_action("record", Some(3), None));
    let recorded = engine.snapshot(&output());
    assert!(recorded.recorded_slots[2]);

    act(&engine, |state| state.console_action("clear", None, None));
    let cleared = engine.snapshot(&output());
    assert!(!cleared.programmer_active);
    assert!(cleared.fixtures.iter().all(|fixture| !fixture.selected));

    act(&engine, |state| state.console_action("include", Some(3), None));
    act(&engine, |state| state.toggle_fixture(1));
    let included = engine.snapshot(&output());
    assert!(included.programmer_active);
    assert_eq!(included.channel_values[2], 123);

    act(&engine, |state| state.console_action("copy", Some(4), Some(3)));
    act(&engine, |state| state.console_action("move", Some(5), Some(4)));
    let copied = engine.snapshot(&output());
    assert!(copied.recorded_slots[2]);
    assert!(!copied.recorded_slots[3]);
    assert!(copied.recorded_slots[4]);

    act(&engine, |state| state.console_action("delete", Some(5), None));
    let deleted = engine.snapshot(&output());
    assert!(!deleted.recorded_slots[4]);
}

#[test]
fn record_by_channel_only_replays_touched_channels() {
    let engine = Engine::new();
    act(&engine, |state| {
        state.set_record_mode(RecordMode::Channel);
        Ok(())
    });
    selected_and_edited(&engine);
    act(&engine, |state| state.console_action("record", Some(1), None));
    let recorded = engine.snapshot(&output());
    assert_eq!(recorded.playback_kinds[0], "scene");
    act(&engine, |state| state.console_action("clear", None, None));
    act(&engine, |state| state.set_playback(1, u16::MAX));

    let active = engine.snapshot(&output());
    assert_eq!(active.fixtures[0].dimmer, 123.0 / 255.0);
    assert_eq!(active.fixtures[0].color[0], 60.0 / 255.0);
    // Kanal yang tidak tersentuh tetap memakai nilai dasar fixture.
    assert_eq!(active.fixtures[0].color[1], 1.0);
    act(&engine, |state| state.set_playback(1, 0));
    let stopped = engine.snapshot(&output());
    assert_eq!(stopped.fixtures[0].dimmer, 1.0);
}

#[test]
fn record_by_fixture_replays_every_channel_of_changed_fixture() {
    let engine = Engine::new();
    act(&engine, |state| {
        state.set_record_mode(RecordMode::Fixture);
        Ok(())
    });
    selected_and_edited(&engine);
    act(&engine, |state| state.console_action("record", Some(1), None));
    act(&engine, |state| state.console_action("clear", None, None));

    // Ubah programmer sesudah record: scene harus memutar nilai tersimpan.
    act(&engine, |state| state.toggle_fixture(1));
    act(&engine, |state| state.set_channel_fader(8, 255));
    act(&engine, |state| state.console_action("clear", None, None));
    act(&engine, |state| state.set_playback(1, u16::MAX));
    let active = engine.snapshot(&output());
    assert_eq!(active.fixtures[0].color[0], 60.0 / 255.0);
}

#[test]
fn merge_keeps_old_channels_and_replace_overwrites_them() {
    let engine = Engine::new();
    act(&engine, |state| {
        state.set_record_mode(RecordMode::Channel);
        Ok(())
    });
    act(&engine, |state| state.toggle_fixture(1));
    act(&engine, |state| state.set_channel_fader(3, 100));
    act(&engine, |state| state.console_action("record", Some(1), None));
    act(&engine, |state| state.console_action("clear", None, None));

    act(&engine, |state| state.toggle_fixture(1));
    act(&engine, |state| state.set_channel_fader(8, 200));
    act(&engine, |state| state.console_action("merge", Some(1), None));
    act(&engine, |state| state.console_action("clear", None, None));
    act(&engine, |state| state.set_playback(1, u16::MAX));
    let merged = engine.snapshot(&output());
    assert_eq!(merged.fixtures[0].dimmer, 100.0 / 255.0);
    assert_eq!(merged.fixtures[0].color[0], 200.0 / 255.0);

    act(&engine, |state| state.set_playback(1, 0));
    act(&engine, |state| state.toggle_fixture(1));
    act(&engine, |state| state.set_channel_fader(8, 30));
    act(&engine, |state| state.console_action("replace", Some(1), None));
    act(&engine, |state| state.console_action("clear", None, None));
    act(&engine, |state| state.set_playback(1, u16::MAX));
    let replaced = engine.snapshot(&output());
    assert_eq!(replaced.fixtures[0].color[0], 30.0 / 255.0);
    assert_eq!(replaced.fixtures[0].dimmer, 1.0);
}

#[test]
fn patch_changes_dmx_range_and_rejects_overlap() {
    let engine = Engine::new();
    act(&engine, |state| state.clear_patch(1));
    let cleared = engine.snapshot(&output());
    assert!(!cleared.patches[0].patched);

    for slot in 2..=16u8 {
        act(&engine, |state| state.clear_patch(slot));
    }
    assert!(engine
        .mutate(&output(), |state| state.apply_patch(1, MH19_ID, 210))
        .is_ok());
    act(&engine, |state| state.toggle_fixture(1));
    let patched = engine.snapshot(&output());
    assert_eq!(patched.patches[0].start, 210);
    assert_eq!(patched.patches[0].end, 228);
    assert_eq!(patched.patches[0].footprint, 19);
    assert_eq!(patched.channel_rows[0].address, 210);
    assert_eq!(patched.channel_rows[0].name, "Color");

    assert!(engine
        .mutate(&output(), |state| state.apply_patch(2, MH19_ID, 210))
        .is_err());
    assert!(engine
        .mutate(&output(), |state| state.apply_patch(1, MH19_ID, 240))
        .is_err());
    assert!(engine
        .mutate(&output(), |state| state.apply_patch(1, "tidak-ada", 1))
        .is_err());

    assert!(engine
        .mutate(&output(), |state| state.apply_patch(2, PAR8_ID, 300))
        .is_err());
    assert!(engine
        .mutate(&output(), |state| state.apply_patch(2, PAR8_ID, 240))
        .is_ok());
    let eight = engine.snapshot(&output());
    assert_eq!(eight.patches[1].footprint, 8);
    assert_eq!(eight.patches[1].end, 247);
}

#[test]
fn channel_faders_follow_patched_footprint() {
    let engine = Engine::new();
    act(&engine, |state| state.toggle_fixture(3));
    act(&engine, |state| state.set_channel_fader(3, 255));
    act(&engine, |state| state.set_channel_fader(4, 255));
    let frame = engine.snapshot(&output());
    assert!((frame.fixtures[2].dimmer - 1.0).abs() < 0.01);
    assert!(frame.fixtures[2].pan > 0.99);
    assert_eq!(frame.channel_values[2], u8::MAX);
    assert_eq!(frame.channel_values[3], u8::MAX);

    for channel in [33u16, 0] {
        assert!(engine
            .mutate(&output(), |state| state.set_channel_fader(channel, 1_000))
            .is_err());
    }
    assert!(engine
        .mutate(&output(), |state| state.set_channel_fader(19, 100))
        .is_ok());
    assert!(engine
        .mutate(&output(), |state| state.set_channel_fader(20, 100))
        .is_err());
}

#[test]
fn unpatched_fixture_rejects_channel_writes() {
    let engine = Engine::new();
    act(&engine, |state| state.clear_patch(16));
    act(&engine, |state| state.toggle_fixture(16));
    assert!(engine
        .mutate(&output(), |state| state.set_channel_fader(3, 10))
        .is_err());
}

#[test]
fn encoder_delta_is_one_tick_and_scaled_once_by_mode() {
    let engine = Engine::new();
    act(&engine, |state| state.toggle_fixture(1));
    let before = engine.snapshot(&output()).fixtures[0].pan;

    act(&engine, |state| {
        state.encoder_tick("a", 1, EncoderMode::Normal)
    });
    let normal = engine.snapshot(&output()).fixtures[0].pan;
    act(&engine, |state| state.encoder_tick("a", 1, EncoderMode::Fine));
    let fine = engine.snapshot(&output()).fixtures[0].pan;
    act(&engine, |state| state.encoder_tick("a", -1, EncoderMode::Ultra));
    let ultra = engine.snapshot(&output()).fixtures[0].pan;

    assert!((normal - before - 1024.0 / 65_535.0).abs() < 1e-6);
    assert!((fine - normal - 128.0 / 65_535.0).abs() < 1e-6);
    assert!((ultra - fine + 16.0 / 65_535.0).abs() < 1e-6);
}

#[test]
fn encoder_mode_only_does_not_touch_programmer_or_shape_motion() {
    let engine = Engine::new();
    act(&engine, |state| state.apply_shape("PanSwing", params(1.0)));
    act(&engine, |state| Ok(state.shape_play(true)));
    engine.advance(100);
    let before = engine.snapshot(&output());
    assert!(!before.programmer_active);

    act(&engine, |state| state.encoder_tick("a", 0, EncoderMode::Fine));
    let after_mode = engine.snapshot(&output());
    assert_eq!(after_mode.encoder_mode, EncoderMode::Fine);
    assert!(!after_mode.programmer_active);
    assert_eq!(after_mode.dmx[..128], before.dmx[..128]);

    engine.advance(100);
    let after_motion = engine.snapshot(&output());
    assert_ne!(after_motion.dmx[..128], after_mode.dmx[..128]);
}

#[test]
fn shape_kinds_cover_four_categories_with_real_effects() {
    assert_eq!(SHAPE_KINDS.len(), 11);
    for kind in ["Dimmer", "RGB", "Color"] {
        assert!(validate_shape_kind(kind).is_ok());
    }
    assert!(validate_shape_kind("Triangle").is_err());

    let engine = Engine::new();
    let base = engine.snapshot(&output());
    act(&engine, |state| state.apply_shape("Dimmer", params(1.0)));
    act(&engine, |state| Ok(state.shape_play(true)));
    let dimmer = engine.snapshot(&output());
    assert!(dimmer.shapes[0].playing);
    assert_ne!(dimmer.dmx[2], base.dmx[2]);
    assert!(dimmer.fixtures[0].dimmer < 1.0);

    act(&engine, |state| state.apply_shape("RGB", params(1.0)));
    let rgb = engine.snapshot(&output());
    assert_ne!(rgb.dmx[7], dimmer.dmx[7]);

    act(&engine, |state| state.apply_shape("Color", params(1.0)));
    let color = engine.snapshot(&output());
    assert_ne!(color.dmx[7], rgb.dmx[7]);
}

#[test]
fn shape_parameter_edits_keep_phase_and_kind_change_resets_it() {
    let engine = Engine::new();
    act(&engine, |state| state.apply_shape("Circle", params(1.0)));
    act(&engine, |state| Ok(state.shape_play(true)));
    engine.advance(100);
    let before_phase = engine.shape_phase_ms();
    let before = engine.snapshot(&output());

    act(&engine, |state| state.apply_shape("Circle", params(2.0)));
    let after_params = engine.snapshot(&output());
    assert_eq!(engine.shape_phase_ms(), before_phase);
    assert_eq!(after_params.shapes[0].kind, "Circle");
    assert_eq!(after_params.shapes[0].params.speed, 2.0);

    act(&engine, |state| state.apply_shape("Figure8", params(2.0)));
    let after_kind = engine.snapshot(&output());
    assert_eq!(engine.shape_phase_ms(), 0);
    assert_ne!(after_kind.dmx[..128], before.dmx[..128]);
}

#[test]
fn up_to_ten_shapes_run_in_parallel_with_independent_phase() {
    let engine = Engine::new();
    for _ in 0..9 {
        act(&engine, |state| {
            state.add_shape("PanSwing", params(1.0)).map(|_| ())
        });
    }
    let full = engine.snapshot(&output());
    assert_eq!(full.shapes.len(), 10);
    assert!(full.shapes.iter().all(|shape| !shape.playing));

    assert!(engine
        .mutate(&output(), |state| state.add_shape("Dimmer", params(1.0)).map(|_| ()))
        .is_err());

    act(&engine, |state| state.shape_play_id(1, true).map_err(|error| error));
    act(&engine, |state| state.shape_play_id(2, true));
    engine.advance(250);
    assert_ne!(engine.shape_phase_for(1), 0);
    assert_eq!(engine.shape_phase_for(1), engine.shape_phase_for(2));

    act(&engine, |state| state.delete_shape(2));
    let trimmed = engine.snapshot(&output());
    assert_eq!(trimmed.shapes.len(), 9);
    assert!(trimmed.shapes.iter().all(|shape| shape.id != 2));
}

#[test]
fn spread_distributes_phase_and_repeat_does_not_change_temporal_rate() {
    let mut wide = params(1.0);
    wide.spread = 1.0;
    wide.bpm = Some(6.0);
    let first = shape_values_for("PanSwing", &wide, 500, 0, 12);
    let second = shape_values_for("PanSwing", &wide, 500, 1, 12);
    assert_ne!(first, second);

    let mut repeated = wide.clone();
    repeated.repeat = 8;
    for phase in [0u128, 250, 500, 750, 1_000] {
        assert_eq!(
            shape_values_for("PanSwing", &wide, phase, 0, 12),
            shape_values_for("PanSwing", &repeated, phase, 0, 12)
        );
    }
    assert_ne!(
        shape_values_for("PanSwing", &wide, 500, 1, 12),
        shape_values_for("PanSwing", &repeated, 500, 1, 12)
    );

    let engine = Engine::new();
    let base = engine.snapshot(&output());
    act(&engine, |state| state.toggle_fixture(5));
    act(&engine, |state| state.toggle_fixture(9));
    act(&engine, |state| state.apply_shape("PanSwing", wide));
    act(&engine, |state| Ok(state.shape_play(true)));
    engine.advance(500);
    let frame = engine.snapshot(&output());
    assert_ne!(frame.fixtures[4].pan, frame.fixtures[8].pan);
    assert_eq!(frame.fixtures[0].pan, base.fixtures[0].pan);
    assert_eq!(frame.fixtures[1].pan, base.fixtures[1].pan);
}

#[test]
fn circle_two_way_distributes_spread_without_changing_bpm() {
    let mut video = params(1.0);
    video.bpm = Some(6.0);
    video.size = 25.0 / 255.0;
    video.spread = 1.0;
    video.repeat = 8;
    video.interleave = Interleave::None;
    let validated = validate_shape_params(&video).expect("video shape is valid");
    assert_eq!(validated.bpm, Some(6.0));

    let positions: HashSet<(u16, u16)> = (0..16)
        .map(|index| shape_values_for("CircleTwoWay", &validated, 0, index, 16))
        .collect();
    assert!(positions.len() >= 6, "expected distributed fixtures");

    let mut no_repeat = validated.clone();
    no_repeat.repeat = 1;
    for phase in [0u128, 250, 500, 750] {
        assert_eq!(
            shape_values_for("CircleTwoWay", &validated, phase, 0, 16),
            shape_values_for("CircleTwoWay", &no_repeat, phase, 0, 16)
        );
    }
}

#[test]
fn repeat_zero_is_accepted_and_produces_finite_output() {
    let mut zero = params(1.0);
    zero.spread = 1.0;
    zero.repeat = 0;
    let validated = validate_shape_params(&zero).expect("repeat 0 is valid");
    assert_eq!(validated.repeat, 0);

    let first = shape_values_for("PanSwing", &validated, 500, 0, 12);
    let second = shape_values_for("PanSwing", &validated, 500, 1, 12);
    assert_eq!(first, second);
    let pan = f64::from(first.0) / f64::from(u16::MAX);
    let tilt = f64::from(first.1) / f64::from(u16::MAX);
    assert!(pan.is_finite() && (0.0..=1.0).contains(&pan));
    assert!(tilt.is_finite() && (0.0..=1.0).contains(&tilt));

    let engine = Engine::new();
    act(&engine, |state| state.apply_shape("PanSwing", zero));
    act(&engine, |state| Ok(state.shape_play(true)));
    engine.advance(250);
    let frame = engine.snapshot(&output());
    let stored = &frame.shapes[0];
    assert_eq!(stored.params.repeat, 0);
    assert_eq!(frame.dmx.len(), 512);
    assert!(!frame.programmer_active);
}

#[test]
fn shape_targets_are_captured_from_selection_at_start() {
    let engine = Engine::new();
    act(&engine, |state| state.toggle_fixture(1));
    act(&engine, |state| state.apply_shape("PanSwing", params(1.0)));
    act(&engine, |state| Ok(state.shape_play(true)));
    let before = engine.snapshot(&output());
    assert_eq!(before.shapes[0].targets, vec![1]);
    act(&engine, |state| state.toggle_fixture(2));
    engine.advance(250);
    let after = engine.snapshot(&output());
    assert_ne!(after.fixtures[0].pan, before.fixtures[0].pan);
    assert_eq!(after.fixtures[1].pan, before.fixtures[1].pan);
}

#[test]
fn flash_sets_and_restores_playback_level() {
    let engine = Engine::new();
    selected_and_edited(&engine);
    act(&engine, |state| state.console_action("record", Some(2), None));
    act(&engine, |state| state.console_action("clear", None, None));

    assert!(engine
        .mutate(&output(), |state| state.set_flash(2, true))
        .is_ok());
    let flashed = engine.snapshot(&output());
    assert_eq!(flashed.playback_levels[1], u16::MAX);
    assert!(flashed.output.playing);

    act(&engine, |state| state.set_flash(2, false));
    let released = engine.snapshot(&output());
    assert_eq!(released.playback_levels[1], 0);
    assert!(engine
        .mutate(&output(), |state| state.set_flash(3, true))
        .is_err());
}

#[test]
fn showfile_roundtrip_preserves_patch_scene_shapes_and_record_mode() {
    let engine = Engine::new();
    act(&engine, |state| {
        state.set_record_mode(RecordMode::Fixture);
        Ok(())
    });
    selected_and_edited(&engine);
    act(&engine, |state| state.console_action("record", Some(6), None));
    act(&engine, |state| {
        state.add_shape("Dimmer", params(2.0)).map(|_| ())
    });
    act(&engine, |state| state.shape_play_id(2, true));

    let document = engine.document();
    assert_eq!(document.schema_version, 2);
    assert!(validate_document(&document).is_ok());
    assert_eq!(document.page_count, 5);
    assert_eq!(document.shapes.len(), 2);
    assert_eq!(document.record_mode.as_deref(), Some("fixture"));
    assert!(document.recorded_slots.as_ref().unwrap()[0][5]);
    assert!(document.fixtures[0].values.len() == 19);

    let json = serde_json::to_string(&document).unwrap();
    let loaded: ShowDocument = serde_json::from_str(&json).unwrap();
    assert!(validate_document(&loaded).is_ok());
    let restored = Engine::new();
    restored.replace_show(&loaded).expect("show replaces state");
    let frame = restored.snapshot(&output());
    assert_eq!(frame.record_mode, "fixture");
    assert_eq!(frame.shapes.len(), 2);
    assert_eq!(frame.patches[0].footprint, 19);
    assert!(frame.recorded_slots[5]);
}

#[test]
fn six_page_show_and_five_page_show_are_both_valid() {
    let engine = Engine::new();
    act(&engine, |state| state.set_page_count(6).map(|_| ()));
    let six = engine.snapshot(&output());
    assert_eq!(six.page_count, 6);
    assert_eq!(six.playback_levels.len(), 16);
    assert!(engine
        .mutate(&output(), |state| state.set_page(6))
        .is_ok());

    let document = engine.document();
    assert!(validate_document(&document).is_ok());
    let restored = Engine::new();
    restored.replace_show(&document).unwrap();
    assert_eq!(restored.snapshot(&output()).page_count, 6);

    assert!(engine
        .mutate(&output(), |state| state.set_page_count(4).map(|_| ()))
        .is_err());
}

#[test]
fn showfile_roundtrip_preserves_chase_steps_and_timings() {
    let engine = Engine::new();
    act(&engine, |state| {
        state.toggle_fixture(1)?;
        state.set_channel_fader(3, 100)?;
        state.record_chase_step(1)?;
        state.console_action("clear", None, None)?;
        state.toggle_fixture(1)?;
        state.set_channel_fader(3, 200)?;
        state.record_chase_step(1)?;
        state.console_action("clear", None, None)?;
        state.set_chase_timing(
            1,
            ChaseTiming {
                hw_ms: 100,
                hf_ms: 200,
                lw_ms: 0,
                lf_ms: 1000,
                link: false,
            },
            ChaseOptions {
                loop_playback: false,
                skip_first: 2,
            },
        )?;
        state.set_chase_step_timing(
            1,
            2,
            Some(ChaseTiming {
                hw_ms: 0,
                hf_ms: 0,
                lw_ms: 0,
                lf_ms: 250,
                link: true,
            }),
        )?;
        state.set_scene_timing(
            2,
            SceneTiming {
                mode: 1,
                hw_ms: 10,
                hf_ms: 300,
                lw_ms: 20,
                lf_ms: 400,
            },
        )
    });

    let document = engine.document();
    assert!(validate_document(&document).is_ok());
    let slot = &document.pages[0][0];
    assert_eq!(slot.kind, "chase");
    assert_eq!(slot.chase_steps.len(), 2);
    assert_eq!(slot.chase_steps[0].fixtures[0].values[2], 100);
    assert_eq!(slot.chase_steps[1].fixtures[0].values[2], 200);
    assert_eq!(slot.chase_steps[1].timing.as_ref().unwrap().lf_ms, 250);

    let json = serde_json::to_string(&document).unwrap();
    let loaded: ShowDocument = serde_json::from_str(&json).unwrap();
    assert!(validate_document(&loaded).is_ok());
    let restored = Engine::new();
    restored.replace_show(&loaded).expect("show replaces state");
    let frame = restored.snapshot(&output());
    assert_eq!(frame.playback_kinds[0], "chase");
    assert_eq!(frame.chases.len(), 1);
    let chase = &frame.chases[0];
    assert_eq!(chase.slot, 1);
    assert_eq!(chase.steps, 2);
    assert!(!chase.timing.link);
    assert_eq!(chase.timing.lf_ms, 1000);
    assert!(!chase.options.loop_playback);
    assert_eq!(chase.options.skip_first, 2);
    // step_timing pada snapshot adalah waktu step yang sedang berjalan; step pertama memakai waktu global.
    assert!(chase.step_timing.is_none());
    assert_eq!(frame.timings[1].mode, 1);
    assert_eq!(frame.timings[1].hf_ms, 300);
}

#[test]
fn showfile_roundtrip_preserves_slot_shapes_and_playback_params() {
    let engine = Engine::new();
    act(&engine, |state| {
        state.toggle_fixture(1)?;
        state.set_channel_fader(3, 100)?;
        let id = state.add_shape("Circle", params(1.0))?;
        state.shapes.last_mut().unwrap().targets = vec![0];
        state.shape_play_id(id, true)?;
        state.console_action("record", Some(2), None)?;
        state.set_slot_shape_playback(2, 0, true, false)
    });

    let document = engine.document();
    assert!(validate_document(&document).is_ok());
    assert_eq!(document.pages[0][1].shapes.len(), 1);
    assert_eq!(document.pages[0][1].shapes[0].kind, "Circle");
    assert!(document.pages[0][1].shapes[0].size_static);
    assert!(!document.pages[0][1].shapes[0].speed_static);

    let json = serde_json::to_string(&document).unwrap();
    let loaded: ShowDocument = serde_json::from_str(&json).unwrap();
    assert!(validate_document(&loaded).is_ok());
    let restored = Engine::new();
    restored.replace_show(&loaded).expect("show replaces state");
    let frame = restored.snapshot(&output());
    assert_eq!(frame.slot_shapes.len(), 1);
    assert_eq!(frame.slot_shapes[0].slot, 2);
    assert_eq!(frame.slot_shapes[0].kind, "Circle");
    assert!(frame.slot_shapes[0].size_static);
}

#[test]
fn profile_catalog_lookup_is_stable() {
    let head = find_profile(MH19_ID).expect("MH19 ada");
    assert_eq!(head.footprint(), 19);
    let par = find_profile(PAR8_ID).expect("PAR8 ada");
    assert_eq!(par.footprint(), 8);
    assert!(find_profile("tidak-ada").is_none());
}
