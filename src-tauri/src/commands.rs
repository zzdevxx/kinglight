use std::sync::Arc;

use tauri::ipc::Channel;
use tauri::State;

use crate::engine::{EngineState, FrameBundle};
use crate::model::{
    ChaseOptions, ChaseTiming, EncoderMode, FrameSnapshot, RecordMode, SceneTiming, ShapeParams,
};
use crate::profile::{builtin_profiles, FixtureProfile};
use crate::storage;
use crate::Runtime;

async fn mutate<F>(state: &State<'_, Arc<Runtime>>, change: F) -> Result<FrameSnapshot, String>
where
    F: FnOnce(&mut EngineState) -> Result<(), String>,
{
    let output_state = state.status().await;
    state.engine().mutate(&output_state, change)
}

#[tauri::command]
pub async fn subscribe_frames(
    state: State<'_, Arc<Runtime>>,
    on_frame: Channel<FrameSnapshot>,
) -> Result<(), String> {
    state.subscribe(on_frame).await;
    Ok(())
}

#[tauri::command]
pub async fn get_snapshot(state: State<'_, Arc<Runtime>>) -> Result<FrameSnapshot, String> {
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn select_fixture(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.toggle_fixture(slot)).await
}

#[tauri::command]
pub async fn set_group(state: State<'_, Arc<Runtime>>, group: u8) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.set_group(group)).await
}

#[tauri::command]
pub async fn set_page(state: State<'_, Arc<Runtime>>, page: u8) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.set_page(page)).await
}

#[tauri::command]
pub async fn set_page_count(
    state: State<'_, Arc<Runtime>>,
    page_count: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.set_page_count(page_count)).await
}

#[tauri::command]
pub async fn set_bank(state: State<'_, Arc<Runtime>>, bank: u8) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.set_bank(bank)).await
}

#[tauri::command]
pub async fn set_fader(
    state: State<'_, Arc<Runtime>>,
    attribute: String,
    value: u16,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| {
        engine.set_fader_attribute(&attribute, value)
    })
    .await
}

#[tauri::command]
pub async fn set_record_mode(
    state: State<'_, Arc<Runtime>>,
    mode: String,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| {
        let parsed = RecordMode::parse(&mode)
            .ok_or_else(|| format!("INVALID_RECORD_MODE: {mode} tidak dikenal"))?;
        engine.set_record_mode(parsed);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn apply_patch(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    profile_id: String,
    start: u16,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| {
        engine.apply_patch(slot, &profile_id, start)
    })
    .await
}

#[tauri::command]
pub async fn clear_patch(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.clear_patch(slot)).await
}

#[tauri::command]
pub fn list_profiles() -> Vec<FixtureProfile> {
    builtin_profiles()
}

#[tauri::command]
pub async fn set_encoder(
    state: State<'_, Arc<Runtime>>,
    axis: String,
    delta: i32,
    mode: EncoderMode,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.encoder_tick(&axis, delta, mode)).await
}

#[tauri::command]
pub async fn set_shape(
    state: State<'_, Arc<Runtime>>,
    kind: String,
    params: ShapeParams,
    shape_id: Option<u8>,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| match shape_id {
        Some(id) => engine.apply_shape_to(id, &kind, params),
        None => engine.apply_shape(&kind, params),
    })
    .await
}

#[tauri::command]
pub async fn add_shape(
    state: State<'_, Arc<Runtime>>,
    kind: String,
    params: ShapeParams,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| {
        engine.add_shape(&kind, params)?;
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn select_shape(
    state: State<'_, Arc<Runtime>>,
    shape_id: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.select_shape(shape_id)).await
}

#[tauri::command]
pub async fn delete_shape(
    state: State<'_, Arc<Runtime>>,
    shape_id: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.delete_shape(shape_id)).await
}

#[tauri::command]
pub async fn shape_play(
    state: State<'_, Arc<Runtime>>,
    active: bool,
    shape_id: Option<u8>,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| match shape_id {
        Some(id) => engine.shape_play_id(id, active),
        None => engine.shape_play(active),
    })
    .await
}

#[tauri::command]
pub async fn set_blackout(
    state: State<'_, Arc<Runtime>>,
    active: bool,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| {
        engine.set_blackout(active);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn toggle_blackout(state: State<'_, Arc<Runtime>>) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| {
        engine.toggle_blackout();
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn toggle_playback(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.toggle_playback(slot)).await
}

#[tauri::command]
pub async fn set_playing(
    state: State<'_, Arc<Runtime>>,
    active: bool,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| {
        engine.set_playing(active);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn set_flash(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    active: bool,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.set_flash(slot, active)).await
}

#[tauri::command]
pub async fn set_scene_timing(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    timing: SceneTiming,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.set_scene_timing(slot, timing)).await
}

#[tauri::command]
pub async fn set_chase_timing(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    timing: ChaseTiming,
    options: ChaseOptions,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| {
        engine.set_chase_timing(slot, timing, options)
    })
    .await
}

#[tauri::command]
pub async fn set_chase_step_timing(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    step: u8,
    timing: Option<ChaseTiming>,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| {
        engine.set_chase_step_timing(slot, step, timing)
    })
    .await
}

#[tauri::command]
pub async fn record_chase_step(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.record_chase_step(slot)).await
}

#[tauri::command]
pub async fn set_chase_step(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    step: u8,
    insert: bool,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.set_chase_step(slot, step, insert)).await
}

#[tauri::command]
pub async fn include_chase_step(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    step: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.include_chase_step(slot, step)).await
}

#[tauri::command]
pub async fn delete_chase_step(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    step: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.delete_chase_step(slot, step)).await
}

#[tauri::command]
pub async fn clear_chase(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.clear_chase(slot)).await
}

#[tauri::command]
pub async fn set_channel_merge_mode(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    channel: u16,
    mode: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| {
        engine.set_channel_merge_mode(slot, channel, mode)
    })
    .await
}

#[tauri::command]
pub async fn set_channel_slope(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    channel: u16,
    slope: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.set_channel_slope(slot, channel, slope)).await
}

#[tauri::command]
pub async fn merge_chase_step(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    step: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.merge_chase_step(slot, step)).await
}

#[tauri::command]
pub async fn connect_chase(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.connect_chase(slot)).await
}

#[tauri::command]
pub async fn set_chase_tempo(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    tempo: f64,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.set_chase_tempo(slot, tempo)).await
}

#[tauri::command]
pub async fn save_chase_speed(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.save_chase_speed(slot)).await
}

#[tauri::command]
pub async fn set_slot_shape_playback(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    shape_index: u8,
    size_static: bool,
    speed_static: bool,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| {
        engine.set_slot_shape_playback(slot, shape_index, size_static, speed_static)
    })
    .await
}

#[tauri::command]
pub async fn wipe_data(
    state: State<'_, Arc<Runtime>>,
    scope: String,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| match scope.as_str() {
        "playback" => {
            engine.wipe_playback();
            Ok(())
        }
        "all" => {
            engine.wipe_all();
            Ok(())
        }
        _ => Err(format!("INVALID_WIPE_SCOPE: scope {scope} tidak dikenal")),
    })
    .await
}

#[tauri::command]
pub async fn chase_advance(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.chase_advance(slot)).await
}

#[tauri::command]
pub async fn console_action(
    state: State<'_, Arc<Runtime>>,
    action: String,
    slot: Option<u8>,
    source: Option<u8>,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.console_action(&action, slot, source)).await
}

#[tauri::command]
pub async fn set_playback(
    state: State<'_, Arc<Runtime>>,
    slot: u8,
    value: u16,
) -> Result<FrameSnapshot, String> {
    mutate(&state, move |engine| engine.set_playback(slot, value)).await
}

#[tauri::command]
pub async fn configure_output(
    state: State<'_, Arc<Runtime>>,
    target: String,
    port_address: u32,
    compat_zero: bool,
) -> Result<FrameSnapshot, String> {
    let validated = crate::artnet::validate_port_address(port_address, compat_zero)?;
    state
        .output()
        .configure(target, validated, compat_zero)
        .await?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn arm_output(state: State<'_, Arc<Runtime>>) -> Result<FrameSnapshot, String> {
    state.output().arm().await?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn stop_output(state: State<'_, Arc<Runtime>>) -> Result<FrameSnapshot, String> {
    let frame: FrameBundle = state.engine().stop_frame();
    state.output().stop(frame).await?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn save_show(
    state: State<'_, Arc<Runtime>>,
    name: String,
) -> Result<String, String> {
    let document = state.engine().document();
    let path = storage::save_document(state.storage_root(), &name, &document)?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn load_show(
    state: State<'_, Arc<Runtime>>,
    name: String,
) -> Result<FrameSnapshot, String> {
    let output_state = state.status().await;
    if output_state.armed {
        return Err("OUTPUT_ARMED: stop output sebelum memuat show".to_string());
    }
    let document = storage::load_document(state.storage_root(), &name)?;
    if state.status().await.armed {
        return Err("OUTPUT_ARMED: stop output sebelum memuat show".to_string());
    }
    state.engine().replace_show(&document)?;
    Ok(state.snapshot().await)
}

#[tauri::command]
pub async fn list_shows(state: State<'_, Arc<Runtime>>) -> Result<Vec<String>, String> {
    storage::list_documents(state.storage_root())
}

#[tauri::command]
pub async fn delete_show(state: State<'_, Arc<Runtime>>, name: String) -> Result<String, String> {
    let output_state = state.status().await;
    if output_state.armed {
        return Err("OUTPUT_ARMED: stop output sebelum menghapus show".to_string());
    }
    storage::delete_document(state.storage_root(), &name)?;
    Ok(name)
}
