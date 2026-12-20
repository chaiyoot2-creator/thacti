use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use audio_capture::{AudioError, PrewarmedRecorder, RecoveryBuffer};
use byok_ai_router::{
    build_whisper_prompt_hint, DeepSeekLlmProvider, GroqWhisperProvider, LlmProvider,
    LlmTransformRequest, LocalWhisperCliProvider, SttOptions, SttProvider, TransformMode,
};
use config_secrets::{ConfigStore, VoiceHistoryEntry};
use secrecy::SecretString;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Runtime};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;
use win_input_bridge::{
    capture_foreground_context, capture_selected_text, evaluate_privacy_guard, inject_text_safe,
    ForegroundContext, HotkeyAction,
};

use crate::windows;

pub const EVENT_STATE_CHANGED: &str = "thacti://state-changed";
pub const EVENT_AUDIO_LEVELS: &str = "thacti://audio-levels";
pub const EVENT_PILL_PAYLOAD: &str = "thacti://pill-payload";
pub const EVENT_QUICK_AI_OPEN: &str = "thacti://quick-ai-open";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StateChangedPayload {
    pub state: String,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PillPayload {
    pub history_id: String,
    pub raw_text: String,
    pub final_text: String,
    pub target_app: String,
    pub injected: bool,
    pub latency_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickAiOpenPayload {
    pub context_text: String,
    pub target_app: String,
}

pub struct OrchestratorContext {
    pub store: Arc<ConfigStore>,
    pub http: reqwest::Client,
    pub recorder: Option<Arc<PrewarmedRecorder>>,
    pub recovery: Arc<RecoveryBuffer>,
    pub active_cancel: Mutex<Option<CancellationToken>>,
    pub active_foreground: Mutex<Option<ForegroundContext>>,
}

impl OrchestratorContext {
    pub fn cancel_inflight(&self) {
        if let Ok(mut guard) = self.active_cancel.lock()
            && let Some(token) = guard.take()
        {
            token.cancel();
        }
    }

    pub fn new_cancel_token(&self) -> CancellationToken {
        let token = CancellationToken::new();
        if let Ok(mut guard) = self.active_cancel.lock()
            && let Some(prev) = guard.replace(token.clone())
        {
            prev.cancel();
        }
        token
    }
}

pub fn spawn_orchestrator<R: Runtime>(
    app: AppHandle<R>,
    ctx: Arc<OrchestratorContext>,
    mut rx: mpsc::UnboundedReceiver<HotkeyAction>,
) {
    if let Some(rec) = &ctx.recorder {
        let app_levels = app.clone();
        rec.set_level_callback(Arc::new(move |bands| {
            let _ = app_levels.emit(EVENT_AUDIO_LEVELS, bands);
        }));
    }

    tauri::async_runtime::spawn(async move {
        while let Some(action) = rx.recv().await {
            match action {
                HotkeyAction::StartRecording => handle_start_recording(&app, &ctx),
                HotkeyAction::CancelRecording => handle_cancel_recording(&app, &ctx),
                HotkeyAction::StopRecording => {
                    let app_clone = app.clone();
                    let ctx_clone = Arc::clone(&ctx);
                    tauri::async_runtime::spawn(async move {
                        handle_stop_and_process(app_clone, ctx_clone).await;
                    });
                }
                HotkeyAction::OpenQuickAi => {
                    let app_clone = app.clone();
                    let ctx_clone = Arc::clone(&ctx);
                    tauri::async_runtime::spawn(async move {
                        handle_open_quick_ai(app_clone, ctx_clone).await;
                    });
                }
                HotkeyAction::InstantTranslate => {
                    let app_clone = app.clone();
                    let ctx_clone = Arc::clone(&ctx);
                    tauri::async_runtime::spawn(async move {
                        handle_instant_translate(app_clone, ctx_clone).await;
                    });
                }
            }
        }
    });
}

fn handle_start_recording<R: Runtime>(app: &AppHandle<R>, ctx: &Arc<OrchestratorContext>) {
    let fg = capture_foreground_context();
    let blocklist = ctx.store.list_blocklist().unwrap_or_default();

    if let Err(blocked) = evaluate_privacy_guard(&fg, &blocklist) {
        tracing::info!("PrivacyGuard blocked recording: {}", blocked);
        windows::show_hud(app);
        emit_state(app, "blocked", Some(&blocked.to_string()));
        schedule_hud_hide(app.clone(), 2400);
        return;
    }

    let Some(recorder) = &ctx.recorder else {
        windows::show_hud(app);
        emit_state(app, "error", Some("ไม่พบไมโครโฟนเริ่มต้นในระบบ"));
        schedule_hud_hide(app.clone(), 2400);
        return;
    };

    let settings = ctx.store.get_settings().unwrap_or_default();
    if let Ok(mut guard) = ctx.active_foreground.lock() {
        *guard = Some(fg);
    }

    ctx.cancel_inflight();
    windows::hide_pill(app);
    windows::show_hud(app);
    recorder.start(settings.audio_ducking);
    emit_state(
        app,
        "recording",
        Some("กำลังบันทึก... ปล่อย Right Ctrl เพื่อวาง (Esc ยกเลิก)"),
    );
}

fn handle_cancel_recording<R: Runtime>(app: &AppHandle<R>, ctx: &Arc<OrchestratorContext>) {
    ctx.cancel_inflight();
    if let Some(recorder) = &ctx.recorder {
        recorder.cancel();
    }
    windows::hide_hud(app);
    emit_state(app, "idle", Some("ยกเลิกการบันทึกเสียงแล้ว"));
}

async fn handle_stop_and_process<R: Runtime>(app: AppHandle<R>, ctx: Arc<OrchestratorContext>) {
    let Some(recorder) = &ctx.recorder else {
        windows::hide_hud(&app);
        emit_state(&app, "idle", None);
        return;
    };

    let encoded = match recorder.stop_and_encode() {
        Ok(audio) => audio,
        Err(AudioError::TooShort) => {
            windows::hide_hud(&app);
            emit_state(&app, "idle", Some("เสียงสั้นเกินไป (< 0.2 วินาที)"));
            return;
        }
        Err(AudioError::NotRecording) => return,
        Err(err) => {
            emit_state(&app, "error", Some(&err.to_string()));
            schedule_hud_hide(app.clone(), 2200);
            return;
        }
    };

    let fg = ctx
        .active_foreground
        .lock()
        .ok()
        .and_then(|mut g| g.take())
        .unwrap_or(ForegroundContext {
            process_name: String::new(),
            window_title: String::new(),
            is_password_field: false,
        });

    let started = Instant::now();
    let cancel = ctx.new_cancel_token();
    let settings = ctx.store.get_settings().unwrap_or_default();

    let glossary_terms: Vec<String> = ctx
        .store
        .list_glossary_terms()
        .unwrap_or_default()
        .into_iter()
        .filter(|t| t.enabled)
        .map(|t| t.term)
        .collect();

    let stt_opts = SttOptions {
        model: settings.stt_model.clone(),
        prompt_hint: build_whisper_prompt_hint(&glossary_terms),
    };

    let raw_transcript = if settings.offline_mode {
        emit_state(&app, "transcribing", Some("Offline Mode: กำลังถอดเสียงด้วย Local Whisper..."));
        let (Some(bin), Some(model_path)) = (
            settings.local_whisper_bin.as_deref().filter(|s| !s.trim().is_empty()),
            settings.local_whisper_model.as_deref().filter(|s| !s.trim().is_empty()),
        ) else {
            emit_state(
                &app,
                "error",
                Some("Offline Mode เปิดอยู่ แต่ยังไม่ได้ตั้งค่า path ของ whisper-cli.exe และไฟล์โมเดลในแท็บ Tools & OCR"),
            );
            schedule_hud_hide(app.clone(), 3200);
            return;
        };
        let local_stt = LocalWhisperCliProvider::new(bin, model_path);
        let dummy = SecretString::from("offline".to_string());
        match local_stt
            .transcribe(&dummy, encoded.wav_bytes, &stt_opts, cancel.clone())
            .await
        {
            Ok(res) if !res.text.is_empty() => res.text,
            Ok(_) => {
                windows::hide_hud(&app);
                emit_state(&app, "idle", Some("ไม่พบเสียงพูดในคลิปที่บันทึก"));
                return;
            }
            Err(err) => {
                emit_state(&app, "error", Some(&format!("Local Whisper ผิดพลาด: {err}")));
                schedule_hud_hide(app.clone(), 3000);
                return;
            }
        }
    } else {
        let groq_key = match ctx.store.get_api_key(&settings.stt_provider) {
            Ok(Some(k)) => k,
            Ok(None) => {
                emit_state(
                    &app,
                    "error",
                    Some("ยังไม่ได้ตั้งค่า Groq API Key ในหน้า Settings"),
                );
                schedule_hud_hide(app.clone(), 2800);
                return;
            }
            Err(err) => {
                emit_state(&app, "error", Some(&err.to_string()));
                schedule_hud_hide(app.clone(), 2800);
                return;
            }
        };

        emit_state(&app, "transcribing", Some("Groq Whisper กำลังถอดเสียง..."));
        let stt = GroqWhisperProvider::new(ctx.http.clone());
        match stt
            .transcribe(&groq_key, encoded.wav_bytes, &stt_opts, cancel.clone())
            .await
        {
            Ok(res) if !res.text.is_empty() => res.text,
            Ok(_) => {
                windows::hide_hud(&app);
                emit_state(&app, "idle", Some("ไม่พบเสียงพูดในคลิปที่บันทึก"));
                return;
            }
            Err(err) => {
                emit_state(&app, "error", Some(&format!("Groq STT ผิดพลาด: {err}")));
                schedule_hud_hide(app.clone(), 3000);
                return;
            }
        }
    };

    let history_id = Uuid::now_v7().to_string();

    let final_text = if settings.offline_mode {
        emit_state(&app, "processing", Some("Offline Mode: กำลังขัดเกลาด้วย Ollama ในเครื่อง..."));
        let ollama = DeepSeekLlmProvider::with_base_url(
            ctx.http.clone(),
            "ollama",
            settings.ollama_base_url.clone(),
        );
        let dummy_key = SecretString::from("ollama".to_string());
        let req = LlmTransformRequest {
            model: settings.ollama_model.clone(),
            input_text: raw_transcript.clone(),
            mode: TransformMode::TinglishDictation,
            particle_profile: settings.thai_particle,
            default_register: settings.default_register,
            keep_english_terms: settings.keep_english_terms,
            glossary_terms,
        };
        match ollama.transform(&dummy_key, &req, cancel.clone()).await {
            Ok(res) if !res.text.is_empty() => res.text,
            _ => raw_transcript.clone(),
        }
    } else {
        match ctx.store.get_api_key(&settings.llm_provider) {
            Ok(Some(llm_key)) => {
                emit_state(&app, "processing", Some("DeepSeek กำลังขัดเกลาไทย-อังกฤษ..."));
                let llm = match settings.llm_provider.as_str() {
                    "custom_llm" => {
                        let base = settings
                            .custom_llm_base_url
                            .clone()
                            .unwrap_or_else(|| byok_ai_router::DEFAULT_DEEPSEEK_BASE_URL.to_string());
                        DeepSeekLlmProvider::with_base_url(ctx.http.clone(), "custom_llm", base)
                    }
                    _ => DeepSeekLlmProvider::new(ctx.http.clone()),
                };
                let req = LlmTransformRequest {
                    model: settings.llm_model.clone(),
                    input_text: raw_transcript.clone(),
                    mode: TransformMode::TinglishDictation,
                    particle_profile: settings.thai_particle,
                    default_register: settings.default_register,
                    keep_english_terms: settings.keep_english_terms,
                    glossary_terms,
                };
                match llm.transform(&llm_key, &req, cancel.clone()).await {
                    Ok(res) if !res.text.is_empty() => res.text,
                    Ok(_) => raw_transcript.clone(),
                    Err(err) => {
                        tracing::warn!("DeepSeek failed, preserving raw transcript: {}", err);
                        raw_transcript.clone()
                    }
                }
            }
            _ => raw_transcript.clone(),
        }
    };

    windows::hide_hud(&app);

    let current_fg = capture_foreground_context();
    let blocklist = ctx.store.list_blocklist().unwrap_or_default();
    let mut injected = false;

    if settings.auto_insert {
        if let Err(blocked) = evaluate_privacy_guard(&current_fg, &blocklist) {
            emit_state(&app, "blocked", Some(&blocked.to_string()));
        } else {
            let target_proc = if current_fg.process_name.is_empty() {
                fg.process_name.clone()
            } else {
                current_fg.process_name.clone()
            };
            if inject_text_safe(&final_text, &target_proc).is_ok() {
                injected = true;
            }
        }
    }

    ctx.recovery.push(
        history_id.clone(),
        raw_transcript.clone(),
        final_text.clone(),
        Some(fg.process_name.clone()),
    );

    let latency_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(0))
        .unwrap_or(0);

    let _ = ctx.store.insert_voice_history(&VoiceHistoryEntry {
        id: history_id.clone(),
        created_at: now,
        source_app: if fg.process_name.is_empty() {
            None
        } else {
            Some(fg.process_name.clone())
        },
        stt_provider: settings.stt_provider,
        llm_provider: Some(settings.llm_provider),
        mode: "dictation".to_string(),
        register_preset: Some(format!("{:?}", settings.default_register).to_lowercase()),
        raw_transcript: raw_transcript.clone(),
        final_text: final_text.clone(),
        injected,
        latency_ms: i64::try_from(latency_ms).ok(),
    });

    let payload = PillPayload {
        history_id,
        raw_text: raw_transcript,
        final_text,
        target_app: fg.process_name,
        injected,
        latency_ms,
    };

    windows::show_pill(&app);
    let _ = app.emit(EVENT_PILL_PAYLOAD, payload);

    emit_state(
        &app,
        "pill_ready",
        Some(&format!(
            "{} ({latency_ms} ms)",
            if injected {
                "แทรกข้อความแล้ว"
            } else {
                "บันทึกใน Recovery Buffer แล้ว"
            }
        )),
    );
}

async fn handle_instant_translate<R: Runtime>(app: AppHandle<R>, ctx: Arc<OrchestratorContext>) {
    let fg = capture_foreground_context();
    let blocklist = ctx.store.list_blocklist().unwrap_or_default();
    if let Err(blocked) = evaluate_privacy_guard(&fg, &blocklist) {
        windows::show_hud(&app);
        emit_state(&app, "blocked", Some(&blocked.to_string()));
        schedule_hud_hide(app.clone(), 2400);
        return;
    }

    let Some(selected) = capture_selected_text() else {
        windows::show_hud(&app);
        emit_state(&app, "idle", Some("กรุณาคลุมข้อความก่อนกด Alt+T"));
        schedule_hud_hide(app.clone(), 2000);
        return;
    };

    let settings = ctx.store.get_settings().unwrap_or_default();
    let Ok(Some(llm_key)) = ctx.store.get_api_key(&settings.llm_provider) else {
        windows::show_hud(&app);
        emit_state(&app, "error", Some("ยังไม่ได้ตั้งค่า DeepSeek API Key"));
        schedule_hud_hide(app.clone(), 2400);
        return;
    };

    windows::show_hud(&app);
    emit_state(&app, "processing", Some("กำลังแปลภาษาด้วย DeepSeek..."));

    let started = Instant::now();
    let glossary_terms: Vec<String> = ctx
        .store
        .list_glossary_terms()
        .unwrap_or_default()
        .into_iter()
        .filter(|t| t.enabled)
        .map(|t| t.term)
        .collect();

    let llm = DeepSeekLlmProvider::new(ctx.http.clone());
    let req = LlmTransformRequest {
        model: settings.llm_model,
        input_text: selected.clone(),
        mode: TransformMode::Translate {
            pair: settings.translation_pair,
            custom_target: Some(settings.custom_target_language),
        },
        particle_profile: settings.thai_particle,
        default_register: settings.default_register,
        keep_english_terms: settings.keep_english_terms,
        glossary_terms,
    };

    match llm.transform(&llm_key, &req, ctx.new_cancel_token()).await {
        Ok(res) if !res.text.is_empty() => {
            windows::hide_hud(&app);
            let latency_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(0);
            let history_id = Uuid::now_v7().to_string();
            ctx.recovery.push(
                history_id.clone(),
                selected.clone(),
                res.text.clone(),
                Some(fg.process_name.clone()),
            );
            windows::show_pill(&app);
            let _ = app.emit(
                EVENT_PILL_PAYLOAD,
                PillPayload {
                    history_id,
                    raw_text: selected,
                    final_text: res.text,
                    target_app: fg.process_name,
                    injected: false,
                    latency_ms,
                },
            );
            emit_state(&app, "pill_ready", Some(&format!("แปลเสร็จแล้ว ({latency_ms} ms)")));
        }
        Ok(_) => {
            windows::hide_hud(&app);
            emit_state(&app, "idle", None);
        }
        Err(err) => {
            emit_state(&app, "error", Some(&format!("แปลไม่สำเร็จ: {err}")));
            schedule_hud_hide(app.clone(), 2800);
        }
    }
}

async fn handle_open_quick_ai<R: Runtime>(app: AppHandle<R>, ctx: Arc<OrchestratorContext>) {
    let fg = capture_foreground_context();
    let blocklist = ctx.store.list_blocklist().unwrap_or_default();
    if let Err(blocked) = evaluate_privacy_guard(&fg, &blocklist) {
        windows::show_hud(&app);
        emit_state(&app, "blocked", Some(&blocked.to_string()));
        schedule_hud_hide(app.clone(), 2400);
        return;
    }

    let selected = capture_selected_text().unwrap_or_default();
    windows::show_quick_ai(&app);
    let _ = app.emit(
        EVENT_QUICK_AI_OPEN,
        QuickAiOpenPayload {
            context_text: selected,
            target_app: fg.process_name,
        },
    );
}

fn schedule_hud_hide<R: Runtime>(app: AppHandle<R>, delay_ms: u64) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
        windows::hide_hud(&app);
    });
}

fn emit_state<R: Runtime>(app: &AppHandle<R>, state: &str, message: Option<&str>) {
    let _ = app.emit(
        EVENT_STATE_CHANGED,
        StateChangedPayload {
            state: state.to_string(),
            message: message.map(str::to_string),
        },
    );
}
