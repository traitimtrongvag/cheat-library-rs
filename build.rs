use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let target = env::var("TARGET").expect("Cargo did not provide TARGET");

    let target_abi = match target.as_str() {
        "aarch64-linux-android" => "arm64-v8a",
        "armv7-linux-androideabi" => "armeabi-v7a",
        "i686-linux-android" => "x86",
        "x86_64-linux-android" => "x86_64",
        _ => panic!("Unsupported Android ABI for Dobby: {target}"),
    };
    let dobby_library_dir = PathBuf::from("src/includes/dobby/libraries").join(target_abi);
    let dobby_archive = dobby_library_dir.join("libdobby.a");
    if !dobby_archive.is_file() {
        panic!("Dobby static archive not found: {}", dobby_archive.display());
    }
    println!("cargo:rerun-if-changed={}", dobby_archive.display());
    println!(
        "cargo:rustc-link-search=native={}",
        dobby_library_dir.display()
    );

    let required_files = [
        "src/ImGui/imgui_wrapper.h",
        "src/ImGui/imgui_wrapper.cpp", 
        "src/ImGui/Font.h",
        "src/ImGui/Themes.h",
        "src/ImGui/gradient.h",
        "src/ImGui/backends/imgui_impl_android.h",
        "src/ImGui/backends/imgui_impl_opengl3.h",
        "src/ImGui/imgui.cpp",
        "src/ImGui/imgui_draw.cpp",
        "src/ImGui/imgui_tables.cpp",
        "src/ImGui/imgui_widgets.cpp",
        "src/ImGui/backends/imgui_impl_android.cpp",
        "src/ImGui/backends/imgui_impl_opengl3.cpp",
    ];

    for file in &required_files {
        if !std::path::Path::new(file).exists() {
            panic!("Missing required file: {}", file);
        }
        println!("cargo:rerun-if-changed={}", file);
    }

    let mut build = cc::Build::new();
    build
        .cpp(true)
        .flag("-std=c++17")
        .flag("-fPIC")
        .flag("-fno-rtti")
        .flag("-fno-exceptions")
        .flag("-Wno-nontrivial-memaccess")
        .flag("-Wno-deprecated-declarations")
        .flag("-Wno-unused-variable")
        .flag("-Wno-unused-parameter")
        .flag("-Wno-sign-compare")
        .flag("-Wno-uninitialized")
        .include("src/ImGui")
        .include("src/ImGui/backends");

    build.target(&target);
    if target.ends_with("-android") {
        build.define("IMGUI_IMPL_OPENGL_ES3", None);
    }

    if std::path::Path::new("src/ImGui/thirdparty").exists() {
        build.include("src/ImGui/thirdparty");
        if std::path::Path::new("src/ImGui/thirdparty/GLES3").exists() {
            build.include("src/ImGui/thirdparty/GLES3");
        }
        if std::path::Path::new("src/ImGui/thirdparty/KHR").exists() {
            build.include("src/ImGui/thirdparty/KHR");
        }
    }

    build
        .file("src/ImGui/imgui.cpp")
        .file("src/ImGui/imgui_draw.cpp")
        .file("src/ImGui/imgui_tables.cpp")
        .file("src/ImGui/imgui_widgets.cpp")
        .file("src/ImGui/backends/imgui_impl_android.cpp")
        .file("src/ImGui/backends/imgui_impl_opengl3.cpp")
        .file("src/ImGui/imgui_wrapper.cpp");

    let mut bindings = bindgen::Builder::default()
        .header("src/ImGui/imgui_wrapper.h")
        .clang_arg("-Isrc/ImGui")
        .clang_arg("-Isrc/ImGui/backends")
        .clang_arg("-x")
        .clang_arg("c++")
        .clang_arg("-std=c++17")
        .allowlist_function("^(ImGui_.*|DrawImGuiStyle_Wrapper)$")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));

    if target.ends_with("-android") {
        let compiler = build.get_compiler();
        let output = Command::new(compiler.path())
            .arg("-print-resource-dir")
            .output()
            .expect("Failed to query the Android NDK Clang resource directory");
        if !output.status.success() {
            panic!("Android NDK Clang failed to report its resource directory");
        }

        let resource_dir = PathBuf::from(
            String::from_utf8(output.stdout)
                .expect("Android NDK Clang returned a non-UTF-8 resource directory")
                .trim(),
        );
        let prebuilt_dir = resource_dir
            .ancestors()
            .nth(3)
            .expect("Unexpected Android NDK Clang resource directory layout");
        let sysroot = prebuilt_dir.join("sysroot");
        if !sysroot.is_dir() {
            panic!("Android NDK sysroot not found at {}", sysroot.display());
        }

        if target == "aarch64-linux-android" {
            let builtins = resource_dir.join(
                "lib/linux/libclang_rt.builtins-aarch64-android.a"
            );

            if !builtins.is_file() {
                panic!("Android compiler builtins not found: {}", builtins.display());
            }

            println!(
                "cargo:rustc-link-search=native={}",
                builtins.parent().unwrap().display()
            );
            println!("cargo:rustc-link-lib=static=clang_rt.builtins-aarch64-android");
        }

        bindings = bindings
            .clang_arg(format!("--target={target}"))
            .clang_arg(format!("--sysroot={}", sysroot.display()))
            .clang_arg(format!("-resource-dir={}", resource_dir.display()));
    }
    
    build.compile("imgui_android");

    let out_dir = env::var("OUT_DIR").unwrap();
    println!("cargo:rustc-link-search=native={}", out_dir);
    println!("cargo:rustc-link-lib=static=imgui_android");

    let out_path = PathBuf::from(&out_dir);
    bindings
        .generate()
        .expect("Unable to generate ImGui bindings")
        .write_to_file(out_path.join("imgui_bindings.rs"))
        .expect("Couldn't write bindings!");

    println!("cargo:rustc-link-lib=GLESv3");
    println!("cargo:rustc-link-lib=EGL");
    println!("cargo:rustc-link-lib=android");
    println!("cargo:rustc-link-lib=log");
    println!("cargo:rustc-link-lib=dl");
    println!("cargo:rustc-link-lib=c++_shared");
}