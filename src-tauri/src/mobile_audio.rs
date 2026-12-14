//! Starts and stops the Android foreground service that keeps playback alive
//! while the app is in the background.

#[cfg(target_os = "android")]
mod android {
  use jni::objects::{JObject, JValue};
  use jni::JavaVM;

  const SERVICE_COMPONENT: &str = "app.moodist.player/.PlaybackService";
  const TITLE_EXTRA: &str = "title";

  fn service_intent<'local>(
    env: &mut jni::JNIEnv<'local>,
    activity: &JObject<'local>,
    title: Option<&str>,
  ) -> Result<JObject<'local>, String> {
    let intent_class = env
      .find_class("android/content/Intent")
      .map_err(|error| error.to_string())?;

    let intent = env
      .new_object(intent_class, "()V", &[])
      .map_err(|error| error.to_string())?;

    let component = env
      .new_string(SERVICE_COMPONENT)
      .map_err(|error| error.to_string())?;

    env
      .call_method(
        &intent,
        "setClassName",
        "(Landroid/content/Context;Ljava/lang/String;)Landroid/content/Intent;",
        &[JValue::Object(activity), JValue::Object(&component)],
      )
      .map_err(|error| error.to_string())?;

    if let Some(title) = title {
      let key = env
        .new_string(TITLE_EXTRA)
        .map_err(|error| error.to_string())?;
      let value = env.new_string(title).map_err(|error| error.to_string())?;

      env
        .call_method(
          &intent,
          "putExtra",
          "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
          &[JValue::Object(&key), JValue::Object(&value)],
        )
        .map_err(|error| error.to_string())?;
    }

    Ok(intent)
  }

  pub fn start(title: &str) -> Result<(), String> {
    let android_context = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(android_context.vm().cast()) }
      .map_err(|error| error.to_string())?;
    let mut env = vm
      .attach_current_thread()
      .map_err(|error| error.to_string())?;
    let activity = unsafe { JObject::from_raw(android_context.context().cast()) };

    let intent = service_intent(&mut env, &activity, Some(title))?;

    let version_class = env
      .find_class("android/os/Build$VERSION")
      .map_err(|error| error.to_string())?;
    let sdk = env
      .get_static_field(version_class, "SDK_INT", "I")
      .map_err(|error| error.to_string())?
      .i()
      .map_err(|error| error.to_string())?;

    let method = if sdk >= 26 {
      "startForegroundService"
    } else {
      "startService"
    };

    env
      .call_method(
        &activity,
        method,
        "(Landroid/content/Intent;)Landroid/content/ComponentName;",
        &[JValue::Object(&intent)],
      )
      .map_err(|error| error.to_string())?;

    Ok(())
  }

  pub fn stop() -> Result<(), String> {
    let android_context = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(android_context.vm().cast()) }
      .map_err(|error| error.to_string())?;
    let mut env = vm
      .attach_current_thread()
      .map_err(|error| error.to_string())?;
    let activity = unsafe { JObject::from_raw(android_context.context().cast()) };

    let intent = service_intent(&mut env, &activity, None)?;

    env
      .call_method(
        &activity,
        "stopService",
        "(Landroid/content/Intent;)Z",
        &[JValue::Object(&intent)],
      )
      .map_err(|error| error.to_string())?;

    Ok(())
  }
}

#[cfg(target_os = "android")]
pub use android::{start, stop};

#[cfg(not(target_os = "android"))]
pub fn start(_title: &str) -> Result<(), String> {
  Ok(())
}

#[cfg(not(target_os = "android"))]
pub fn stop() -> Result<(), String> {
  Ok(())
}
