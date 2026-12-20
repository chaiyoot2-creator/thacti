use tokio::sync::mpsc;

pub const VK_RCONTROL_CODE: u32 = 0xA3;
pub const VK_ESCAPE_CODE: u32 = 0x1B;
pub const VK_LMENU_CODE: u32 = 0xA4;
pub const VK_RMENU_CODE: u32 = 0xA5;
pub const VK_MENU_CODE: u32 = 0x12;
pub const VK_SPACE_CODE: u32 = 0x20;
pub const VK_T_CODE: u32 = 0x54;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    StartRecording,
    StopRecording,
    CancelRecording,
    OpenQuickAi,
    InstantTranslate,
}

/// Pure, testable Push-to-Talk state machine:
/// - Hold `Right Ctrl` (`VK_RCONTROL`) -> StartRecording
/// - Release `Right Ctrl` -> StopRecording
/// - Press `Esc` while holding -> CancelRecording
/// - `Alt+Space` when idle -> OpenQuickAi
/// - `Alt+T` when idle -> InstantTranslate
/// - `Left Ctrl` (`0xA2`) never triggers dictation!
#[derive(Debug, Default)]
pub struct HotkeyStateMachine {
    recording: bool,
    alt_down: bool,
    cancelled_until_release: bool,
}

impl HotkeyStateMachine {
    pub fn on_key_event(&mut self, vk_code: u32, is_key_down: bool) -> Option<HotkeyAction> {
        if matches!(vk_code, VK_LMENU_CODE | VK_RMENU_CODE | VK_MENU_CODE) {
            self.alt_down = is_key_down;
            return None;
        }

        if vk_code == VK_RCONTROL_CODE {
            if is_key_down {
                if !self.recording && !self.cancelled_until_release {
                    self.recording = true;
                    return Some(HotkeyAction::StartRecording);
                }
                return None;
            } else {
                self.cancelled_until_release = false;
                if self.recording {
                    self.recording = false;
                    return Some(HotkeyAction::StopRecording);
                }
                return None;
            }
        }

        if vk_code == VK_ESCAPE_CODE && is_key_down && self.recording {
            self.recording = false;
            self.cancelled_until_release = true;
            return Some(HotkeyAction::CancelRecording);
        }

        if is_key_down && !self.recording && self.alt_down {
            if vk_code == VK_SPACE_CODE {
                return Some(HotkeyAction::OpenQuickAi);
            }
            if vk_code == VK_T_CODE {
                return Some(HotkeyAction::InstantTranslate);
            }
        }

        None
    }
}

pub struct GlobalHotkeyHook {
    #[cfg(windows)]
    thread_id: u32,
}

impl GlobalHotkeyHook {
    #[cfg(windows)]
    pub fn start(tx: mpsc::UnboundedSender<HotkeyAction>) -> Result<Self, String> {
        use std::sync::mpsc as std_mpsc;
        use windows::Win32::System::Threading::GetCurrentThreadId;
        use windows::Win32::UI::WindowsAndMessaging::{
            GetMessageW, SetWindowsHookExW, UnhookWindowsHookEx, MSG, WH_KEYBOARD_LL,
        };

        let (ready_tx, ready_rx) = std_mpsc::sync_channel::<Result<u32, String>>(1);

        std::thread::Builder::new()
            .name("thacti-kbd-hook".to_string())
            .spawn(move || {
                HOOK_STATE.with(|cell| {
                    *cell.borrow_mut() = Some(HookThreadContext {
                        sm: HotkeyStateMachine::default(),
                        tx,
                    });
                });

                unsafe {
                    let tid = GetCurrentThreadId();
                    let hook = match SetWindowsHookExW(
                        WH_KEYBOARD_LL,
                        Some(low_level_keyboard_proc),
                        None,
                        0,
                    ) {
                        Ok(h) => h,
                        Err(err) => {
                            let _ = ready_tx.send(Err(err.to_string()));
                            return;
                        }
                    };
                    let _ = ready_tx.send(Ok(tid));

                    let mut msg = MSG::default();
                    while GetMessageW(&mut msg, None, 0, 0).as_bool() {}

                    let _ = UnhookWindowsHookEx(hook);
                }

                HOOK_STATE.with(|cell| {
                    *cell.borrow_mut() = None;
                });
            })
            .map_err(|e| e.to_string())?;

        let thread_id = ready_rx
            .recv()
            .map_err(|e| format!("Hook thread failed to start: {e}"))??;

        tracing::info!("Global WH_KEYBOARD_LL hook active (Right Ctrl Push-to-Talk)");
        Ok(Self { thread_id })
    }

    #[cfg(not(windows))]
    pub fn start(_tx: mpsc::UnboundedSender<HotkeyAction>) -> Result<Self, String> {
        Ok(Self {})
    }
}

impl Drop for GlobalHotkeyHook {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            use windows::Win32::Foundation::{LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
            let _ = PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

#[cfg(windows)]
struct HookThreadContext {
    sm: HotkeyStateMachine,
    tx: mpsc::UnboundedSender<HotkeyAction>,
}

#[cfg(windows)]
std::thread_local! {
    static HOOK_STATE: std::cell::RefCell<Option<HookThreadContext>> = const { std::cell::RefCell::new(None) };
}

#[cfg(windows)]
unsafe extern "system" fn low_level_keyboard_proc(
    code: i32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, HC_ACTION, KBDLLHOOKSTRUCT, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN,
        WM_SYSKEYUP,
    };

    if code == HC_ACTION as i32 {
        let msg = wparam.0 as u32;
        let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;

        if (is_down || is_up) && lparam.0 != 0 {
            let kb = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
            // Ignore synthetic injected events (e.g. our own SendInput Ctrl+V)
            let is_injected = (kb.flags.0 & 0x10) != 0;
            if !is_injected {
                HOOK_STATE.with(|cell| {
                    if let Some(ctx) = cell.borrow_mut().as_mut()
                        && let Some(action) = ctx.sm.on_key_event(kb.vkCode, is_down)
                    {
                        let _ = ctx.tx.send(action);
                    }
                });
            }
        }
    }

    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_ctrl_hold_repeat_release_emits_start_and_stop_once() {
        let mut sm = HotkeyStateMachine::default();
        assert_eq!(
            sm.on_key_event(VK_RCONTROL_CODE, true),
            Some(HotkeyAction::StartRecording)
        );
        // OS key-repeat while held must be ignored
        assert_eq!(sm.on_key_event(VK_RCONTROL_CODE, true), None);
        assert_eq!(
            sm.on_key_event(VK_RCONTROL_CODE, false),
            Some(HotkeyAction::StopRecording)
        );
    }

    #[test]
    fn left_ctrl_copy_paste_never_triggers_dictation() {
        let mut sm = HotkeyStateMachine::default();
        const VK_LCONTROL: u32 = 0xA2;
        const VK_C: u32 = 0x43;
        assert_eq!(sm.on_key_event(VK_LCONTROL, true), None);
        assert_eq!(sm.on_key_event(VK_C, true), None);
        assert_eq!(sm.on_key_event(VK_C, false), None);
        assert_eq!(sm.on_key_event(VK_LCONTROL, false), None);
    }

    #[test]
    fn escape_cancels_recording_and_suppresses_stop_until_release() {
        let mut sm = HotkeyStateMachine::default();
        assert_eq!(
            sm.on_key_event(VK_RCONTROL_CODE, true),
            Some(HotkeyAction::StartRecording)
        );
        assert_eq!(
            sm.on_key_event(VK_ESCAPE_CODE, true),
            Some(HotkeyAction::CancelRecording)
        );
        // Key-repeat while still holding Right Ctrl after Esc must not restart
        assert_eq!(sm.on_key_event(VK_RCONTROL_CODE, true), None);
        // Releasing Right Ctrl after Esc must not emit StopRecording
        assert_eq!(sm.on_key_event(VK_RCONTROL_CODE, false), None);
        // Next press works normally
        assert_eq!(
            sm.on_key_event(VK_RCONTROL_CODE, true),
            Some(HotkeyAction::StartRecording)
        );
    }

    #[test]
    fn alt_space_and_alt_t_trigger_when_idle() {
        let mut sm = HotkeyStateMachine::default();
        assert_eq!(sm.on_key_event(VK_LMENU_CODE, true), None);
        assert_eq!(
            sm.on_key_event(VK_SPACE_CODE, true),
            Some(HotkeyAction::OpenQuickAi)
        );
        assert_eq!(
            sm.on_key_event(VK_T_CODE, true),
            Some(HotkeyAction::InstantTranslate)
        );
        assert_eq!(sm.on_key_event(VK_LMENU_CODE, false), None);
    }
}
