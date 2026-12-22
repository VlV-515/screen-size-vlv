//! Menu bar icon and its menu.

use ssvl_core::{text, Text, Toggle, WindowAction};
use tauri::image::Image;
use tauri::menu::{Menu, MenuBuilder, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::{include_image, AppHandle, Manager};

use crate::model::Model;
use crate::preferences::{self, Pane};

const ID: &str = "main";
const ICON: Image<'_> = include_image!("icons/tray.png");

/// Shows, updates or removes the icon to match the settings.
pub fn update(app: &AppHandle) -> tauri::Result<()> {
    if !app.state::<Model>().settings().is_on(Toggle::ShowMenuBarIcon) {
        app.remove_tray_by_id(ID);
        return Ok(());
    }
    let menu = menu(app)?;
    if let Some(tray) = app.tray_by_id(ID) {
        return tray.set_menu(Some(menu));
    }
    TrayIconBuilder::with_id(ID)
        .icon_templated(ICON)
        .tooltip("Screen size vlv")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "preferences" => preferences::show(app, Pane::General),
            "about" => preferences::show(app, Pane::About),
            "quit" => app.exit(0),
            id => {
                if let Some(action) = WindowAction::from_raw(id) {
                    crate::perform(app, action);
                }
            }
        })
        .build(app)?;
    Ok(())
}

fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let settings = app.state::<Model>().settings();
    let language = settings.language;
    let item = |id: &str, title: &str, accelerator: Option<String>| {
        let mut item = MenuItemBuilder::with_id(id, title);
        if let Some(accelerator) = accelerator {
            item = item.accelerator(accelerator);
        }
        item.build(app)
    };
    let mut menu = MenuBuilder::new(app);
    for action in WindowAction::ALL {
        let accelerator = settings.shortcuts.get(&action).and_then(|s| s.accelerator());
        menu = menu.item(&item(action.raw_value(), action.title(language), accelerator)?);
    }
    menu.separator()
        .item(&item("preferences", text(language, Text::Preferences), Some("Cmd+,".into()))?)
        .item(&item("about", text(language, Text::AboutScreenSize), None)?)
        .separator()
        .item(&item("quit", text(language, Text::Quit), Some("Cmd+Q".into()))?)
        .build()
}
