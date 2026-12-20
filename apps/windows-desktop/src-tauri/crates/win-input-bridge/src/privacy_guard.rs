use config_secrets::{BlocklistMatchType, PrivacyBlocklistEntry};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ForegroundContext {
    pub process_name: String,
    pub window_title: String,
    pub is_password_field: bool,
}

#[derive(Debug, Clone, Error, Serialize, PartialEq, Eq)]
pub enum BlockedReason {
    #[error("ระงับการทำงานในช่องกรอกรหัสผ่านเพื่อความปลอดภัย")]
    PasswordField,
    #[error("ระงับการทำงานในแอป/หน้าต่างต้องห้าม: {pattern}")]
    AppBlocklisted { pattern: String },
}

/// Pure, testable privacy guard checked before every audio/text capture and injection.
pub fn evaluate_privacy_guard(
    ctx: &ForegroundContext,
    blocklist: &[PrivacyBlocklistEntry],
) -> Result<(), BlockedReason> {
    if ctx.is_password_field {
        return Err(BlockedReason::PasswordField);
    }

    let proc_lower = ctx.process_name.to_lowercase();
    let title_lower = ctx.window_title.to_lowercase();

    for entry in blocklist.iter().filter(|e| e.enabled) {
        let pat_lower = entry.pattern.trim().to_lowercase();
        if pat_lower.is_empty() {
            continue;
        }
        let matched = match entry.match_type {
            BlocklistMatchType::ProcessName => proc_lower == pat_lower,
            BlocklistMatchType::WindowTitleContains => title_lower.contains(&pat_lower),
        };
        if matched {
            return Err(BlockedReason::AppBlocklisted {
                pattern: entry.pattern.clone(),
            });
        }
    }

    Ok(())
}

#[cfg(windows)]
pub fn capture_foreground_context() -> ForegroundContext {
    use std::path::Path;
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_MULTITHREADED,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::Accessibility::{CUIAutomation, IUIAutomation};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
    };

    let mut process_name = String::new();
    let mut window_title = String::new();
    let mut is_password_field = false;

    unsafe {
        let hwnd = GetForegroundWindow();
        if !hwnd.0.is_null() {
            let mut title_buf = [0u16; 512];
            let title_len = GetWindowTextW(hwnd, &mut title_buf);
            if title_len > 0 {
                window_title = String::from_utf16_lossy(&title_buf[..title_len as usize]);
            }

            let mut pid: u32 = 0;
            let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid != 0
                && let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
            {
                let mut path_buf = [0u16; 512];
                let mut size = path_buf.len() as u32;
                if QueryFullProcessImageNameW(
                    handle,
                    PROCESS_NAME_WIN32,
                    PWSTR(path_buf.as_mut_ptr()),
                    &mut size,
                )
                .is_ok()
                {
                    let full_path = String::from_utf16_lossy(&path_buf[..size as usize]);
                    if let Some(file_name) = Path::new(&full_path).file_name() {
                        process_name = file_name.to_string_lossy().to_string();
                    }
                }
                let _ = CloseHandle(handle);
            }
        }

        let com_ok = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        if let Ok(uia) = CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
            && let Ok(focused) = uia.GetFocusedElement()
            && let Ok(is_pw) = focused.CurrentIsPassword()
        {
            is_password_field = is_pw.as_bool();
        }
        if com_ok {
            CoUninitialize();
        }
    }

    ForegroundContext {
        process_name,
        window_title,
        is_password_field,
    }
}

#[cfg(not(windows))]
pub fn capture_foreground_context() -> ForegroundContext {
    ForegroundContext {
        process_name: String::new(),
        window_title: String::new(),
        is_password_field: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_blocklist() -> Vec<PrivacyBlocklistEntry> {
        vec![
            PrivacyBlocklistEntry {
                id: 1,
                match_type: BlocklistMatchType::ProcessName,
                pattern: "1password.exe".to_string(),
                enabled: true,
                is_builtin: true,
            },
            PrivacyBlocklistEntry {
                id: 2,
                match_type: BlocklistMatchType::WindowTitleContains,
                pattern: "K PLUS".to_string(),
                enabled: true,
                is_builtin: true,
            },
            PrivacyBlocklistEntry {
                id: 3,
                match_type: BlocklistMatchType::ProcessName,
                pattern: "disabled.exe".to_string(),
                enabled: false,
                is_builtin: false,
            },
        ]
    }

    #[test]
    fn blocks_password_field_before_everything_else() {
        let ctx = ForegroundContext {
            process_name: "chrome.exe".to_string(),
            window_title: "Sign in".to_string(),
            is_password_field: true,
        };
        assert_eq!(
            evaluate_privacy_guard(&ctx, &sample_blocklist()),
            Err(BlockedReason::PasswordField)
        );
    }

    #[test]
    fn blocks_password_managers_and_thai_banking_windows() {
        let pw_mgr = ForegroundContext {
            process_name: "1Password.exe".to_string(),
            window_title: "Vault".to_string(),
            is_password_field: false,
        };
        assert!(matches!(
            evaluate_privacy_guard(&pw_mgr, &sample_blocklist()),
            Err(BlockedReason::AppBlocklisted { .. })
        ));

        let thai_bank = ForegroundContext {
            process_name: "chrome.exe".to_string(),
            window_title: "K PLUS Business - Google Chrome".to_string(),
            is_password_field: false,
        };
        assert!(matches!(
            evaluate_privacy_guard(&thai_bank, &sample_blocklist()),
            Err(BlockedReason::AppBlocklisted { .. })
        ));
    }

    #[test]
    fn allows_normal_apps_and_disabled_entries() {
        let normal = ForegroundContext {
            process_name: "Code.exe".to_string(),
            window_title: "main.rs - Thacti".to_string(),
            is_password_field: false,
        };
        assert_eq!(evaluate_privacy_guard(&normal, &sample_blocklist()), Ok(()));

        let disabled = ForegroundContext {
            process_name: "disabled.exe".to_string(),
            window_title: "Test".to_string(),
            is_password_field: false,
        };
        assert_eq!(
            evaluate_privacy_guard(&disabled, &sample_blocklist()),
            Ok(())
        );
    }
}
