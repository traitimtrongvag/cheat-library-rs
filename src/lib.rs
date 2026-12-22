#![allow(non_snake_case, non_upper_case_globals)]

mod and64inlinehook;
mod c_api;
mod hooks;
pub mod imgui_api;
mod includes;
mod helper;
mod integration;
mod menu;
mod remap;

use android_logger::Config;
use log::LevelFilter;
use std::ffi::c_void;

#[no_mangle]
pub extern "system" fn JNI_OnLoad(
    _vm: *mut jni::sys::JavaVM,
    _reserved: *mut c_void,
) -> jni::sys::jint {
    android_logger::init_once(
        Config::default()
            .with_max_level(LevelFilter::Debug)
            .with_tag("CheatLib"),
    );

    if let Err(error) = unsafe { helper::initialize(_vm) } {
        log::warn!("Media-volume controls are unavailable: {error}");
    }
    if !hooks::initialize_async() {
        return jni::sys::JNI_ERR;
    }
    log::info!("Native library loaded; generic hook startup scheduled");
    jni::sys::JNI_VERSION_1_6
}

pub use and64inlinehook::*;
pub use imgui_api::*;
pub use includes::*;
pub use remap::*;
