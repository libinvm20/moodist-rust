use tauri::{AppHandle, Runtime};

#[cfg(desktop)]
use tauri::Manager;

mod android_content;
mod custom_sounds;
mod mobile_audio;

use custom_sounds::{
  delete_custom_sound, import_sounds, list_custom_sounds, update_custom_sound, CustomSoundsLock,
};

#[cfg(desktop)]
use tauri::menu::{Menu, MenuItem};
#[cfg(desktop)]
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
#[cfg(desktop)]
use tauri_plugin_notification::NotificationExt;

#[cfg(desktop)]
fn show_main_window<R: Runtime>(app: &AppHandle<R>) {
  if let Some(window) = app.get_webview_window("main") {
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
  }
}

#[cfg(desktop)]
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
  use tauri_plugin_dialog::{DialogExt, FilePath};

  let Some(file_path) = app
    .dialog()
    .file()
    .set_file_name(&default_name)
    .add_filter("Text", &["txt"])
    .blocking_save_file()
  else {
    return Ok(None);
  };

  match file_path {
    FilePath::Path(path) => {
      std::fs::write(&path, contents).map_err(|error| error.to_string())?;

      Ok(Some(path.to_string_lossy().into_owned()))
    }
    FilePath::Url(url) => {
      #[cfg(target_os = "android")]
      {
        if android_content::write_text(url.as_str(), &contents)? {
          Ok(Some(url.to_string()))
        } else {
          Err("Could not write the file".to_string())
        }
      }

      #[cfg(not(target_os = "android"))]
      {
        let _ = url;
        Err("Unsupported file location".to_string())
      }
    }
  }
}

#[tauri::command]
fn start_playback_service(title: String) -> Result<(), String> {
  mobile_audio::start(&title)
}

#[tauri::command]
fn stop_playback_service() -> Result<(), String> {
  mobile_audio::stop()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  let builder = tauri::Builder::default();

  #[cfg(desktop)]
  let builder = builder
    .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
      show_main_window(app);
    }))
    .plugin(tauri_plugin_window_state::Builder::default().build());

  builder
    .plugin(tauri_plugin_opener::init())
    .plugin(tauri_plugin_dialog::init())
    .plugin(tauri_plugin_notification::init())
    .manage(CustomSoundsLock(std::sync::Mutex::new(())))
    .invoke_handler(tauri::generate_handler![
      save_text_file,
      list_custom_sounds,
      import_sounds,
      update_custom_sound,
      delete_custom_sound,
      start_playback_service,
      stop_playback_service
    ])
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }

      #[cfg(desktop)]
      setup_tray(app)?;

      Ok(())
    })
    .on_window_event(|window, event| {
      // Keep the app running in the tray when the window is closed.
      #[cfg(desktop)]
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

      #[cfg(mobile)]
      let _ = (window, event);
    })
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
