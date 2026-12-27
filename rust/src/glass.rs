use crate::settings::Settings;
use slint::{Color, Window};

/// Presets shown as swatches in the blur panel, in the same order.
pub const TINTS: [(u8, u8, u8); 5] = [
    (233, 238, 245), // Frost
    (230, 72, 15),   // Ember
    (43, 108, 176),  // Ocean
    (194, 85, 122),  // Rose
    (42, 42, 46),    // Graphite
];

fn tint(index: i64) -> (u8, u8, u8) {
    let i = index.clamp(0, TINTS.len() as i64 - 1) as usize;
    TINTS[i]
}

fn alpha(percent: i64) -> u8 {
    ((percent.clamp(0, 100) * 255) / 100) as u8
}

/// Slint hands out the native handle as a plain value, so wrap it back into a
/// borrowed handle that the blur crate can use.
#[cfg(target_os = "windows")]
struct Native(raw_window_handle::Win32WindowHandle);

#[cfg(target_os = "windows")]
impl raw_window_handle::HasWindowHandle for Native {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        Ok(unsafe {
            raw_window_handle::WindowHandle::borrow_raw(raw_window_handle::RawWindowHandle::Win32(
                self.0,
            ))
        })
    }
}

#[cfg(target_os = "windows")]
fn native(window: &Window) -> Option<Native> {
    let handle = window.window_handle().ok()?;
    match handle.as_raw() {
        raw_window_handle::RawWindowHandle::Win32(win32) => Some(Native(win32)),
        _ => None,
    }
}

/// Applies the configured blur to the native window. Returns true only when the
/// desktop is really blurred behind the window, so the UI can go translucent.
pub fn apply(window: &Window, settings: &Settings) -> bool {
    let mode = settings.blur.to_lowercase();
    let (r, g, b) = tint(settings.glass_tint);

    #[cfg(target_os = "windows")]
    {
        use window_vibrancy::{apply_acrylic, apply_mica, clear_acrylic, clear_mica};
        let target = match native(window) {
            Some(target) => target,
            None => return false,
        };
        match mode.as_str() {
            "acrylic" | "liquid_glass" => {
                let _ = clear_mica(&target);
                apply_acrylic(&target, Some((r, g, b, alpha(settings.glass_frost)))).is_ok()
            }
            "mica" => {
                let _ = clear_acrylic(&target);
                apply_mica(&target, Some(settings.dark())).is_ok()
            }
            _ => {
                let _ = clear_acrylic(&target);
                let _ = clear_mica(&target);
                false
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (window, mode, r, g, b);
        false
    }
}

/// Layers painted over the blur: tint, readability scrim, sheen and edge.
pub fn layers(settings: &Settings) -> (Color, Color, Color, Color) {
    let (r, g, b) = tint(settings.glass_tint);
    let tint_alpha = alpha(settings.glass_tint_opacity);
    let sheen_alpha = (alpha(settings.glass_highlight) as u16 * 80 / 255) as u8;
    let edge_alpha = (alpha(settings.glass_highlight) as u16 * 150 / 255) as u8;

    let scrim = if settings.dark() {
        Color::from_argb_u8(128, 18, 13, 10)
    } else {
        Color::from_argb_u8(150, 255, 255, 255)
    };
    let edge = if settings.dark() {
        Color::from_argb_u8(edge_alpha, 255, 255, 255)
    } else {
        Color::from_argb_u8(edge_alpha, 60, 45, 38)
    };

    (
        Color::from_argb_u8(tint_alpha, r, g, b),
        scrim,
        Color::from_argb_u8(sheen_alpha, 255, 255, 255),
        edge,
    )
}
