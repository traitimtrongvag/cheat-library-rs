pub mod dobby;
pub mod http;
pub mod il2cpp_sdk;
pub mod kittymemory;
pub mod macros;
#[cfg(feature = "substrate")]
pub mod substrate;
pub mod tools;
#[cfg(feature = "xdl")]
pub mod xdl;

pub use crate::helper::get_media_volume;
pub use crate::includes::dobby::*;
pub use crate::includes::http::{
    HttpClient, HttpClientBuilder, HttpError, HttpMethod, HttpRequestBuilder, HttpResponse,
};
pub use crate::includes::il2cpp_sdk::*;
pub use crate::includes::kittymemory::*;
pub use crate::includes::macros::*;
// explicit re-exports from tools to avoid MonoString ambiguity with il2cpp_sdk::MonoString
pub use crate::includes::tools::base64::{
    base64_decode, base64_encode, base64_encode_mime, base64_encode_pem, base64_encode_string,
};
pub use crate::includes::tools::file_wrapper::FileWrapper;
pub use crate::includes::tools::jni_stuff::{
    get_android_build_info, get_android_package_info, get_clipboard, get_env, get_global_context,
    hide_soft_keyboard_input, init_jvm, open_url, show_soft_keyboard_input, with_env,
    write_clipboard, AndroidBuildInfo, AndroidPackageInfo,
};
pub use crate::includes::tools::str_enc::StrEnc;
pub use crate::includes::tools::tools::*;
// MonoString from tools is intentionally not re-exported here; use includes::tools::mono_string directly if needed
