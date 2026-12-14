use std::path::{Component, Path, PathBuf};

use tauri::http::{Request, Response};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime, UriSchemeContext};

const SOUND_SCHEME: &str = "moodist";

/// Directory the ambient sound files are served from.
///
/// In development the sounds live in the project root (`sounds/` next to
/// `src-tauri`); in a bundled build they are copied to `$RESOURCE/sounds`.
fn sounds_dir<R: Runtime>(app: &AppHandle<R>) -> PathBuf {
  if cfg!(debug_assertions) {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
      .join("..")
      .join("sounds")
  } else {
    app
      .path()
      .resource_dir()
      .map(|dir| dir.join("sounds"))
      .unwrap_or_else(|_| PathBuf::from("sounds"))
  }
}

fn mime_type(path: &Path) -> &'static str {
  match path
    .extension()
    .and_then(|ext| ext.to_str())
    .unwrap_or_default()
    .to_ascii_lowercase()
    .as_str()
  {
    "mp3" => "audio/mpeg",
    "wav" => "audio/wav",
    "ogg" => "audio/ogg",
    "m4a" | "mp4" => "audio/mp4",
    _ => "application/octet-stream",
  }
}

fn not_found() -> Response<Vec<u8>> {
  Response::builder()
    .status(404)
    .header("Access-Control-Allow-Origin", "*")
    .body(b"Not found".to_vec())
    .expect("valid 404 response")
}

/// Serves the bundled sound files over the `moodist://` protocol so that the
/// webview can load them like any other media URL.
fn sound_protocol<R: Runtime>(
  ctx: UriSchemeContext<'_, R>,
  request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
  let path = request.uri().path().trim_start_matches('/');
  let relative = path.strip_prefix("sounds/").unwrap_or(path);

  let is_safe = Path::new(relative)
    .components()
    .all(|component| matches!(component, Component::Normal(_) | Component::CurDir));

  if !is_safe || relative.is_empty() {
    return not_found();
  }

  let file_path = sounds_dir(ctx.app_handle()).join(relative);

  match std::fs::read(&file_path) {
    Ok(bytes) => Response::builder()
      .status(200)
      .header("Content-Type", mime_type(&file_path))
      .header("Access-Control-Allow-Origin", "*")
      .header("Cache-Control", "no-cache")
      .body(bytes)
      .expect("valid sound response"),
    Err(_) => not_found(),
  }
}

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
    .register_uri_scheme_protocol(SOUND_SCHEME, sound_protocol)
    .invoke_handler(tauri::generate_handler![save_text_file])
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
      }
    })
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
