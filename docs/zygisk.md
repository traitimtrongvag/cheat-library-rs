# Optional Zygisk integration

Enable the API-v2 Zygisk module entry and its C++ ABI adapter with:

```bash
cargo build --release --target aarch64-linux-android --features zygisk
```

Without `zygisk`, the header, bridge, and Zygisk entry symbol are not compiled.
This feature is Android-only; Cognac's existing JNI and Android native build
remain unchanged.

The bridge forwards Zygisk lifecycle callbacks into `src/zygisk/mod.rs`, where
`ZygiskLifecycle`, `ZygiskLoadApi`, and the borrowed pre-specialization
`ZygiskApi` define the Rust-facing API. The load callback exposes JNI method
hooking only while its `JNIEnv` is valid; pre-specialization exposes Zygisk
flags, options, file descriptors, and PLT hooks. The build keeps the copied
reference header unchanged and adjusts two
declaration attributes in an `OUT_DIR` copy because NDK Clang rejects their
original placement.
The API handle is exposed only before specialization; post-specialization
callbacks receive copied UID/GID values and cannot access Zygisk API methods.
Callback state is process-local and serialized, and panics are contained at
each Rust/C++ callback boundary.

The build produces `libcognac.so`. To install it as a Magisk Zygisk module,
package the ARM64 library at `zygisk/arm64-v8a.so` with a `module.prop` in the
module root. The reference project provides the API header and native-library
build only; it does not include a Magisk module package.
