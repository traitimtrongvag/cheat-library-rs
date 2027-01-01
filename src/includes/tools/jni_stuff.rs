use crate::includes::tools::obfuscation::obfstr;
use jni::objects::{JObject, JValue};
use jni::{JNIEnv, JavaVM};
use std::sync::OnceLock;

static JVM: OnceLock<JavaVM> = OnceLock::new();

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AndroidPackageInfo {
    pub package_name: String,
    pub version_name: Option<String>,
    pub version_code: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AndroidBuildInfo {
    pub sdk_int: i32,
    pub release: Option<String>,
    pub native_abi: &'static str,
}

#[derive(Debug)]
struct AndroidJniError(String);

impl From<jni::errors::Error> for AndroidJniError {
    fn from(error: jni::errors::Error) -> Self {
        Self(error.to_string())
    }
}

impl std::fmt::Display for AndroidJniError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(target_arch = "aarch64")]
const NATIVE_ABI: &str = "arm64-v8a";
#[cfg(target_arch = "arm")]
const NATIVE_ABI: &str = "armeabi-v7a";
#[cfg(target_arch = "x86")]
const NATIVE_ABI: &str = "x86";
#[cfg(target_arch = "x86_64")]
const NATIVE_ABI: &str = "x86_64";
#[cfg(not(any(
    target_arch = "aarch64",
    target_arch = "arm",
    target_arch = "x86",
    target_arch = "x86_64"
)))]
const NATIVE_ABI: &str = std::env::consts::ARCH;

pub fn init_jvm(vm: &JavaVM) {
    if let Err(error) = initialize_jvm(vm) {
        log::error!("{}: {}", obfstr!("Unable to initialize JNI helpers"), error);
    }
}

pub(crate) fn initialize_jvm(vm: &JavaVM) -> Result<(), String> {
    let vm_handle = unsafe { JavaVM::from_raw(vm.get_java_vm_pointer()) }
        .map_err(|error| format!("invalid JavaVM: {error}"))?;

    if let Some(existing) = JVM.get() {
        return if existing.get_java_vm_pointer() == vm.get_java_vm_pointer() {
            Ok(())
        } else {
            Err("JNI helpers were initialized with a different JavaVM".to_owned())
        };
    }

    match JVM.set(vm_handle) {
        Ok(()) => Ok(()),
        Err(_) => match JVM.get() {
            Some(existing) if existing.get_java_vm_pointer() == vm.get_java_vm_pointer() => Ok(()),
            Some(_) => Err("JNI helpers were initialized with a different JavaVM".to_owned()),
            None => Err("JNI helpers were initialized concurrently".to_owned()),
        },
    }
}

/// Returns the JNI environment only when the current thread is already attached.
///
/// Use [`with_env`] when the current thread may need a scoped attachment.
#[deprecated(note = "use with_env for scoped thread attachment")]
pub fn get_env() -> Option<JNIEnv<'static>> {
    JVM.get()?.get_env().ok()
}

fn clear_pending_exception(env: &mut JNIEnv<'_>) {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}

/// Runs an operation with a thread-scoped JNI attachment and local reference frame.
///
/// Threads already attached by Java are left attached; native threads attached
/// for this operation are detached when the guard is dropped.
pub fn with_env<T>(
    operation: impl for<'local> FnOnce(&mut JNIEnv<'local>) -> Result<T, String>,
) -> Result<T, String> {
    with_android_env(operation)
}

fn application_context<'local>(env: &mut JNIEnv<'local>) -> Result<JObject<'local>, String> {
    let result = env
        .call_static_method(
            "android/app/ActivityThread",
            "currentApplication",
            "()Landroid/app/Application;",
            &[],
        )
        .and_then(|value| value.l());
    match result {
        Ok(context) if !context.is_null() => Ok(context),
        Ok(_) => Err("Android application context is unavailable".to_owned()),
        Err(error) => {
            clear_pending_exception(env);
            Err(error.to_string())
        }
    }
}

pub fn get_global_context<'local>(env: &mut JNIEnv<'local>) -> Option<JObject<'local>> {
    let result = env.with_local_frame_returning_local(16, |env| {
        application_context(env).map_err(AndroidJniError)
    });
    match result {
        Ok(context) => Some(context),
        Err(_) => {
            clear_pending_exception(env);
            None
        }
    }
}

fn with_android_env<T>(
    operation: impl for<'local> FnOnce(&mut JNIEnv<'local>) -> Result<T, String>,
) -> Result<T, String> {
    let vm = JVM
        .get()
        .ok_or_else(|| "JavaVM is not initialized".to_owned())?;
    let mut guard = vm
        .attach_current_thread()
        .map_err(|error| format!("Unable to attach current thread to the JavaVM: {error}"))?;
    let result = guard.with_local_frame(64, |env| operation(env).map_err(AndroidJniError));
    match result {
        Ok(value) => Ok(value),
        Err(error) => {
            clear_pending_exception(&mut guard);
            Err(error.to_string())
        }
    }
}

fn with_local_frame<T>(
    env: &mut JNIEnv<'_>,
    operation: impl FnOnce(&mut JNIEnv<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let result = env.with_local_frame(16, |env| operation(env).map_err(AndroidJniError));
    match result {
        Ok(value) => Ok(value),
        Err(error) => {
            clear_pending_exception(env);
            Err(error.to_string())
        }
    }
}

pub fn get_clipboard() -> Option<String> {
    with_android_env(|env| {
        let context = application_context(env)?;
        let service = env
            .new_string("clipboard")
            .map_err(|error| error.to_string())?;
        let service_object: JObject<'_> = service.into();
        let manager = env
            .call_method(
                &context,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&service_object)],
            )
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        let clip = env
            .call_method(
                &manager,
                "getPrimaryClip",
                "()Landroid/content/ClipData;",
                &[],
            )
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        if clip.is_null() {
            return Ok(None);
        }
        let item_count = env
            .call_method(&clip, "getItemCount", "()I", &[])
            .and_then(|value| value.i())
            .map_err(|error| error.to_string())?;
        if item_count <= 0 {
            return Ok(None);
        }
        let item = env
            .call_method(
                &clip,
                "getItemAt",
                "(I)Landroid/content/ClipData$Item;",
                &[JValue::Int(0)],
            )
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        let text = env
            .call_method(&item, "getText", "()Ljava/lang/CharSequence;", &[])
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        if text.is_null() {
            return Ok(None);
        }
        let value = env
            .call_method(&text, "toString", "()Ljava/lang/String;", &[])
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        let value: String = env
            .get_string((&value).into())
            .map_err(|error| error.to_string())?
            .into();
        Ok(Some(value))
    })
    .ok()
    .flatten()
}

pub fn write_clipboard(text: &str) -> Result<(), String> {
    with_android_env(|env| {
        let context = application_context(env)?;
        let service = env
            .new_string("clipboard")
            .map_err(|error| error.to_string())?;
        let service_object: JObject<'_> = service.into();
        let manager = env
            .call_method(
                &context,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&service_object)],
            )
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        let label = env.new_string("text").map_err(|error| error.to_string())?;
        let label_object: JObject<'_> = label.into();
        let value = env.new_string(text).map_err(|error| error.to_string())?;
        let value_object: JObject<'_> = value.into();
        let clip = env
            .call_static_method(
                "android/content/ClipData",
                "newPlainText",
                "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                &[JValue::Object(&label_object), JValue::Object(&value_object)],
            )
            .and_then(|result| result.l())
            .map_err(|error| error.to_string())?;
        env.call_method(
            &manager,
            "setPrimaryClip",
            "(Landroid/content/ClipData;)V",
            &[JValue::Object(&clip)],
        )
        .map_err(|error| error.to_string())?;
        Ok(())
    })
}

pub fn show_soft_keyboard_input(env: &mut JNIEnv<'_>, view: &JObject<'_>) -> Result<bool, String> {
    with_local_frame(env, |env| {
        if view.is_null() {
            return Err("A host View is required to show the soft keyboard".to_owned());
        }
        let has_focus = env
            .call_method(view, "hasFocus", "()Z", &[])
            .and_then(|value| value.z())
            .map_err(|error| error.to_string())?;
        if !has_focus {
            return Ok(false);
        }
        let context = env
            .call_method(view, "getContext", "()Landroid/content/Context;", &[])
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        if context.is_null() {
            return Err("The host View has no Context".to_owned());
        }
        let service = env
            .new_string("input_method")
            .map_err(|error| error.to_string())?;
        let service_object: JObject<'_> = service.into();
        let manager = env
            .call_method(
                &context,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&service_object)],
            )
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        if manager.is_null() {
            return Err("InputMethodManager is unavailable".to_owned());
        }
        env.call_method(
            manager,
            "showSoftInput",
            "(Landroid/view/View;I)Z",
            &[JValue::Object(view), JValue::Int(1)],
        )
        .and_then(|value| value.z())
        .map_err(|error| error.to_string())
    })
}

pub fn hide_soft_keyboard_input(env: &mut JNIEnv<'_>, view: &JObject<'_>) -> Result<bool, String> {
    with_local_frame(env, |env| {
        if view.is_null() {
            return Err("A host View is required to hide the soft keyboard".to_owned());
        }
        let token = env
            .call_method(view, "getWindowToken", "()Landroid/os/IBinder;", &[])
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        if token.is_null() {
            return Ok(false);
        }
        let context = env
            .call_method(view, "getContext", "()Landroid/content/Context;", &[])
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        if context.is_null() {
            return Err("The host View has no Context".to_owned());
        }
        let service = env
            .new_string("input_method")
            .map_err(|error| error.to_string())?;
        let service_object: JObject<'_> = service.into();
        let manager = env
            .call_method(
                &context,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&service_object)],
            )
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        if manager.is_null() {
            return Err("InputMethodManager is unavailable".to_owned());
        }
        env.call_method(
            manager,
            "hideSoftInputFromWindow",
            "(Landroid/os/IBinder;I)Z",
            &[JValue::Object(&token), JValue::Int(0)],
        )
        .and_then(|value| value.z())
        .map_err(|error| error.to_string())
    })
}

pub fn get_android_package_info() -> Result<AndroidPackageInfo, String> {
    with_android_env(|env| {
        let context = application_context(env)?;
        let package_name_object = env
            .call_method(&context, "getPackageName", "()Ljava/lang/String;", &[])
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        let package_name: String = env
            .get_string((&package_name_object).into())
            .map_err(|error| error.to_string())?
            .into();
        let package_manager = env
            .call_method(
                &context,
                "getPackageManager",
                "()Landroid/content/pm/PackageManager;",
                &[],
            )
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        let package_name_string = env
            .new_string(&package_name)
            .map_err(|error| error.to_string())?;
        let package_name_object: JObject<'_> = package_name_string.into();
        let package_info = env
            .call_method(
                package_manager,
                "getPackageInfo",
                "(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;",
                &[JValue::Object(&package_name_object), JValue::Int(0)],
            )
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        if package_info.is_null() {
            return Err("PackageInfo is unavailable".to_owned());
        }
        let version_name_object = env
            .get_field(&package_info, "versionName", "Ljava/lang/String;")
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        let version_name = if version_name_object.is_null() {
            None
        } else {
            Some(
                env.get_string((&version_name_object).into())
                    .map_err(|error| error.to_string())?
                    .into(),
            )
        };
        let version_code = read_version_code(env, &package_info)?;

        Ok(AndroidPackageInfo {
            package_name,
            version_name,
            version_code,
        })
    })
}

fn read_version_code(env: &mut JNIEnv<'_>, package_info: &JObject<'_>) -> Result<i64, String> {
    let sdk_int = env
        .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")
        .and_then(|value| value.i())
        .map_err(|error| error.to_string())?;
    if sdk_int >= 28 {
        match env
            .call_method(package_info, "getLongVersionCode", "()J", &[])
            .and_then(|value| value.j())
        {
            Ok(version_code) => return Ok(version_code),
            Err(_) => clear_pending_exception(env),
        }
    }
    env.get_field(package_info, "versionCode", "I")
        .and_then(|value| value.i())
        .map(i64::from)
        .map_err(|error| error.to_string())
}

pub fn get_android_build_info() -> Result<AndroidBuildInfo, String> {
    with_android_env(|env| {
        let sdk_int = env
            .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")
            .and_then(|value| value.i())
            .map_err(|error| error.to_string())?;
        let release_object = env
            .get_static_field("android/os/Build$VERSION", "RELEASE", "Ljava/lang/String;")
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        let release = if release_object.is_null() {
            None
        } else {
            Some(
                env.get_string((&release_object).into())
                    .map_err(|error| error.to_string())?
                    .into(),
            )
        };
        Ok(AndroidBuildInfo {
            sdk_int,
            release,
            native_abi: NATIVE_ABI,
        })
    })
}

pub fn open_url(url: &str) -> Result<(), String> {
    with_android_env(|env| {
        let context = application_context(env)?;
        let url_string = env.new_string(url).map_err(|error| error.to_string())?;
        let url_object: JObject<'_> = url_string.into();
        let uri = env
            .call_static_method(
                "android/net/Uri",
                "parse",
                "(Ljava/lang/String;)Landroid/net/Uri;",
                &[JValue::Object(&url_object)],
            )
            .and_then(|value| value.l())
            .map_err(|error| error.to_string())?;
        let action = env
            .new_string("android.intent.action.VIEW")
            .map_err(|error| error.to_string())?;
        let action_object: JObject<'_> = action.into();
        let intent = env
            .new_object(
                "android/content/Intent",
                "(Ljava/lang/String;Landroid/net/Uri;)V",
                &[JValue::Object(&action_object), JValue::Object(&uri)],
            )
            .map_err(|error| error.to_string())?;
        env.call_method(
            &intent,
            "addFlags",
            "(I)Landroid/content/Intent;",
            &[JValue::Int(0x10000000)],
        )
        .map_err(|error| error.to_string())?;
        env.call_method(
            &context,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[JValue::Object(&intent)],
        )
        .map_err(|error| error.to_string())?;
        Ok(())
    })
}
