# Optional Zygisk integration

Enable the API-v2 Zygisk module entry and its C++ ABI adapter with:

```bash
cargo build --release --target aarch64-linux-android --features zygisk
```

Without `zygisk`, the Zygisk header, bridge, and entry symbol are not compiled.
The feature is Android-only and enables xDL as a dependency. Ordinary Android
builds also use xDL by default.

## Lifecycle and process filtering

The bridge uses the API-v2 C++ ABI and preserves the public Rust lifecycle
callbacks: `on_load`, `pre_app_specialize`, `post_app_specialize`,
`pre_server_specialize`, and `post_server_specialize`. The lifecycle object is
created at `onLoad()` as before, and user-provided `on_load` callbacks still run
in each injected process. Cognac's own native initialization remains deferred
until `postAppSpecialize()` in a selected app process.

`preAppSpecialize()` passes Zygisk's `AppSpecializeArgs::nice_name` to Rust.
Rust reads `processes.conf` from the module directory and matches the primary
and optional secondary process names exactly. Missing or invalid process
names/configuration deny Cognac's app startup. The borrowed API handle is
released after filtering and the selected app's pre-specialization callback.
System-server lifecycle callbacks remain available to custom implementations;
Cognac's implementation does not initialize native hooks there. Startup state
is process-local and idempotent, and Rust panics are contained at the FFI
boundary. The process-filter parser is also available as
`cognac::zygisk::ZygiskProcessFilter`.

The `post_app_specialize_with_vm` trait method is an additive extension for
integrations that need the current `JavaVM`; its default implementation
preserves the original `post_app_specialize` callback.

## Native and IL2CPP initialization

After app specialization, Cognac initializes its JNI helpers and schedules
native hook/integration setup. Dobby installs the Android window-size and EGL
swap hooks independently of optional IL2CPP support. IL2CPP discovery runs in
its own retrying worker; its failure does not prevent EGL integration from
initializing.

IL2CPP readiness is reported as three separate stages:

1. **`MappingReady`** — KittyMemory finds and validates the loaded
   `libil2cpp.so` mappings.
2. **`ExportsReady`** — Cognac matches the discovered base against public
   `dl_iterate_phdr` entries, opens the image with xDL's `xdl_open2`, resolves
   required exports with `xdl_sym`, and validates the function table.
3. **`SdkReady`** — the runtime reaches a safe initialization point and
   `il2cpp_domain_get()` returns a non-null domain.

`cognac::runtime_diagnostics()` reports native lifecycle and hook state.
`cognac::il2cpp_readiness_diagnostics()` reports mapping, export-table, and
SDK state with the most recent stage detail. A mapping or xDL handle alone
never means the SDK is ready.

xDL is used only for the already-loaded image exposed by the supported
process's public program-header enumeration. If KittyMemory finds the mapping
but `dl_iterate_phdr` cannot expose a matching entry in the current Zygisk
context, Cognac reports that capability limitation. It does not access another
linker namespace or use private linker APIs.

The Zygisk-enabled build produces `libcognac.so`. Use the
[Zygisk packaging guide](zygisk-packaging.md) to build and validate a
Magisk-app installable module ZIP for a supported ABI. The packager includes a
repository-root `processes.conf` automatically; pass `--process-config FILE`
to select a different configuration. If neither exists, the module remains
deny-by-default. Packaging validation checks the build output and ZIP
structure; it does not establish that a device loaded the module or resolved
IL2CPP exports.
