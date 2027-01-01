pub mod base64;
pub mod file_wrapper;
pub mod jni_stuff;
pub mod mono_string;
pub mod obfuscation;
pub mod tools;

pub use base64::{
    base64_decode, base64_encode, base64_encode_mime, base64_encode_pem, base64_encode_string,
};
pub use file_wrapper::FileWrapper;
pub use mono_string::{
    utf16_to_utf8, utf16be_to_utf8, utf16le_to_utf8, utf8_to_utf16be, utf8_to_utf16le, MonoString,
};

#[allow(deprecated)]
pub use jni_stuff::{
    get_android_build_info, get_android_package_info, get_clipboard, get_env, get_global_context,
    hide_soft_keyboard_input, init_jvm, open_url, show_soft_keyboard_input, with_env,
    write_clipboard, AndroidBuildInfo, AndroidPackageInfo,
};
pub use tools::*;
