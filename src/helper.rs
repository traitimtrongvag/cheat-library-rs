use jni::objects::{JObject, JValue};
use jni::{JNIEnv, JavaVM};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

static JVM: OnceLock<JavaVM> = OnceLock::new();
static LAST_VOLUME: Mutex<Option<i32>> = Mutex::new(None);
static VOLUME_READ_WARNING: AtomicBool = AtomicBool::new(false);

pub(crate) enum VolumeChange {
    Up,
    Down,
}

pub(crate) unsafe fn initialize(vm: *mut jni::sys::JavaVM) -> Result<(), String> {
    if vm.is_null() {
        return Err("JNI_OnLoad supplied a null JavaVM".to_owned());
    }

    if let Some(existing) = JVM.get() {
        return if existing.get_java_vm_pointer() == vm {
            Ok(())
        } else {
            Err("media-volume helper was initialized with a different JavaVM".to_owned())
        };
    }

    let vm_handle =
        unsafe { JavaVM::from_raw(vm) }.map_err(|error| format!("invalid JavaVM: {error}"))?;
    JVM.set(vm_handle)
        .map_err(|_| "media-volume helper JavaVM initialization raced".to_owned())
}

pub(crate) fn media_volume_change() -> Option<VolumeChange> {
    let volume = match read_media_volume() {
        Ok(volume) => {
            VOLUME_READ_WARNING.store(false, Ordering::Release);
            volume
        }
        Err(error) => {
            if !VOLUME_READ_WARNING.swap(true, Ordering::AcqRel) {
                log::warn!("Unable to read Android media volume: {error}");
            }
            return None;
        }
    };

    let mut last_volume = LAST_VOLUME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let change = (*last_volume).and_then(|previous| {
        if volume > previous {
            Some(VolumeChange::Up)
        } else if volume < previous {
            Some(VolumeChange::Down)
        } else {
            None
        }
    });
    *last_volume = Some(volume);
    change
}

fn read_media_volume() -> Result<i32, String> {
    let vm = JVM
        .get()
        .ok_or_else(|| "JavaVM is not initialized".to_owned())?;

    match vm.get_env() {
        Ok(mut env) => read_media_volume_with_env(&mut env),
        Err(_) => {
            let mut env = vm
                .attach_current_thread_permanently()
                .map_err(|error| format!("could not attach render thread to JNI: {error}"))?;
            read_media_volume_with_env(&mut env)
        }
    }
}

pub fn get_media_volume() -> Result<i32, String> {
    read_media_volume()
}

pub(crate) fn game_package_info() -> Result<crate::includes::AndroidPackageInfo, String> {
    crate::includes::get_android_package_info()
}

fn read_media_volume_with_env(env: &mut JNIEnv<'_>) -> Result<i32, String> {
    let result = env.with_local_frame(16, |env| -> jni::errors::Result<Option<i32>> {
        let activity_thread = env.find_class("android/app/ActivityThread")?;
        let application = env
            .call_static_method(
                activity_thread,
                "currentApplication",
                "()Landroid/app/Application;",
                &[],
            )?
            .l()?;
        if application.is_null() {
            return Ok(None);
        }

        let service_name = env.new_string("audio")?;
        let service_name_object: JObject<'_> = service_name.into();
        let audio_manager = env
            .call_method(
                application,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&service_name_object)],
            )?
            .l()?;
        if audio_manager.is_null() {
            return Ok(None);
        }

        let volume = env
            .call_method(audio_manager, "getStreamVolume", "(I)I", &[JValue::Int(3)])?
            .i()?;
        Ok(Some(volume))
    });

    match result {
        Ok(Some(volume)) => Ok(volume),
        Ok(None) => Err("Android application or AudioManager is unavailable".to_owned()),
        Err(error) => {
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
            Err(error.to_string())
        }
    }
}
