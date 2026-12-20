use thiserror::Error;

#[derive(Debug, Error)]
pub enum InjectError {
    #[error("Cannot inject empty text")]
    EmptyText,
    #[error("Clipboard operation failed: {0}")]
    Clipboard(String),
    #[error("SendInput failed")]
    SendInputFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InjectionStrategy {
    UnicodeSendInput,
    ClipboardPaste { use_ctrl_shift_v: bool },
}

pub fn is_terminal_process(process_name: &str) -> bool {
    matches!(
        process_name.trim().to_lowercase().as_str(),
        "windowsterminal.exe"
            | "wt.exe"
            | "cmd.exe"
            | "powershell.exe"
            | "pwsh.exe"
            | "alacritty.exe"
            | "wezterm-gui.exe"
            | "mintty.exe"
    )
}

/// Choose safe injection strategy:
/// - Never injects Enter (`VK_RETURN`) automatically.
/// - Uses Atomic Clipboard-Restore Paste for Thai Unicode, multi-line text, or Terminals.
pub fn select_injection_strategy(text: &str, process_name: &str) -> InjectionStrategy {
    if is_terminal_process(process_name) {
        return InjectionStrategy::ClipboardPaste {
            use_ctrl_shift_v: true,
        };
    }

    let is_short_single_line_ascii =
        text.is_ascii() && !text.contains('\n') && !text.contains('\r') && text.len() <= 40;

    if is_short_single_line_ascii {
        InjectionStrategy::UnicodeSendInput
    } else {
        InjectionStrategy::ClipboardPaste {
            use_ctrl_shift_v: false,
        }
    }
}

/// Sanitize text before injection: strip trailing newlines so we never accidentally submit a form/chat.
pub fn sanitize_for_safe_insert(text: &str) -> String {
    text.trim_end_matches(['\r', '\n']).to_string()
}

/// Inject text safely into the active Windows cursor without ever synthesizing `VK_RETURN`.
#[cfg(windows)]
pub fn inject_text_safe(text: &str, process_name: &str) -> Result<InjectionStrategy, InjectError> {
    let clean = sanitize_for_safe_insert(text);
    if clean.is_empty() {
        return Err(InjectError::EmptyText);
    }

    let strategy = select_injection_strategy(&clean, process_name);
    match strategy {
        InjectionStrategy::UnicodeSendInput => {
            send_unicode_string(&clean)?;
        }
        InjectionStrategy::ClipboardPaste { use_ctrl_shift_v } => {
            inject_via_atomic_clipboard(&clean, use_ctrl_shift_v)?;
        }
    }
    Ok(strategy)
}

#[cfg(not(windows))]
pub fn inject_text_safe(text: &str, process_name: &str) -> Result<InjectionStrategy, InjectError> {
    let clean = sanitize_for_safe_insert(text);
    if clean.is_empty() {
        return Err(InjectError::EmptyText);
    }
    Ok(select_injection_strategy(&clean, process_name))
}

#[cfg(windows)]
pub fn copy_text_to_clipboard(text: &str) -> Result<(), InjectError> {
    set_clipboard_unicode_text(text, false)
}

#[cfg(not(windows))]
pub fn copy_text_to_clipboard(_text: &str) -> Result<(), InjectError> {
    Ok(())
}

#[cfg(windows)]
pub fn send_undo_shortcut() -> Result<(), InjectError> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_Z};
    send_key_chord(&[VK_CONTROL.0], VK_Z.0)
}

#[cfg(not(windows))]
pub fn send_undo_shortcut() -> Result<(), InjectError> {
    Ok(())
}

/// Capture currently selected text in the foreground window using atomic Ctrl+C + Clipboard-Restore.
#[cfg(windows)]
pub fn capture_selected_text() -> Option<String> {
    use std::time::Duration;
    use windows::Win32::UI::Input::KeyboardAndMouse::{VK_C, VK_CONTROL};

    let previous = read_clipboard_unicode_text();
    let sentinel = "__THACTI_EMPTY_SEL__";
    let _ = set_clipboard_unicode_text(sentinel, true);
    std::thread::sleep(Duration::from_millis(20));

    let copied = if send_key_chord(&[VK_CONTROL.0], VK_C.0).is_ok() {
        std::thread::sleep(Duration::from_millis(90));
        read_clipboard_unicode_text().filter(|text| text != sentinel && !text.trim().is_empty())
    } else {
        None
    };

    if let Some(prev) = previous {
        let _ = set_clipboard_unicode_text(&prev, true);
    }
    copied
}

#[cfg(not(windows))]
pub fn capture_selected_text() -> Option<String> {
    None
}

#[cfg(windows)]
fn send_unicode_string(text: &str) -> Result<(), InjectError> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        VIRTUAL_KEY,
    };

    let utf16: Vec<u16> = text.encode_utf16().collect();
    let mut inputs = Vec::with_capacity(utf16.len() * 2);
    for code_unit in utf16 {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: code_unit,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: code_unit,
                    dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
    }

    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        return Err(InjectError::SendInputFailed);
    }
    Ok(())
}

#[cfg(windows)]
fn inject_via_atomic_clipboard(text: &str, use_ctrl_shift_v: bool) -> Result<(), InjectError> {
    use std::time::Duration;
    use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_SHIFT, VK_V};

    let previous_text = read_clipboard_unicode_text();

    // Mark transient injection excluded from Windows Clipboard History (Win+V)
    set_clipboard_unicode_text(text, true)?;

    // Brief pause so OS clipboard listeners settle before Ctrl+V
    std::thread::sleep(Duration::from_millis(20));

    let paste_res = if use_ctrl_shift_v {
        send_key_chord(&[VK_CONTROL.0, VK_SHIFT.0], VK_V.0)
    } else {
        send_key_chord(&[VK_CONTROL.0], VK_V.0)
    };

    // Wait for target application to read clipboard before restoring user's original clipboard
    std::thread::sleep(Duration::from_millis(120));
    if let Some(prev) = previous_text {
        let _ = set_clipboard_unicode_text(&prev, true);
    }

    paste_res
}

#[cfg(windows)]
fn send_key_chord(modifiers: &[u16], key: u16) -> Result<(), InjectError> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
        VIRTUAL_KEY,
    };

    let mut inputs = Vec::with_capacity(modifiers.len() * 2 + 2);
    for &m in modifiers {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(m),
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
    }
    inputs.push(INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(key),
                wScan: 0,
                dwFlags: KEYBD_EVENT_FLAGS(0),
                time: 0,
                dwExtraInfo: 0,
            },
        },
    });
    inputs.push(INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(key),
                wScan: 0,
                dwFlags: KEYEVENTF_KEYUP,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    });
    for &m in modifiers.iter().rev() {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(m),
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
    }

    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize != inputs.len() {
        return Err(InjectError::SendInputFailed);
    }
    Ok(())
}

#[cfg(windows)]
fn read_clipboard_unicode_text() -> Option<String> {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    use windows::Win32::System::Ole::CF_UNICODETEXT;

    unsafe {
        if OpenClipboard(None).is_err() {
            return None;
        }
        let result = GetClipboardData(u32::from(CF_UNICODETEXT.0)).ok().and_then(|handle| {
            let hglobal = HGLOBAL(handle.0);
            let ptr = GlobalLock(hglobal) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(hglobal);
            Some(text)
        });
        let _ = CloseClipboard();
        result
    }
}

#[cfg(windows)]
fn set_clipboard_unicode_text(text: &str, exclude_from_history: bool) -> Result<(), InjectError> {
    use windows::core::w;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
    use windows::Win32::System::Ole::CF_UNICODETEXT;

    let mut utf16: Vec<u16> = text.encode_utf16().collect();
    utf16.push(0);
    let byte_len = utf16.len() * std::mem::size_of::<u16>();

    unsafe {
        OpenClipboard(None).map_err(|e| InjectError::Clipboard(e.to_string()))?;
        let res = (|| -> Result<(), InjectError> {
            EmptyClipboard().map_err(|e| InjectError::Clipboard(e.to_string()))?;

            let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len)
                .map_err(|e| InjectError::Clipboard(e.to_string()))?;
            let dst = GlobalLock(hmem) as *mut u16;
            if dst.is_null() {
                return Err(InjectError::Clipboard("GlobalLock returned null".to_string()));
            }
            std::ptr::copy_nonoverlapping(utf16.as_ptr(), dst, utf16.len());
            let _ = GlobalUnlock(hmem);

            SetClipboardData(u32::from(CF_UNICODETEXT.0), HANDLE(hmem.0))
                .map_err(|e| InjectError::Clipboard(e.to_string()))?;

            if exclude_from_history {
                let fmt = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
                if fmt != 0
                    && let Ok(flag_mem) = GlobalAlloc(GMEM_MOVEABLE, std::mem::size_of::<u32>())
                {
                    let flag_ptr = GlobalLock(flag_mem) as *mut u32;
                    if !flag_ptr.is_null() {
                        *flag_ptr = 0;
                        let _ = GlobalUnlock(flag_mem);
                        let _ = SetClipboardData(fmt, HANDLE(flag_mem.0));
                    }
                }
            }
            Ok(())
        })();
        let _ = CloseClipboard();
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_clipboard_paste_for_thai_and_ctrl_shift_v_for_terminals() {
        assert_eq!(
            select_injection_strategy("สวัสดีครับ", "Code.exe"),
            InjectionStrategy::ClipboardPaste {
                use_ctrl_shift_v: false
            }
        );
        assert_eq!(
            select_injection_strategy("git status", "WindowsTerminal.exe"),
            InjectionStrategy::ClipboardPaste {
                use_ctrl_shift_v: true
            }
        );
        assert_eq!(
            select_injection_strategy("hello world", "notepad.exe"),
            InjectionStrategy::UnicodeSendInput
        );
    }

    #[test]
    fn strips_trailing_newlines_to_never_auto_submit() {
        assert_eq!(sanitize_for_safe_insert("ส่งข้อความครับ\r\n\n"), "ส่งข้อความครับ");
    }
}
