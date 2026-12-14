use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};

/// Serializes index mutations between concurrent commands.
pub struct CustomSoundsLock(pub Mutex<()>);

const ALLOWED_EXTENSIONS: [&str; 6] = ["mp3", "wav", "ogg", "m4a", "flac", "aac"];
const INDEX_FILE: &str = "custom-sounds.json";
const SOUNDS_DIR: &str = "sounds";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct IndexEntry {
  id: String,
  label: String,
  category: String,
  file_name: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomSound {
  id: String,
  label: String,
  category: String,
  path: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportFile {
  path: String,
  label: String,
  category: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
  imported: Vec<CustomSound>,
  errors: Vec<String>,
}

fn sounds_dir<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
  app
    .path()
    .app_data_dir()
    .map(|dir| dir.join(SOUNDS_DIR))
    .map_err(|error| error.to_string())
}

fn index_path<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
  app
    .path()
    .app_data_dir()
    .map(|dir| dir.join(INDEX_FILE))
    .map_err(|error| error.to_string())
}

fn read_index_from(path: &Path) -> Vec<IndexEntry> {
  let Ok(contents) = fs::read_to_string(path) else {
    return Vec::new();
  };

  serde_json::from_str(&contents).unwrap_or_default()
}

fn write_index_to(path: &Path, entries: &[IndexEntry]) -> Result<(), String> {
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
  }

  let contents = serde_json::to_string_pretty(entries).map_err(|error| error.to_string())?;
  let temporary = path.with_extension("json.tmp");

  fs::write(&temporary, contents).map_err(|error| error.to_string())?;

  if path.exists() {
    fs::remove_file(path).map_err(|error| error.to_string())?;
  }

  fs::rename(&temporary, path).map_err(|error| error.to_string())
}

fn read_index<R: Runtime>(app: &AppHandle<R>) -> Vec<IndexEntry> {
  index_path(app)
    .map(|path| read_index_from(&path))
    .unwrap_or_default()
}

fn write_index<R: Runtime>(app: &AppHandle<R>, entries: &[IndexEntry]) -> Result<(), String> {
  let path = index_path(app)?;
  write_index_to(&path, entries)
}

fn to_sound<R: Runtime>(app: &AppHandle<R>, entry: &IndexEntry) -> Option<CustomSound> {
  let path = sounds_dir(app).ok()?.join(&entry.file_name);

  path.is_file().then(|| CustomSound {
    id: entry.id.clone(),
    label: entry.label.clone(),
    category: entry.category.clone(),
    path: path.to_string_lossy().into_owned(),
  })
}

/// The file pickers on Android return `content://` URIs, which are not paths.
/// Those get copied to a temporary file first; the flag tells the caller to
/// clean it up afterwards.
fn resolve_import_source(path: &str) -> Result<(PathBuf, bool), String> {
  #[cfg(target_os = "android")]
  if path.starts_with("content://") {
    return match crate::android_content::copy_to_cache(path)? {
      Some(copied) => Ok((PathBuf::from(copied), true)),
      None => Err(format!("Could not read {path}")),
    };
  }

  Ok((PathBuf::from(path), false))
}

#[tauri::command]
pub fn list_custom_sounds<R: Runtime>(app: AppHandle<R>) -> Vec<CustomSound> {
  read_index(&app)
    .iter()
    .filter_map(|entry| to_sound(&app, entry))
    .collect()
}

#[tauri::command]
pub fn import_sounds<R: Runtime>(
  app: AppHandle<R>,
  files: Vec<ImportFile>,
  lock: tauri::State<'_, CustomSoundsLock>,
) -> Result<ImportResult, String> {
  let _guard = lock.0.lock().map_err(|error| error.to_string())?;

  let dir = sounds_dir(&app)?;
  fs::create_dir_all(&dir).map_err(|error| error.to_string())?;

  let mut entries = read_index(&app);
  let mut imported = Vec::new();
  let mut errors = Vec::new();

  for file in files {
    let (source, is_temporary) = match resolve_import_source(&file.path) {
      Ok(resolved) => resolved,
      Err(error) => {
        errors.push(error);
        continue;
      }
    };

    let extension = source
      .extension()
      .and_then(|extension| extension.to_str())
      .unwrap_or_default()
      .to_ascii_lowercase();

    if !ALLOWED_EXTENSIONS.contains(&extension.as_str()) || !source.is_file() {
      errors.push(format!("Unsupported file: {}", file.path));

      if is_temporary {
        let _ = fs::remove_file(&source);
      }

      continue;
    }

    let id = format!("custom-{}", uuid::Uuid::new_v4());
    let file_name = format!("{id}.{extension}");
    let destination = dir.join(&file_name);

    let copy_result = fs::copy(&source, &destination);

    if is_temporary {
      let _ = fs::remove_file(&source);
    }

    if let Err(error) = copy_result {
      errors.push(format!("Could not import {}: {error}", file.path));
      continue;
    }

    let label = if file.label.trim().is_empty() {
      source
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("Imported sound")
        .to_string()
    } else {
      file.label.trim().to_string()
    };

    let entry = IndexEntry {
      id,
      label,
      category: file.category,
      file_name,
    };

    if let Some(sound) = to_sound(&app, &entry) {
      imported.push(sound);
    }

    entries.push(entry);
  }

  write_index(&app, &entries)?;

  Ok(ImportResult { imported, errors })
}

#[tauri::command]
pub fn update_custom_sound<R: Runtime>(
  app: AppHandle<R>,
  id: String,
  label: String,
  category: String,
  lock: tauri::State<'_, CustomSoundsLock>,
) -> Result<(), String> {
  let _guard = lock.0.lock().map_err(|error| error.to_string())?;

  let mut entries = read_index(&app);
  let entry = entries
    .iter_mut()
    .find(|entry| entry.id == id)
    .ok_or_else(|| "Sound not found".to_string())?;

  if !label.trim().is_empty() {
    entry.label = label.trim().to_string();
  }

  entry.category = category;

  write_index(&app, &entries)
}

#[tauri::command]
pub fn delete_custom_sound<R: Runtime>(
  app: AppHandle<R>,
  id: String,
  lock: tauri::State<'_, CustomSoundsLock>,
) -> Result<(), String> {
  let _guard = lock.0.lock().map_err(|error| error.to_string())?;

  let mut entries = read_index(&app);
  let Some(position) = entries.iter().position(|entry| entry.id == id) else {
    return Ok(());
  };

  let entry = entries.remove(position);

  if let Ok(dir) = sounds_dir(&app) {
    let _ = fs::remove_file(dir.join(&entry.file_name));
  }

  write_index(&app, &entries)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn temporary_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("moodist-test-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
  }

  fn sample_entry() -> IndexEntry {
    IndexEntry {
      id: "custom-1".to_string(),
      label: "Rain on a tin roof".to_string(),
      category: "rain".to_string(),
      file_name: "custom-1.mp3".to_string(),
    }
  }

  #[test]
  fn missing_index_reads_as_empty() {
    let dir = temporary_dir();
    let entries = read_index_from(&dir.join(INDEX_FILE));
    assert!(entries.is_empty());
    fs::remove_dir_all(dir).unwrap();
  }

  #[test]
  fn index_roundtrips() {
    let dir = temporary_dir();
    let path = dir.join(INDEX_FILE);

    write_index_to(&path, &[sample_entry()]).unwrap();

    let entries = read_index_from(&path);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].id, "custom-1");
    assert_eq!(entries[0].label, "Rain on a tin roof");
    assert_eq!(entries[0].category, "rain");

    fs::remove_dir_all(dir).unwrap();
  }

  #[test]
  fn corrupt_index_reads_as_empty() {
    let dir = temporary_dir();
    let path = dir.join(INDEX_FILE);

    fs::write(&path, "{ not json").unwrap();

    assert!(read_index_from(&path).is_empty());

    fs::remove_dir_all(dir).unwrap();
  }
}
