use tauri::{AppHandle, Manager, PhysicalPosition, Runtime};

pub const WIN_HUD: &str = "hud";
pub const WIN_PILL: &str = "pill";
pub const WIN_QUICK_AI: &str = "quick-ai";

/// Show the frameless Dictation Island HUD near the bottom center of the primary monitor
/// WITHOUT stealing keyboard focus from the user's active application.
pub fn show_hud<R: Runtime>(app: &AppHandle<R>) {
    if let Some(win) = app.get_webview_window(WIN_HUD) {
        position_bottom_center(&win, 88);
        let _ = win.show();
    }
}

pub fn hide_hud<R: Runtime>(app: &AppHandle<R>) {
    if let Some(win) = app.get_webview_window(WIN_HUD) {
        let _ = win.hide();
    }
}

/// Show the Post-Dictation Floating Action Pill slightly above the taskbar.
pub fn show_pill<R: Runtime>(app: &AppHandle<R>) {
    if let Some(win) = app.get_webview_window(WIN_PILL) {
        position_bottom_center(&win, 92);
        let _ = win.show();
    }
}

pub fn hide_pill<R: Runtime>(app: &AppHandle<R>) {
    if let Some(win) = app.get_webview_window(WIN_PILL) {
        let _ = win.hide();
    }
}

/// Show and focus the Alt+Space Quick AI overlay in the center of the screen.
pub fn show_quick_ai<R: Runtime>(app: &AppHandle<R>) {
    if let Some(win) = app.get_webview_window(WIN_QUICK_AI) {
        let _ = win.center();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

pub fn hide_window_by_label<R: Runtime>(app: &AppHandle<R>, label: &str) {
    if let Some(win) = app.get_webview_window(label) {
        let _ = win.hide();
    }
}

fn position_bottom_center<R: Runtime>(win: &tauri::WebviewWindow<R>, bottom_margin_px: i32) {
    if let Ok(Some(monitor)) = win.primary_monitor()
        && let Ok(win_size) = win.outer_size()
    {
        let mon_pos = monitor.position();
        let mon_size = monitor.size();
        let x = mon_pos.x + (mon_size.width as i32 - win_size.width as i32) / 2;
        let y = mon_pos.y + (mon_size.height as i32 - win_size.height as i32 - bottom_margin_px);
        let _ = win.set_position(PhysicalPosition::new(x.max(0), y.max(0)));
    }
}
