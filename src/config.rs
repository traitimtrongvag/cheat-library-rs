use jni::objects::{JObject, JValue};
use jni::{JNIEnv, JavaVM};
use std::sync::OnceLock;

const PREFERENCES_NAME: &str = "cognac";

#[derive(Clone, Debug, PartialEq)]
pub struct MenuConfig {
    pub volume_shortcut: bool,
    pub hide_icon: bool,
    pub examples: [bool; 10],
}

impl Default for MenuConfig {
    fn default() -> Self {
        Self {
            volume_shortcut: true,
            hide_icon: false,
            examples: [false; 10],
        }
    }
}

static JVM: OnceLock<JavaVM> = OnceLock::new();

#[derive(Debug)]
struct ConfigJniError(String);

impl From<jni::errors::Error> for ConfigJniError {
    fn from(error: jni::errors::Error) -> Self {
        Self(error.to_string())
    }
}

impl std::fmt::Display for ConfigJniError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

pub(crate) unsafe fn initialize(vm: *mut jni::sys::JavaVM) -> Result<(), String> {
    if vm.is_null() {
        return Err("JNI_OnLoad supplied a null JavaVM".to_owned());
    }
    if let Some(existing) = JVM.get() {
        return if existing.get_java_vm_pointer() == vm {
            Ok(())
        } else {
            Err("config helper was initialized with a different JavaVM".to_owned())
        };
    }
    let vm_handle =
        unsafe { JavaVM::from_raw(vm) }.map_err(|error| format!("invalid JavaVM: {error}"))?;
    match JVM.set(vm_handle) {
        Ok(()) => Ok(()),
        Err(_) => match JVM.get() {
            Some(existing) if existing.get_java_vm_pointer() == vm => Ok(()),
            Some(_) => Err("config helper was initialized with a different JavaVM".to_owned()),
            None => Err("config JavaVM initialization raced".to_owned()),
        },
    }
}

fn with_env<T>(action: impl FnOnce(&mut JNIEnv<'_>) -> Result<T, String>) -> Result<T, String> {
    let vm = JVM
        .get()
        .ok_or_else(|| "Android JavaVM is not initialized".to_owned())?;
    match vm.get_env() {
        Ok(mut env) => with_local_frame(&mut env, action),
        Err(_) => {
            let mut guard = vm
                .attach_current_thread()
                .map_err(|error| format!("could not attach thread to JNI: {error}"))?;
            with_local_frame(&mut guard, action)
        }
    }
}

fn with_local_frame<T>(
    env: &mut JNIEnv<'_>,
    action: impl FnOnce(&mut JNIEnv<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let result = env.with_local_frame(64, |env| action(env).map_err(ConfigJniError));
    match result {
        Ok(value) => Ok(value),
        Err(error) => {
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
            Err(error.to_string())
        }
    }
}

fn application<'a>(env: &mut JNIEnv<'a>) -> Result<JObject<'a>, String> {
    let activity_thread = env
        .find_class("android/app/ActivityThread")
        .map_err(|error| error.to_string())?;
    let application = env
        .call_static_method(
            activity_thread,
            "currentApplication",
            "()Landroid/app/Application;",
            &[],
        )
        .and_then(|value| value.l())
        .map_err(|error| error.to_string())?;
    if application.is_null() {
        return Err("Android application context is unavailable".to_owned());
    }
    Ok(application)
}

fn preferences<'a>(env: &mut JNIEnv<'a>) -> Result<(JObject<'a>, JObject<'a>), String> {
    let context = application(env)?;
    let name = env
        .new_string(PREFERENCES_NAME)
        .map_err(|error| error.to_string())?;
    let preferences = env
        .call_method(
            &context,
            "getSharedPreferences",
            "(Ljava/lang/String;I)Landroid/content/SharedPreferences;",
            &[JValue::Object(&name), JValue::Int(0)],
        )
        .and_then(|value| value.l())
        .map_err(|error| error.to_string())?;
    if preferences.is_null() {
        return Err("SharedPreferences is unavailable".to_owned());
    }
    let editor = env
        .call_method(
            &preferences,
            "edit",
            "()Landroid/content/SharedPreferences$Editor;",
            &[],
        )
        .and_then(|value| value.l())
        .map_err(|error| error.to_string())?;
    if editor.is_null() {
        return Err("SharedPreferences editor is unavailable".to_owned());
    }
    Ok((preferences, editor))
}

pub fn load_menu_config() -> Result<MenuConfig, String> {
    with_env(|env| {
        let (preferences, _) = preferences(env)?;
        let mut config = MenuConfig::default();

        let volume_name = env
            .new_string("volume_shortcut")
            .map_err(|e| e.to_string())?;
        config.volume_shortcut = env
            .call_method(
                &preferences,
                "getBoolean",
                "(Ljava/lang/String;Z)Z",
                &[JValue::Object(&volume_name), JValue::Bool(1)],
            )
            .and_then(|value| value.z())
            .unwrap_or(true);

        let hide_name = env.new_string("hide_icon").map_err(|e| e.to_string())?;
        config.hide_icon = env
            .call_method(
                &preferences,
                "getBoolean",
                "(Ljava/lang/String;Z)Z",
                &[JValue::Object(&hide_name), JValue::Bool(0)],
            )
            .and_then(|value| value.z())
            .unwrap_or(false);

        for (index, enabled) in config.examples.iter_mut().enumerate() {
            let key = env
                .new_string(format!("example_{index}"))
                .map_err(|e| e.to_string())?;
            *enabled = env
                .call_method(
                    &preferences,
                    "getBoolean",
                    "(Ljava/lang/String;Z)Z",
                    &[JValue::Object(&key), JValue::Bool(0)],
                )
                .and_then(|value| value.z())
                .unwrap_or(false);
        }
        Ok(config)
    })
}

pub fn save_menu_config(config: &MenuConfig) -> Result<(), String> {
    with_env(|env| {
        let (_, editor) = preferences(env)?;

        let volume_name = env
            .new_string("volume_shortcut")
            .map_err(|e| e.to_string())?;
        env.call_method(
            &editor,
            "putBoolean",
            "(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
            &[
                JValue::Object(&volume_name),
                JValue::Bool(config.volume_shortcut as u8),
            ],
        )
        .map_err(|e| e.to_string())?;

        let hide_name = env.new_string("hide_icon").map_err(|e| e.to_string())?;
        env.call_method(
            &editor,
            "putBoolean",
            "(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
            &[
                JValue::Object(&hide_name),
                JValue::Bool(config.hide_icon as u8),
            ],
        )
        .map_err(|e| e.to_string())?;

        for (index, enabled) in config.examples.iter().enumerate() {
            let key = env
                .new_string(format!("example_{index}"))
                .map_err(|e| e.to_string())?;
            env.call_method(
                &editor,
                "putBoolean",
                "(Ljava/lang/String;Z)Landroid/content/SharedPreferences$Editor;",
                &[JValue::Object(&key), JValue::Bool(*enabled as u8)],
            )
            .map_err(|e| e.to_string())?;
        }
        env.call_method(&editor, "apply", "()V", &[])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

pub fn delete_menu_config() -> Result<(), String> {
    with_env(|env| {
        let (_, editor) = preferences(env)?;
        env.call_method(
            &editor,
            "clear",
            "()Landroid/content/SharedPreferences$Editor;",
            &[],
        )
        .map_err(|e| e.to_string())?;
        env.call_method(&editor, "apply", "()V", &[])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}
