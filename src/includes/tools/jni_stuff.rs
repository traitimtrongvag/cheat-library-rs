use jni::{JNIEnv, JavaVM};
use jni::objects::{JObject, JValue, GlobalRef};
use std::sync::{OnceLock, Mutex};

static JVM: OnceLock<JavaVM> = OnceLock::new();

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AndroidPackageInfo {
    pub package_name: String,
    pub version_name: Option<String>,
    pub version_code: i64,
}

pub fn init_jvm(vm: &JavaVM) {
    let _ = JVM.set(unsafe { JavaVM::from_raw(vm.get_java_vm_pointer()).unwrap() });
}

struct EnvHolder {
    guard: Option<jni::AttachGuard<'static>>,
}

thread_local! {
    static ENV_HOLDER: Mutex<EnvHolder> = Mutex::new(EnvHolder { guard: None });
}

pub fn get_env() -> Option<JNIEnv<'static>> {
    let jvm = JVM.get()?;
    
    match jvm.get_env() {
        Ok(env) => {
            Some(unsafe { std::mem::transmute(env) })
        }
        Err(_) => {
            match jvm.attach_current_thread() {
                Ok(guard) => {
                    let guard_static: jni::AttachGuard<'static> = unsafe { std::mem::transmute(guard) };
                    
                    ENV_HOLDER.with(|holder| {
                        let mut h = holder.lock().unwrap();
                        h.guard = Some(guard_static);
                    });
                    
                    match jvm.get_env() {
                        Ok(env) => Some(unsafe { std::mem::transmute(env) }),
                        Err(e) => {
                            log::error!("Failed to get env after attach: {}", e);
                            None
                        }
                    }
                }
                Err(e) => {
                    log::error!("Error attaching thread: {}", e);
                    None
                }
            }
        }
    }
}

fn get_global_context_global(env: &mut JNIEnv) -> Option<GlobalRef> {
    let activity_thread = env.find_class("android/app/ActivityThread").ok()?;
    
    let at_result = env.call_static_method(
        activity_thread,
        "currentActivityThread",
        "()Landroid/app/ActivityThread;",
        &[]
    ).ok()?;
    
    let at = at_result.l().ok()?;
    
    let context_result = env.call_method(
        at,
        "getApplication",
        "()Landroid/app/Application;",
        &[]
    ).ok()?;
    
    let context = context_result.l().ok()?;
    env.new_global_ref(context).ok()
}

pub fn get_global_context<'a>(env: &'a mut JNIEnv) -> Option<JObject<'a>> {
    let activity_thread = env.find_class("android/app/ActivityThread").ok()?;
    
    let at_result = env.call_static_method(
        activity_thread,
        "currentActivityThread",
        "()Landroid/app/ActivityThread;",
        &[]
    ).ok()?;
    
    let at = at_result.l().ok()?;
    
    let context_result = env.call_method(
        at,
        "getApplication",
        "()Landroid/app/Application;",
        &[]
    ).ok()?;
    
    let context = context_result.l().ok()?;
    Some(context)
}

pub fn get_clipboard() -> Option<String> {
    let mut env = get_env()?;
    
    let context_global = get_global_context_global(&mut env)?;
    let context_obj = context_global.as_obj();
    
    let clipboard_service = env.new_string("clipboard").ok()?;
    
    let manager_result = env.call_method(
        context_obj,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[JValue::Object(&clipboard_service.into())]
    ).ok()?;
    
    let clipboard_manager = manager_result.l().ok()?;
    
    let text_result = env.call_method(
        clipboard_manager,
        "getText",
        "()Ljava/lang/CharSequence;",
        &[]
    ).ok()?;
    
    let text_obj = text_result.l().ok()?;
    
    if text_obj.is_null() {
        return None;
    }
    
    let string_result = env.call_method(
        text_obj,
        "toString",
        "()Ljava/lang/String;",
        &[]
    ).ok()?;
    
    let jstring = string_result.l().ok()?;
    
    let result: String = env.get_string((&jstring).into()).ok()?.into();
    Some(result)
}

pub fn write_clipboard(text: &str) -> Result<(), String> {
    let mut env = get_env().ok_or("Failed to get JNI env")?;
    
    let context_global = get_global_context_global(&mut env)
        .ok_or("Failed to get global context")?;
    let context_obj = context_global.as_obj();
    
    let clipboard_service = env.new_string("clipboard")
        .map_err(|e| format!("Failed to create string: {}", e))?;
    
    let manager_result = env.call_method(
        context_obj,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[JValue::Object(&clipboard_service.into())]
    ).map_err(|e| format!("Failed to get clipboard manager: {}", e))?;
    
    let clipboard_manager = manager_result.l()
        .map_err(|e| format!("Failed to convert: {}", e))?;
    
    let jtext = env.new_string(text)
        .map_err(|e| format!("Failed to create text string: {}", e))?;
    
    env.call_method(
        clipboard_manager,
        "setText",
        "(Ljava/lang/CharSequence;)V",
        &[JValue::Object(&jtext.into())]
    ).map_err(|e| format!("Failed to set text: {}", e))?;
    
    Ok(())
}

pub fn show_soft_keyboard_input() -> Result<bool, String> {
    let mut env = get_env().ok_or("Failed to get JNI env")?;
    
    let context_global = get_global_context_global(&mut env)
        .ok_or("Failed to get global context")?;
    let context_obj = context_global.as_obj();
    
    let input_method_service = env.new_string("input_method")
        .map_err(|e| format!("Failed to create string: {}", e))?;
    
    let manager_result = env.call_method(
        context_obj,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[JValue::Object(&input_method_service.into())]
    ).map_err(|e| format!("Failed to get input method service: {}", e))?;
    
    let input_method_manager = manager_result.l()
        .map_err(|e| format!("Failed to convert: {}", e))?;
    
    env.call_method(
        input_method_manager,
        "toggleSoftInput",
        "(II)V",
        &[JValue::Int(2), JValue::Int(0)]
    ).map_err(|e| format!("Failed to toggle soft input: {}", e))?;
    
    Ok(true)
}

pub fn hide_soft_keyboard_input() -> Result<(), String> {
    let mut env = get_env().ok_or("Failed to get JNI env")?;
    
    let context_global = get_global_context_global(&mut env)
        .ok_or("Failed to get global context")?;
    let context_obj = context_global.as_obj();
    
    let input_method_service = env.new_string("input_method")
        .map_err(|e| format!("Failed to create string: {}", e))?;
    
    let manager_result = env.call_method(
        context_obj,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[JValue::Object(&input_method_service.into())]
    ).map_err(|e| format!("Failed to get input method service: {}", e))?;
    
    let input_method_manager = manager_result.l()
        .map_err(|e| format!("Failed to convert: {}", e))?;
    
    let null_obj = JObject::null();
    env.call_method(
        input_method_manager,
        "hideSoftInputFromWindow",
        "(Landroid/os/IBinder;I)Z",
        &[JValue::Object(&null_obj), JValue::Int(0)]
    ).map_err(|e| format!("Failed to hide soft input: {}", e))?;
    
    Ok(())
}

pub fn get_android_package_info() -> Result<AndroidPackageInfo, String> {
    let mut env = get_env().ok_or("Failed to get JNI env")?;
    let context_global = get_global_context_global(&mut env)
        .ok_or("Failed to get global context")?;
    let context = context_global.as_obj();
    let package_name_obj = env
        .call_method(context, "getPackageName", "()Ljava/lang/String;", &[])
        .and_then(|value| value.l())
        .map_err(|error| error.to_string())?;
    let package_name: String = env
        .get_string((&package_name_obj).into())
        .map_err(|error| error.to_string())?
        .into();

    let package_manager = env
        .call_method(context, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])
        .and_then(|value| value.l())
        .map_err(|error| error.to_string())?;
    let package_name_obj = env.new_string(package_name.clone()).map_err(|e| e.to_string())?;
    let package_info = env
        .call_method(
            &package_manager,
            "getPackageInfo",
            "(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;",
            &[JValue::Object(&package_name_obj), JValue::Int(0)],
        )
        .and_then(|value| value.l())
        .map_err(|error| error.to_string())?;
    if package_info.is_null() {
        return Err("PackageInfo is unavailable".to_owned());
    }

    let version_name_obj = env
        .get_field(&package_info, "versionName", "Ljava/lang/String;")
        .and_then(|value| value.l())
        .map_err(|error| error.to_string())?;
    let version_name = if version_name_obj.is_null() {
        None
    } else {
        Some(env.get_string((&version_name_obj).into()).map_err(|e| e.to_string())?.into())
    };
    let version_code = env
        .call_method(&package_info, "getLongVersionCode", "()J", &[])
        .and_then(|value| value.j())
        .unwrap_or_else(|_| {
            env.get_field(&package_info, "versionCode", "I")
                .and_then(|value| value.i())
                .unwrap_or(0) as i64
        });

    Ok(AndroidPackageInfo { package_name, version_name, version_code })
}

pub fn open_url(url: &str) -> Result<(), String> {
    let mut env = get_env().ok_or("Failed to get JNI env")?;
    let context_global = get_global_context_global(&mut env)
        .ok_or("Failed to get global context")?;
    let context = context_global.as_obj();
    let uri_class = env.find_class("android/net/Uri").map_err(|e| e.to_string())?;
    let url_obj = env.new_string(url).map_err(|e| e.to_string())?;
    let uri = env
        .call_static_method(uri_class, "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[JValue::Object(&url_obj)])
        .and_then(|value| value.l())
        .map_err(|e| e.to_string())?;
    let action = env.new_string("android.intent.action.VIEW").map_err(|e| e.to_string())?;
    let intent_class = env.find_class("android/content/Intent").map_err(|e| e.to_string())?;
    let intent = env.new_object(
        intent_class,
        "(Ljava/lang/String;Landroid/net/Uri;)V",
        &[JValue::Object(&action), JValue::Object(&uri)],
    ).map_err(|e| e.to_string())?;
    env.call_method(context, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])
        .map_err(|e| e.to_string())?;
    Ok(())
}