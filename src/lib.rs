#![allow(non_snake_case, non_upper_case_globals)]

#[cfg(all(target_os = "android", not(feature = "xdl")))]
compile_error!("Android builds require the xDL IL2CPP resolver; enable the xdl feature");

pub mod offsets;

#[cfg(any(feature = "zygisk", test))]
#[path = "zygisk/process_filter.rs"]
mod process_filter;

#[cfg(feature = "zygisk")]
pub mod zygisk;

#[cfg(all(target_arch = "aarch64", not(feature = "host-tests")))]
#[allow(dead_code, unused_mut)]
mod and64inlinehook;
mod c_api;
mod config;
mod helper;
mod hooks;
pub mod imgui_api;
pub mod includes;
mod integration;
mod menu;
mod remap;
mod unity_input;
pub use hooks::{runtime_diagnostics, Il2CppMappingDiagnostics, RuntimeDiagnostics, RuntimeStatus};
pub use includes::il2cpp_sdk::{
    il2cpp_readiness_diagnostics, Il2CppReadinessSnapshot, Il2CppReadinessStage,
};

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use android_logger::Config;
#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
use std::ffi::c_void;

#[cfg(not(all(feature = "host-tests", not(target_os = "android"))))]
#[no_mangle]
pub extern "system" fn JNI_OnLoad(
    _vm: *mut jni::sys::JavaVM,
    _reserved: *mut c_void,
) -> jni::sys::jint {
    android_logger::init_once(
        Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("cognac"),
    );

    if let Err(error) = unsafe { helper::initialize(_vm) } {
        log::error!(
            "{}: {}",
            crate::includes::tools::obfuscation::obfstr!("Media-volume controls are unavailable"),
            error
        );
    }
    if let Err(error) = unsafe { config::initialize(_vm) } {
        log::error!(
            "{}: {}",
            crate::includes::tools::obfuscation::obfstr!("Menu config persistence is unavailable"),
            error
        );
    }
    if let Ok(vm) = unsafe { jni::JavaVM::from_raw(_vm) } {
        crate::includes::init_jvm(&vm);
    }
    if !hooks::initialize_async() {
        return jni::sys::JNI_ERR;
    }
    jni::sys::JNI_VERSION_1_6
}

#[cfg(all(target_arch = "aarch64", not(feature = "host-tests")))]
pub use and64inlinehook::*;
pub use config::MenuConfig;
pub use imgui_api::*;
pub use includes::*;
pub use remap::*;
