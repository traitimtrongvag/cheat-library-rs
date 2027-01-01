// Builds the Android C++ boundary, selects the matching Dobby archive, and
// generates the Rust declarations for the wrapper's exported functions.
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let target = env::var("TARGET").expect("Cargo did not provide TARGET");
    let target_os =
        env::var("CARGO_CFG_TARGET_OS").expect("Cargo did not provide CARGO_CFG_TARGET_OS");
    let zygisk_enabled = env::var_os("CARGO_FEATURE_ZYGISK").is_some();

    if target_os != "android" {
        if zygisk_enabled {
            panic!("The zygisk feature requires an Android target");
        }
        if env::var_os("CARGO_FEATURE_HOST_TESTS").is_none() {
            panic!("Unsupported Android ABI for Dobby: {target}");
        }

        let out_path = PathBuf::from(env::var("OUT_DIR").expect("Cargo did not provide OUT_DIR"));
        bindgen::Builder::default()
            .header("src/ImGui/imgui_wrapper.h")
            .clang_arg("-Isrc/ImGui")
            .clang_arg("-Isrc/ImGui/backends")
            .clang_arg("-x")
            .clang_arg("c++")
            .clang_arg("-std=c++17")
            .allowlist_function("^(ImGui_.*|DrawImGuiStyle_Wrapper)$")
            .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
            .generate()
            .expect("Unable to generate ImGui bindings")
            .write_to_file(out_path.join("imgui_bindings.rs"))
            .expect("Couldn't write bindings!");
        return;
    }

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
        panic!(
            "Dobby static archive not found: {}",
            dobby_archive.display()
        );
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
        .cpp_link_stdlib("c++_static")
        .cpp_link_stdlib_static(true)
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
    if target_os == "android" {
        build.define("IMGUI_IMPL_OPENGL_ES3", None);
    }

    if zygisk_enabled {
        let out_dir = PathBuf::from(env::var("OUT_DIR").expect("Cargo did not provide OUT_DIR"));
        let header_path = PathBuf::from("src/zygisk/Zygisk.hpp");
        // NDK Clang rejects two declaration-attribute placements in the
        // reference header; adjust only the generated copy, not the source.
        let header = fs::read_to_string(&header_path)
            .expect("Unable to read the reference Zygisk API header")
            .replace("\r\n", "\n");
        let incompatible = "[[gnu::visibility(\"default\")]] [[gnu::used]]\nextern \"C\" void";
        let compatible = "extern \"C\" [[gnu::visibility(\"default\")]] [[gnu::used]] void";
        if header.matches(incompatible).count() != 2 {
            panic!("Unexpected declaration layout in the reference Zygisk API header");
        }
        fs::write(
            out_dir.join("Zygisk.hpp"),
            header.replace(incompatible, compatible),
        )
        .expect("Unable to write the NDK-compatible Zygisk API header");

        for file in ["src/zygisk/Zygisk.hpp", "src/zygisk/bridge.cpp"] {
            println!("cargo:rerun-if-changed={file}");
        }
        build
            .include(&out_dir)
            .include("src/zygisk")
            .file("src/zygisk/bridge.cpp");
    }

    if env::var_os("CARGO_FEATURE_XDL").is_some() {
        let mut xdl = cc::Build::new();
        xdl.cpp(false)
            .flag("-std=c99")
            .flag("-fPIC")
            .define("XDL_COGNAC_PUBLIC_MAPPING_ONLY", None)
            .include("src/includes/xdl");
        xdl.target(&target);
        for file in [
            "src/includes/xdl/xdl.c",
            "src/includes/xdl/xdl_public_stubs.c",
            "src/includes/xdl/xdl_util.c",
        ] {
            xdl.file(file);
            println!("cargo:rerun-if-changed={file}");
        }
        for file in ["src/includes/xdl/LICENSE", "src/includes/xdl/VENDORED.txt"] {
            println!("cargo:rerun-if-changed={file}");
        }
        xdl.compile("xdl");
        println!("cargo:rustc-link-lib=static=xdl");
    }

    if env::var_os("CARGO_FEATURE_SUBSTRATE").is_some() {
        match target.as_str() {
            "armv7-linux-androideabi" | "i686-linux-android" | "x86_64-linux-android" => {
                let mut substrate = cc::Build::new();
                substrate
                    .cpp(true)
                    .flag("-std=c++17")
                    .flag("-fPIC")
                    .flag("-fno-rtti")
                    .flag("-fno-exceptions")
                    .include("src/includes/substrate")
                    .file("src/includes/substrate/SubstrateDebug.cpp")
                    .file("src/includes/substrate/SubstrateHook.cpp")
                    .file("src/includes/substrate/SubstratePosixMemory.cpp");
                substrate.target(&target);

                for file in [
                    "Buffer.hpp",
                    "CydiaSubstrate.h",
                    "SubstrateARM.hpp",
                    "SubstrateDebug.cpp",
                    "SubstrateDebug.hpp",
                    "SubstrateHook.cpp",
                    "SubstrateHook.h",
                    "SubstrateLog.hpp",
                    "SubstratePosixMemory.cpp",
                    "SubstrateX86.hpp",
                ] {
                    println!("cargo:rerun-if-changed=src/includes/substrate/{file}");
                }

                substrate.compile("substrate");

                if target != "armv7-linux-androideabi" {
                    let mut hde = cc::Build::new();
                    hde.include("src/includes/substrate")
                        .file("src/includes/substrate/hde64.c");
                    hde.target(&target);
                    hde.compile("substrate_hde64");
                    println!("cargo:rerun-if-changed=src/includes/substrate/hde64.c");
                    println!("cargo:rerun-if-changed=src/includes/substrate/hde64.h");
                    println!("cargo:rerun-if-changed=src/includes/substrate/table64.h");
                }
            }
            "aarch64-linux-android" => {
                println!(
                    "cargo:warning=The vendored Substrate implementation has no AArch64 hook backend; substrate API reports unavailable"
                );
            }
            _ => panic!("Substrate backend is unsupported for Android target {target}"),
        }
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

    if target_os == "android" {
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
            let builtins = resource_dir.join("lib/linux/libclang_rt.builtins-aarch64-android.a");

            if !builtins.is_file() {
                panic!(
                    "Android compiler builtins not found: {}",
                    builtins.display()
                );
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
    println!("cargo:rustc-link-lib=static=c++abi");
    println!("cargo:rustc-link-arg=-Wl,--exclude-libs,libc++_static.a");
    println!("cargo:rustc-link-arg=-Wl,--exclude-libs,libc++abi.a");
}
