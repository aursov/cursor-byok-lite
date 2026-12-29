use std::{collections::HashMap, sync::OnceLock};

use serde::Deserialize;
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    App, AppHandle, Manager, Wry,
};

#[cfg(target_os = "windows")]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};

use crate::desktop::open_main_window;

const OPEN_MENU_ID: &str = "tray-open";
const QUIT_MENU_ID: &str = "tray-quit";

struct TrayMenu {
    open: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

struct TrayLabels {
    open: &'static str,
    quit: &'static str,
}

#[derive(Deserialize)]
struct TrayLabelSet {
    open: String,
    quit: String,
}

fn tray_catalog() -> &'static HashMap<String, TrayLabelSet> {
    static CATALOG: OnceLock<HashMap<String, TrayLabelSet>> = OnceLock::new();
    CATALOG
        .get_or_init(|| serde_json::from_str(include_str!("../i18n/tray.json")).expect("tray i18n"))
}

pub fn create(app: &mut App) -> tauri::Result<()> {
    let labels = labels_for(&system_locale());
    let open = MenuItem::with_id(app, OPEN_MENU_ID, labels.open, true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, QUIT_MENU_ID, labels.quit, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &separator, &quit])?;
    app.manage(TrayMenu { open, quit });

    TrayIconBuilder::with_id("main")
        .icon(tauri::include_image!("./icons/32x32.png"))
        .tooltip("Cursor Byok Lite")
        .menu(&menu)
        .show_menu_on_left_click(cfg!(target_os = "macos"))
        .on_menu_event(|app, event| match event.id().as_ref() {
            OPEN_MENU_ID => {
                let _ = open_main_window(app);
            }
            QUIT_MENU_ID => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            #[cfg(target_os = "windows")]
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = open_main_window(tray.app_handle());
            }

            #[cfg(not(target_os = "windows"))]
            let _ = (tray, event);
        })
        .build(app)?;
    Ok(())
}

#[tauri::command]
pub fn set_tray_locale(app: AppHandle, locale: String) -> Result<(), String> {
    let Some(tray) = app.try_state::<TrayMenu>() else {
        return Ok(());
    };
    apply_tray_locale(&tray, &locale).map_err(|error| error.to_string())
}

fn apply_tray_locale(tray: &TrayMenu, locale: &str) -> tauri::Result<()> {
    let labels = labels_for(locale);
    tray.open.set_text(labels.open)?;
    tray.quit.set_text(labels.quit)?;
    Ok(())
}

fn labels_for(locale: &str) -> TrayLabels {
    let catalog = tray_catalog();
    let labels = catalog
        .get(locale_from_tag(locale))
        .or_else(|| catalog.get("en-US"))
        .expect("tray labels");
    TrayLabels {
        open: labels.open.as_str(),
        quit: labels.quit.as_str(),
    }
}

fn system_locale() -> String {
    #[cfg(windows)]
    {
        windows_locale_tag().unwrap_or_else(|| "en-US".to_owned())
    }
    #[cfg(not(windows))]
    {
        std::env::var("LC_ALL")
            .or_else(|_| std::env::var("LC_MESSAGES"))
            .or_else(|_| std::env::var("LANG"))
            .unwrap_or_else(|_| "en-US".to_owned())
    }
}

#[cfg(windows)]
fn windows_locale_tag() -> Option<String> {
    use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
    const LOCALE_NAME_MAX_LENGTH: usize = 85;
    let mut buffer = [0u16; LOCALE_NAME_MAX_LENGTH];
    let length = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };
    if length <= 1 {
        return None;
    }
    String::from_utf16(&buffer[..length as usize - 1]).ok()
}

fn locale_from_tag(tag: &str) -> &'static str {
    let normalized = tag.trim().replace('_', "-").to_ascii_lowercase();
    let primary = normalized.split(['-', '.', '@']).next().unwrap_or_default();
    match primary {
        "zh" => "zh-CN",
        "pt" => "pt-BR",
        "ru" => "ru-RU",
        _ => "en-US",
    }
}

#[cfg(test)]
mod tests {
    use super::{labels_for, locale_from_tag};

    #[test]
    fn locale_from_tag_maps_supported_languages() {
        assert_eq!(locale_from_tag("zh"), "zh-CN");
        assert_eq!(locale_from_tag("zh_CN.UTF-8"), "zh-CN");
        assert_eq!(locale_from_tag("pt-BR"), "pt-BR");
        assert_eq!(locale_from_tag("pt_PT"), "pt-BR");
        assert_eq!(locale_from_tag("ru"), "ru-RU");
        assert_eq!(locale_from_tag("ru-RU"), "ru-RU");
        assert_eq!(locale_from_tag("ru_RU.UTF-8"), "ru-RU");
        assert_eq!(locale_from_tag("en-US"), "en-US");
        assert_eq!(locale_from_tag("de-DE"), "en-US");
        assert_eq!(locale_from_tag(""), "en-US");
    }

    #[test]
    fn labels_follow_resolved_locale() {
        assert_eq!(
            labels_for("zh-CN").open,
            super::tray_catalog()["zh-CN"].open
        );
        assert_eq!(
            labels_for("pt-BR").quit,
            super::tray_catalog()["pt-BR"].quit
        );
        assert_eq!(
            labels_for("ru-RU").open,
            super::tray_catalog()["ru-RU"].open
        );
        assert_eq!(labels_for("en-US").open, "Open Cursor Byok Lite");
        assert_eq!(labels_for("fr-FR").quit, "Quit");
    }
}
