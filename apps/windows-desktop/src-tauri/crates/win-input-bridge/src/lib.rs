pub mod hook;
pub mod injector;
pub mod privacy_guard;

pub use hook::{GlobalHotkeyHook, HotkeyAction, HotkeyStateMachine};
pub use injector::{
    capture_selected_text, copy_text_to_clipboard, inject_text_safe, is_terminal_process,
    sanitize_for_safe_insert, select_injection_strategy, send_undo_shortcut, InjectError,
    InjectionStrategy,
};
pub use privacy_guard::{
    capture_foreground_context, evaluate_privacy_guard, BlockedReason, ForegroundContext,
};
