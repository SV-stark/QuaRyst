use crate::error::{FlashError, Result};
use image::ImageFormat;
use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// Tray icon asset, pre-scaled to 64×64 at build time.
///
/// This used to embed `assets/logo.png` (2.8 MB, 1396×1487) directly in the
/// binary and let `image` decode it on every startup just to hand 64×64 RGBA to
/// the shell. The small pre-scaled copy keeps the executable lean without
/// touching the full-resolution source used by `build.rs` and the README.
const TRAY_ICON_PNG: &[u8] = include_bytes!("../../assets/tray.png");

pub fn create_tray_icon() -> Result<TrayIcon> {
    let icon_data = TRAY_ICON_PNG;
    let image = image::load_from_memory_with_format(icon_data, ImageFormat::Png)
        .map_err(|e| FlashError::config("tray_icon", e.to_string()))?
        .into_rgba8();
    let (width, height) = image.dimensions();
    let rgba = image.into_raw();
    let icon = Icon::from_rgba(rgba, width, height)
        .map_err(|e| FlashError::config("tray_icon", e.to_string()))?;

    let tray_menu = Menu::new();
    let show_i = MenuItem::with_id("show", "Show QuaRyst", true, None);
    let quit_i = MenuItem::with_id("quit", "Quit", true, None);

    let _ = tray_menu.append(&show_i);
    let _ = tray_menu.append(&PredefinedMenuItem::separator());
    let _ = tray_menu.append(&quit_i);

    let tray_icon = TrayIconBuilder::new()
        .with_id("com.quaryst")
        .with_menu(Box::new(tray_menu))
        .with_tooltip("QuaRyst")
        .with_icon(icon)
        .build()
        .map_err(|e| FlashError::config("tray_icon", e.to_string()))?;

    Ok(tray_icon)
}
