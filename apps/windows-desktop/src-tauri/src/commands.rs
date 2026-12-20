use std::sync::Arc;
use std::time::{Duration, Instant};

use audio_capture::{RecoveryBuffer, RecoveryEntry};
use byok_ai_router::{DeepSeekLlmProvider, LlmProvider, LlmTransformRequest, TransformMode};
use config_secrets::{
    expand_snippet_template, AppSettings, BlocklistMatchType, ConfigStore, ConfiguredProvider,
    CustomPromptEntry, GlossaryTerm, LocalActionEntry, PairedDeviceEntry, PrivacyBlocklistEntry,
    SnippetEntry, ThaiRegisterPreset, VoiceHistoryEntry,
};
use screen_ocr::ScreenAnalysisResult;
use secrecy::{ExposeSecret, SecretString};
use serde::Serialize;
use sync_bridge::{BridgeMessage, LanBridgeServer, PairingQrBundle, SyncedPromptItem};
use tauri::{AppHandle, Runtime, State};
use tokio_util::sync::CancellationToken;

use crate::windows;

pub struct AppState {
    pub store: Arc<ConfigStore>,
    pub http: reqwest::Client,
    pub recovery: Arc<RecoveryBuffer>,
    pub bridge: Arc<std::sync::Mutex<Option<Arc<LanBridgeServer>>>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionTestResult {
    pub ok: bool,
    pub provider_id: String,
    pub latency_ms: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformActionResult {
    pub text: String,
    pub latency_ms: u64,
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state.store.get_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    state
        .store
        .save_settings(&settings)
        .map_err(|e| e.to_string())?;
    Ok(settings)
}

#[tauri::command]
pub fn save_api_key(
    state: State<'_, AppState>,
    provider_id: String,
    raw_key: String,
) -> Result<ConfiguredProvider, String> {
    let secret = SecretString::from(raw_key);
    state
        .store
        .save_api_key(&provider_id, &secret)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_api_key(state: State<'_, AppState>, provider_id: String) -> Result<bool, String> {
    state
        .store
        .delete_api_key(&provider_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_configured_providers(
    state: State<'_, AppState>,
) -> Result<Vec<ConfiguredProvider>, String> {
    state
        .store
        .list_configured_providers()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_provider_connection(
    state: State<'_, AppState>,
    provider_id: String,
) -> Result<ConnectionTestResult, String> {
    let normalized = provider_id.trim().to_lowercase();
    let api_key = state
        .store
        .get_api_key(&normalized)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("ยังไม่ได้บันทึก API Key สำหรับ '{normalized}'"))?;

    let settings = state.store.get_settings().map_err(|e| e.to_string())?;
    let endpoint = resolve_models_endpoint(&normalized, settings.custom_llm_base_url.as_deref())?;

    let started = Instant::now();
    let response = state
        .http
        .get(&endpoint)
        .bearer_auth(api_key.expose_secret())
        .timeout(Duration::from_secs(10))
        .send()
        .await;

    let latency_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);

    match response {
        Ok(resp) if resp.status().is_success() => Ok(ConnectionTestResult {
            ok: true,
            provider_id: normalized,
            latency_ms,
            message: format!("เชื่อมต่อสำเร็จ ({latency_ms} ms)"),
        }),
        Ok(resp) => {
            let status = resp.status();
            let detail = match status.as_u16() {
                401 | 403 => "API Key ไม่ถูกต้องหรือไม่มีสิทธิ์ใช้งาน (HTTP 401/403)".to_string(),
                429 => "เกินโควตา Rate Limit ชั่วคราว (HTTP 429)".to_string(),
                code => format!("เซิร์ฟเวอร์ตอบกลับสถานะ HTTP {code}"),
            };
            Ok(ConnectionTestResult {
                ok: false,
                provider_id: normalized,
                latency_ms,
                message: detail,
            })
        }
        Err(err) => Ok(ConnectionTestResult {
            ok: false,
            provider_id: normalized,
            latency_ms,
            message: format!("ไม่สามารถเชื่อมต่อได้: {err}"),
        }),
    }
}

#[tauri::command]
pub fn list_recovery_entries(state: State<'_, AppState>) -> Vec<RecoveryEntry> {
    state.recovery.list()
}

#[tauri::command]
pub fn search_voice_history(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<VoiceHistoryEntry>, String> {
    state
        .store
        .search_voice_history(&query, limit.unwrap_or(50))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_glossary_terms(state: State<'_, AppState>) -> Result<Vec<GlossaryTerm>, String> {
    state.store.list_glossary_terms().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_glossary_term(
    state: State<'_, AppState>,
    term: String,
    spoken_hint: Option<String>,
    category: String,
) -> Result<GlossaryTerm, String> {
    state
        .store
        .upsert_glossary_term(&term, spoken_hint.as_deref(), &category)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_glossary_term(state: State<'_, AppState>, id: i64) -> Result<bool, String> {
    state
        .store
        .delete_glossary_term(id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_blocklist(state: State<'_, AppState>) -> Result<Vec<PrivacyBlocklistEntry>, String> {
    state.store.list_blocklist().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_blocklist_entry(
    state: State<'_, AppState>,
    match_type: BlocklistMatchType,
    pattern: String,
) -> Result<PrivacyBlocklistEntry, String> {
    state
        .store
        .add_blocklist_entry(match_type, &pattern)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_blocklist_entry(
    state: State<'_, AppState>,
    id: i64,
    enabled: bool,
) -> Result<bool, String> {
    state
        .store
        .toggle_blocklist_entry(id, enabled)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_blocklist_entry(state: State<'_, AppState>, id: i64) -> Result<bool, String> {
    state
        .store
        .delete_blocklist_entry(id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn copy_to_clipboard(text: String) -> Result<(), String> {
    win_input_bridge::copy_text_to_clipboard(&text).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn hide_window<R: Runtime>(app: AppHandle<R>, label: String) {
    windows::hide_window_by_label(&app, &label);
}

#[tauri::command]
pub async fn pill_transform_text(
    state: State<'_, AppState>,
    input_text: String,
    action: String,
    target_lang: Option<String>,
) -> Result<TransformActionResult, String> {
    let settings = state.store.get_settings().map_err(|e| e.to_string())?;
    let llm_key = state
        .store
        .get_api_key(&settings.llm_provider)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "ยังไม่ได้ตั้งค่า DeepSeek API Key".to_string())?;

    let mode = match action.as_str() {
        "polish" => TransformMode::TinglishDictation,
        "translate" => TransformMode::Translate {
            pair: settings.translation_pair.clone(),
            custom_target: Some(settings.custom_target_language.clone()),
        },
        "translate_pair" => TransformMode::Translate {
            pair: target_lang.unwrap_or_else(|| settings.translation_pair.clone()),
            custom_target: Some(settings.custom_target_language.clone()),
        },
        "translate_to" => TransformMode::Translate {
            pair: "any_to_target".to_string(),
            custom_target: target_lang.or(Some(settings.custom_target_language.clone())),
        },
        "casual" => TransformMode::ThaiRegister(ThaiRegisterPreset::Casual),
        "polite" => TransformMode::ThaiRegister(ThaiRegisterPreset::Polite),
        "formal" => TransformMode::ThaiRegister(ThaiRegisterPreset::Formal),
        "concise" => TransformMode::ThaiRegister(ThaiRegisterPreset::Concise),
        other => return Err(format!("ไม่รู้จักคำสั่ง Action Pill '{other}'")),
    };

    let glossary_terms: Vec<String> = state
        .store
        .list_glossary_terms()
        .unwrap_or_default()
        .into_iter()
        .filter(|t| t.enabled)
        .map(|t| t.term)
        .collect();

    let started = Instant::now();
    let llm = DeepSeekLlmProvider::new(state.http.clone());
    let req = LlmTransformRequest {
        model: settings.llm_model,
        input_text,
        mode,
        particle_profile: settings.thai_particle,
        default_register: settings.default_register,
        keep_english_terms: settings.keep_english_terms,
        glossary_terms,
    };

    let result = llm
        .transform(&llm_key, &req, CancellationToken::new())
        .await
        .map_err(|e| e.to_string())?;

    let latency_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(0);
    Ok(TransformActionResult {
        text: result.text,
        latency_ms,
    })
}

#[tauri::command]
pub async fn pill_insert_text<R: Runtime>(
    app: AppHandle<R>,
    text: String,
    target_app: String,
    undo_previous: bool,
) -> Result<(), String> {
    windows::hide_pill(&app);
    tokio::time::sleep(Duration::from_millis(90)).await;
    if undo_previous {
        let _ = win_input_bridge::send_undo_shortcut();
        tokio::time::sleep(Duration::from_millis(70)).await;
    }
    win_input_bridge::inject_text_safe(&text, &target_app)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pill_undo_last<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    windows::hide_pill(&app);
    tokio::time::sleep(Duration::from_millis(90)).await;
    win_input_bridge::send_undo_shortcut().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn quick_ai_run(
    state: State<'_, AppState>,
    instruction: String,
    context_text: String,
) -> Result<TransformActionResult, String> {
    let settings = state.store.get_settings().map_err(|e| e.to_string())?;
    let llm_key = state
        .store
        .get_api_key(&settings.llm_provider)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "ยังไม่ได้ตั้งค่า DeepSeek API Key".to_string())?;

    let glossary_terms: Vec<String> = state
        .store
        .list_glossary_terms()
        .unwrap_or_default()
        .into_iter()
        .filter(|t| t.enabled)
        .map(|t| t.term)
        .collect();

    let started = Instant::now();
    let llm = DeepSeekLlmProvider::new(state.http.clone());
    let input_text = if context_text.trim().is_empty() {
        instruction.clone()
    } else {
        context_text
    };

    let req = LlmTransformRequest {
        model: settings.llm_model,
        input_text,
        mode: TransformMode::QuickAi { instruction },
        particle_profile: settings.thai_particle,
        default_register: settings.default_register,
        keep_english_terms: settings.keep_english_terms,
        glossary_terms,
    };

    let result = llm
        .transform(&llm_key, &req, CancellationToken::new())
        .await
        .map_err(|e| e.to_string())?;

    let latency_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(0);
    Ok(TransformActionResult {
        text: result.text,
        latency_ms,
    })
}

#[tauri::command]
pub async fn quick_ai_apply<R: Runtime>(
    app: AppHandle<R>,
    text: String,
    mode: String,
    target_app: String,
) -> Result<(), String> {
    if mode == "copy" {
        win_input_bridge::copy_text_to_clipboard(&text).map_err(|e| e.to_string())?;
        windows::hide_window_by_label(&app, windows::WIN_QUICK_AI);
        return Ok(());
    }

    windows::hide_window_by_label(&app, windows::WIN_QUICK_AI);
    tokio::time::sleep(Duration::from_millis(100)).await;
    let payload = if mode == "append" {
        format!("\n{text}")
    } else {
        text
    };
    win_input_bridge::inject_text_safe(&payload, &target_app)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_snippets(state: State<'_, AppState>) -> Result<Vec<SnippetEntry>, String> {
    state.store.list_snippets().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_snippet(
    state: State<'_, AppState>,
    trigger: String,
    title: String,
    body: String,
) -> Result<SnippetEntry, String> {
    state
        .store
        .upsert_snippet(&trigger, &title, &body)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_snippet(state: State<'_, AppState>, id: i64) -> Result<bool, String> {
    state.store.delete_snippet(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn expand_and_copy_snippet(body: String) -> Result<String, String> {
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let date_str = format!("UNIX-DAY-{}", now_secs / 86_400);
    let time_str = format!("{:02}:{:02}", (now_secs / 3600) % 24, (now_secs / 60) % 60);
    let expanded = expand_snippet_template(&body, &date_str, &time_str, "");
    win_input_bridge::copy_text_to_clipboard(&expanded).map_err(|e| e.to_string())?;
    Ok(expanded)
}

#[tauri::command]
pub fn list_custom_prompts(state: State<'_, AppState>) -> Result<Vec<CustomPromptEntry>, String> {
    state.store.list_custom_prompts().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_custom_prompt(
    state: State<'_, AppState>,
    id: Option<String>,
    title: String,
    instruction: String,
) -> Result<CustomPromptEntry, String> {
    let resolved_id = id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| uuid::Uuid::now_v7().to_string());
    let saved = state
        .store
        .upsert_custom_prompt(&resolved_id, &title, &instruction)
        .map_err(|e| e.to_string())?;
    let _ = push_prompts_to_connected_peers(&state);
    Ok(saved)
}

#[tauri::command]
pub fn delete_custom_prompt(state: State<'_, AppState>, id: String) -> Result<bool, String> {
    let ok = state
        .store
        .delete_custom_prompt(&id)
        .map_err(|e| e.to_string())?;
    let _ = push_prompts_to_connected_peers(&state);
    Ok(ok)
}

#[tauri::command]
pub fn bridge_create_pairing_qr(state: State<'_, AppState>) -> Result<PairingQrBundle, String> {
    let guard = state
        .bridge
        .lock()
        .map_err(|_| "Bridge lock poisoned".to_string())?;
    let srv = guard
        .as_ref()
        .ok_or_else(|| "LAN Bridge server ยังไม่พร้อมทำงาน".to_string())?;
    srv.create_pairing_qr()
}

#[tauri::command]
pub fn list_paired_devices(state: State<'_, AppState>) -> Result<Vec<PairedDeviceEntry>, String> {
    state.store.list_paired_devices().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_connected_device_ids(state: State<'_, AppState>) -> Vec<String> {
    state
        .bridge
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.connected_device_ids()))
        .unwrap_or_default()
}

#[tauri::command]
pub fn set_device_clipboard_sync(
    state: State<'_, AppState>,
    device_id: String,
    enabled: bool,
) -> Result<bool, String> {
    state
        .store
        .set_device_clipboard_sync(&device_id, enabled)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_paired_device(state: State<'_, AppState>, device_id: String) -> Result<bool, String> {
    if let Ok(guard) = state.bridge.lock()
        && let Some(srv) = guard.as_ref()
    {
        srv.revoke_peer(&device_id);
    }
    state
        .store
        .delete_paired_device(&device_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn bridge_send_clipboard(state: State<'_, AppState>, text: String) -> Result<usize, String> {
    let guard = state
        .bridge
        .lock()
        .map_err(|_| "Bridge lock poisoned".to_string())?;
    let srv = guard
        .as_ref()
        .ok_or_else(|| "LAN Bridge server ยังไม่พร้อมทำงาน".to_string())?;
    Ok(srv.broadcast_to_peers(&BridgeMessage::ClipboardSync { text }))
}

#[tauri::command]
pub fn bridge_sync_prompts(state: State<'_, AppState>) -> Result<usize, String> {
    push_prompts_to_connected_peers(&state)
}

fn push_prompts_to_connected_peers(state: &State<'_, AppState>) -> Result<usize, String> {
    let prompts: Vec<SyncedPromptItem> = state
        .store
        .list_custom_prompts()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|p| SyncedPromptItem {
            id: p.id,
            title: p.title,
            instruction: p.instruction,
        })
        .collect();
    let guard = state
        .bridge
        .lock()
        .map_err(|_| "Bridge lock poisoned".to_string())?;
    let Some(srv) = guard.as_ref() else {
        return Ok(0);
    };
    Ok(srv.broadcast_to_peers(&BridgeMessage::PromptsSync { prompts }))
}

#[tauri::command]
pub async fn capture_screen_ocr_and_qr() -> Result<ScreenAnalysisResult, String> {
    screen_ocr::capture_and_analyze_primary_screen()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_local_actions(state: State<'_, AppState>) -> Result<Vec<LocalActionEntry>, String> {
    state.store.list_local_actions().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_local_action(
    state: State<'_, AppState>,
    id: Option<String>,
    name: String,
    webhook_url: String,
    method: String,
    body_template: String,
) -> Result<LocalActionEntry, String> {
    let resolved = id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| uuid::Uuid::now_v7().to_string());
    state
        .store
        .upsert_local_action(&resolved, &name, &webhook_url, &method, &body_template)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_local_action(state: State<'_, AppState>, id: String) -> Result<bool, String> {
    state
        .store
        .delete_local_action(&id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn run_local_webhook_action(
    state: State<'_, AppState>,
    webhook_url: String,
    method: String,
    body_template: String,
    input_text: String,
) -> Result<String, String> {
    let url = webhook_url.trim();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("Webhook URL ต้องขึ้นต้นด้วย http:// หรือ https://".to_string());
    }
    let body = body_template.replace("{{text}}", &input_text);
    let req_builder = match method.trim().to_uppercase().as_str() {
        "GET" => state.http.get(url),
        "PUT" => state
            .http
            .put(url)
            .header("Content-Type", "application/json")
            .body(body),
        _ => state
            .http
            .post(url)
            .header("Content-Type", "application/json")
            .body(body),
    };

    let resp = req_builder
        .timeout(Duration::from_secs(12))
        .send()
        .await
        .map_err(|e| format!("เรียก Webhook ไม่สำเร็จ: {e}"))?;
    let status = resp.status();
    let resp_text = resp.text().await.unwrap_or_default();
    let short: String = resp_text.chars().take(400).collect();
    Ok(format!("HTTP {status}: {short}"))
}

fn resolve_models_endpoint(
    provider_id: &str,
    custom_base: Option<&str>,
) -> Result<String, String> {
    match provider_id {
        "groq" => Ok("https://api.groq.com/openai/v1/models".to_string()),
        "deepseek" => Ok("https://api.deepseek.com/v1/models".to_string()),
        "openai" => Ok("https://api.openai.com/v1/models".to_string()),
        "custom_llm" => {
            let base = custom_base
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .ok_or_else(|| "กรุณาระบุ Custom Base URL ก่อนทดสอบ".to_string())?;
            Ok(format!("{}/models", base.trim_end_matches('/')))
        }
        other => Err(format!("ยังไม่รองรับการทดสอบผู้ให้บริการ '{other}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::resolve_models_endpoint;

    #[test]
    fn resolves_groq_and_deepseek_endpoints() {
        assert_eq!(
            resolve_models_endpoint("groq", None).expect("groq"),
            "https://api.groq.com/openai/v1/models"
        );
        assert_eq!(
            resolve_models_endpoint("deepseek", None).expect("deepseek"),
            "https://api.deepseek.com/v1/models"
        );
        assert_eq!(
            resolve_models_endpoint("custom_llm", Some("http://localhost:11434/v1/"))
                .expect("custom"),
            "http://localhost:11434/v1/models"
        );
    }
}
