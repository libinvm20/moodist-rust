//! Bridges Android `content://` URIs (returned by the system file pickers) to
//! real files, via the Kotlin `ContentFiles` helper.

#[cfg(target_os = "android")]
mod android {
  use jni::objects::{JClass, JObject, JString, JValue};
  use jni::JavaVM;

  const HELPER_CLASS: &str = "app.moodist.player.ContentFiles";

  fn helper_class<'local>(
    env: &mut jni::JNIEnv<'local>,
    activity: &JObject<'local>,
  ) -> Result<JClass<'local>, String> {
    let class_name = env
      .new_string(HELPER_CLASS)
      .map_err(|error| error.to_string())?;

    let loader = env
      .call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])
      .map_err(|error| error.to_string())?
      .l()
      .map_err(|error| error.to_string())?;

    let class = env
      .call_method(
        &loader,
        "loadClass",
        "(Ljava/lang/String;)Ljava/lang/Class;",
        &[JValue::Object(&class_name)],
      )
      .map_err(|error| error.to_string())?
      .l()
      .map_err(|error| error.to_string())?;

    Ok(JClass::from(class))
  }

  pub fn copy_to_cache(uri: &str) -> Result<Option<String>, String> {
    let android_context = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(android_context.vm().cast()) }
      .map_err(|error| error.to_string())?;
    let mut env = vm
      .attach_current_thread()
      .map_err(|error| error.to_string())?;
    let activity = unsafe { JObject::from_raw(android_context.context().cast()) };

    let class = helper_class(&mut env, &activity)?;
    let uri = env.new_string(uri).map_err(|error| error.to_string())?;

    let result = env
      .call_static_method(
        class,
        "copyToCache",
        "(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;",
        &[JValue::Object(&activity), JValue::Object(&uri)],
      )
      .map_err(|error| error.to_string())?
      .l()
      .map_err(|error| error.to_string())?;

    if result.is_null() {
      return Ok(None);
    }

    let result: JString = result.into();
    let path: String = env
      .get_string(&result)
      .map_err(|error| error.to_string())?
      .into();

    Ok(Some(path))
  }

  pub fn write_text(uri: &str, contents: &str) -> Result<bool, String> {
    let android_context = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(android_context.vm().cast()) }
      .map_err(|error| error.to_string())?;
    let mut env = vm
      .attach_current_thread()
      .map_err(|error| error.to_string())?;
    let activity = unsafe { JObject::from_raw(android_context.context().cast()) };

    let class = helper_class(&mut env, &activity)?;
    let uri = env.new_string(uri).map_err(|error| error.to_string())?;
    let contents = env
      .new_string(contents)
      .map_err(|error| error.to_string())?;

    let result = env
      .call_static_method(
        class,
        "writeText",
        "(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;)Z",
        &[
          JValue::Object(&activity),
          JValue::Object(&uri),
          JValue::Object(&contents),
        ],
      )
      .map_err(|error| error.to_string())?;

    result.z().map_err(|error| error.to_string())
  }
}

#[cfg(target_os = "android")]
pub use android::{copy_to_cache, write_text};

#[cfg(not(target_os = "android"))]
pub fn copy_to_cache(_uri: &str) -> Result<Option<String>, String> {
  Ok(None)
}

#[cfg(not(target_os = "android"))]
pub fn write_text(_uri: &str, _contents: &str) -> Result<bool, String> {
  Ok(false)
}
