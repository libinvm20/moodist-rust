use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_notification::NotificationExt;

mod custom_sounds;

use custom_sounds::{
  delete_custom_sound, import_sounds, list_custom_sounds, update_custom_sound, CustomSoundsLock,
};

fn show_main_window<R: Runtime>(app: &AppHandle<R>) {
  if let Some(window) = app.get_webview_window("main") {
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
  }
}

fn setup_tray<R: Runtime>(app: &tauri::App<R>) -> tauri::Result<()> {
  let show = MenuItem::with_id(app, "show", "Show Moodist", true, None::<&str>)?;
  let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
  let menu = Menu::with_items(app, &[&show, &quit])?;

  let mut builder = TrayIconBuilder::with_id("main")
    .menu(&menu)
    .show_menu_on_left_click(false)
    .on_menu_event(|app, event| match event.id.as_ref() {
      "show" => show_main_window(app),
      "quit" => app.exit(0),
      _ => {}
    })
    .on_tray_icon_event(|tray, event| {
      if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
      } = event
      {
        show_main_window(tray.app_handle());
      }
    });

  if let Some(icon) = app.default_window_icon() {
    builder = builder.icon(icon.clone());
  }

  builder.build(app)?;

  Ok(())
}

#[tauri::command]
async fn save_text_file<R: Runtime>(
  app: AppHandle<R>,
  default_name: String,
  contents: String,
) -> Result<Option<String>, String> {
  use tauri_plugin_dialog::DialogExt;

  let Some(file_path) = app
    .dialog()
    .file()
    .set_file_name(&default_name)
    .add_filter("Text", &["txt"])
    .blocking_save_file()
  else {
    return Ok(None);
  };

  let path = file_path.into_path().map_err(|error| error.to_string())?;
  std::fs::write(&path, contents).map_err(|error| error.to_string())?;

  Ok(Some(path.to_string_lossy().into_owned()))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
      show_main_window(app);
    }))
    .plugin(tauri_plugin_window_state::Builder::default().build())
    .plugin(tauri_plugin_opener::init())
    .plugin(tauri_plugin_dialog::init())
    .plugin(tauri_plugin_notification::init())
    .manage(CustomSoundsLock(std::sync::Mutex::new(())))
    .invoke_handler(tauri::generate_handler![
      save_text_file,
      list_custom_sounds,
      import_sounds,
      update_custom_sound,
      delete_custom_sound
    ])
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }

      setup_tray(app)?;

      Ok(())
    })
    .on_window_event(|window, event| {
      // Keep the app running in the tray when the window is closed.
      if let tauri::WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        let _ = window.hide();

        let _ = window
          .app_handle()
          .notification()
          .builder()
          .title("Moodist is still running")
          .body("Moodist keeps playing in the background. Reopen it from the system tray.")
          .show();
      }
    })
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
