use tauri::menu::MenuEvent;
#[cfg(target_os = "macos")]
use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Runtime};
#[cfg(target_os = "macos")]
use tauri::{Emitter, Manager};

#[cfg(target_os = "macos")]
pub fn install_app_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let preferences_item = MenuItemBuilder::with_id("preferences", "Ustawienia…")
        .accelerator("CmdOrCtrl+,")
        .build(app)?;
    let about_item =
        MenuItemBuilder::with_id("about", "Cloud Photos — informacje o aplikacji")
            .build(app)?;
    let home_item = MenuItemBuilder::with_id("help_homepage", "Projekt bazowy Lap").build(app)?;
    let release_notes_item =
        MenuItemBuilder::with_id("help_release_notes", "Historia wersji projektu bazowego").build(app)?;
    let readme_item = MenuItemBuilder::with_id("help_readme", "Dokumentacja projektu bazowego").build(app)?;
    let privacy_item = MenuItemBuilder::with_id("help_privacy", "Prywatność projektu bazowego").build(app)?;
    let report_issue_item =
        MenuItemBuilder::with_id("help_report_issue", "Zgłoś problem w projekcie bazowym").build(app)?;
    // The predefined select-all item only reaches text-edit responders, so it
    // silently did nothing while photos were shown. Route a custom item to the
    // photo selection instead. The accelerator uses the character the active
    // layout produces, so it stays Cmd-A on AZERTY as well.
    let select_all_item = MenuItemBuilder::with_id("select_all", "Zaznacz wszystko")
        .accelerator("CmdOrCtrl+A")
        .build(app)?;

    let cloud_import = MenuItemBuilder::with_id(
        "cloud_import", "Dodaj folder…"
    ).accelerator("CmdOrCtrl+O").build(app)?;

    let cloud_toggle = MenuItemBuilder::with_id(
        "cloud_toggle", "Pokaż lub ukryj szczegóły paska bocznego"
    ).build(app)?;

    let cloud_search = MenuItemBuilder::with_id(
        "cloud_search", "Szukaj"
    ).build(app)?;

    let file_submenu = SubmenuBuilder::new(app, "Plik")
        .item(&cloud_import)
        .build()?;

    let view_submenu = SubmenuBuilder::new(app, "Widok")
        .item(&cloud_toggle)
        .item(&cloud_search)
        .build()?;

    let app_submenu = SubmenuBuilder::new(app, app.package_info().name.clone())
        .item(&about_item)
        .separator()
        .item(&preferences_item)
        .separator()
        .services_with_text("Usługi")
        .separator()
        .hide_with_text("Ukryj Cloud Photos")
        .hide_others_with_text("Ukryj pozostałe")
        .show_all_with_text("Pokaż wszystkie")
        .separator()
        .quit_with_text("Zakończ Cloud Photos")
        .build()?;
    let edit_submenu = SubmenuBuilder::new(app, "Edycja")
        .undo_with_text("Cofnij")
        .redo_with_text("Ponów")
        .separator()
        .cut_with_text("Wytnij")
        .copy_with_text("Kopiuj")
        .paste_with_text("Wklej")
        .item(&select_all_item)
        .build()?;
    let window_submenu = SubmenuBuilder::new(app, "Okno")
        .minimize_with_text("Minimalizuj")
        .maximize_with_text("Powiększ")
        .separator()
        .close_window_with_text("Zamknij okno")
        .build()?;
    let help_submenu = SubmenuBuilder::new(app, "Pomoc")
        .item(&home_item)
        .item(&release_notes_item)
        .item(&readme_item)
        .item(&privacy_item)
        .separator()
        .item(&report_issue_item)
        .build()?;
    let menu = MenuBuilder::new(app)
        .item(&app_submenu)
        .item(&file_submenu)
        .item(&edit_submenu)
        .item(&view_submenu)
        .item(&window_submenu)
        .item(&help_submenu)
        .build()?;

    app.set_menu(menu)?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn install_app_menu<R: Runtime>(_app: &AppHandle<R>) -> tauri::Result<()> {
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn handle_menu_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    match event.id().0.as_ref() {
        "cloud_import" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
                let _ = window.emit("add-album-requested", ());
            }
        }
        "cloud_toggle" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.emit("cloud-toggle-sidebar", ());
            }
        }
        "cloud_search" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.emit("cloud-open-search", ());
            }
        }
        "select_all" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.emit("menu-select-all", ());
            }
        }
        "about" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.emit("app-open-about", ());
            }
        }
        "preferences" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.emit("app-open-preferences", ());
            }
        }
        "help_homepage" => {
            let _ = opener::open(
                option_env!("CARGO_PKG_HOMEPAGE").unwrap_or("https://julyx10.github.io/lap"),
            );
        }
        "help_release_notes" => {
            let _ = opener::open(format!(
                "{}/guide/release-notes/v{}.html",
                option_env!("CARGO_PKG_HOMEPAGE").unwrap_or("https://julyx10.github.io/lap"),
                env!("CARGO_PKG_VERSION")
            ));
        }
        "help_readme" => {
            let _ = opener::open(format!(
                "{}/blob/main/README.md",
                option_env!("CARGO_PKG_REPOSITORY").unwrap_or("https://github.com/julyx10/lap")
            ));
        }
        "help_privacy" => {
            let _ = opener::open(format!(
                "{}/blob/main/PRIVACY.md",
                option_env!("CARGO_PKG_REPOSITORY").unwrap_or("https://github.com/julyx10/lap")
            ));
        }
        "help_report_issue" => {
            let _ = opener::open(format!(
                "{}/issues",
                option_env!("CARGO_PKG_REPOSITORY").unwrap_or("https://github.com/julyx10/lap")
            ));
        }
        _ => {}
    }
}

#[cfg(not(target_os = "macos"))]
pub fn handle_menu_event<R: Runtime>(_app: &AppHandle<R>, _event: MenuEvent) {}
