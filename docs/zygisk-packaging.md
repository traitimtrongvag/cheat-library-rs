# Build and install a Zygisk module

The package script builds Cognac with the optional `zygisk` feature, verifies
the shared library's ELF architecture and exported `zygisk_module_entry`, and
creates a root-layout Magisk module ZIP. A single-ABI ZIP includes
`module.prop`, `customize.sh`, and its `zygisk/<ABI>.so` library. The
multi-ABI ZIP includes one library for each supported ABI and selects the
matching library using Magisk's `ARCH` value during installation. Supply a
`processes.conf` to enable Cognac in explicitly selected processes; a file at
the repository root is included automatically, or another file can be selected
with `--process-config`. Without either file, the module safely initializes no
processes. Its contents follow
the [official Magisk module structure](https://topjohnwu.github.io/Magisk/guides.html#magisk-modules).
The optional `META-INF` recovery installer is not included, so this ZIP is
intended for installation from the Magisk app.

## Prerequisites

- Rust and the Android target for the selected ABI.
- Android NDK toolchain, exposed with `ANDROID_NDK_HOME` (or
  `ANDROID_NDK_ROOT`) or with its LLVM tools on `PATH`.
- `python3`, for ZIP creation and integrity/layout validation.

For example, install the ARM64 target with:

```bash
rustup target add aarch64-linux-android
```

The script supports the four Android targets configured by Cognac and backed
by its Dobby archives: `arm64-v8a` (default), `armeabi-v7a`, `x86`, and
`x86_64`.

## Build

From the repository root:

```bash
scripts/package-zygisk.sh
```

By default this writes `dist/cognac-zygisk-arm64-v8a.zip`. Select another ABI
with `--abi` and optionally choose an output path with `--output`:

```bash
scripts/package-zygisk.sh --abi x86_64
scripts/package-zygisk.sh --abi armeabi-v7a --output /tmp/cognac-module.zip
scripts/package-zygisk.sh --abi all --output /tmp/cognac-multi-abi.zip
```

For multi-ABI packaging from previously built libraries, provide a directory
containing `arm64-v8a.so`, `armeabi-v7a.so`, `x86.so`, and `x86_64.so`:

```bash
scripts/package-zygisk.sh --abi all --prebuilt-dir /path/to/validated-libraries
```

Every selected library is checked for its ELF machine and exactly one exported
`zygisk_module_entry`. The generated archive is checked for its complete file
layout, file modes, metadata, and ZIP integrity. The `zygisk.yml` workflow
builds the four targets independently, uploads each validated library, then
packages and uploads one combined module. Its shared `processes.conf` contains
the safe placeholder `primary=com.example`; it does not use a local checkout's
process config.

Configure exact process names in a UTF-8 repository-root `processes.conf`:

```text
primary=example.app
secondary=example.app:worker
```

`primary` is required; add one `secondary` line for each explicitly allowed
additional process. Names are exact matches (no substring matching). The
runtime rejects empty, malformed, missing, oversized, or unavailable
configuration and process names, and does not initialize Cognac in those
cases.

The packager automatically includes this file at the module ZIP root and
validates it with the same Rust parser used at runtime. To use a different
configuration file, pass `--process-config FILE`; the selected file is copied
as `processes.conf`. If the option is omitted and no repository-root config
exists, the package remains deny-by-default. During Magisk installation,
`customize.sh` verifies the configured file exists under `$MODPATH` after
archive extraction. Magisk extracts ZIP-root entries into `$MODPATH` before
sourcing `customize.sh`; for this module the runtime configuration path is
`/data/adb/modules/cognac_zygisk/processes.conf`. Rust obtains the module
directory through Zygisk's `Api::getModuleDir()` and opens `processes.conf`
relative to that directory.

The Rust API also exposes `cognac::zygisk::ZygiskProcessFilter::parse` and
`matches` for validating this format and exact-match behavior.

The output ZIP is suitable for installation from the Magisk app. In Magisk,
enable Zygisk in Settings and reboot, then choose the generated ZIP from
**Modules > Install from storage** and reboot after installation. ZIP
generation and structural validation confirm the build and archive only; they
do not confirm that Magisk installed the module or that Zygisk loaded it at
runtime.

## Troubleshooting and removal

Check the Magisk app's installation log and module status first. For runtime
diagnostics, inspect Android logs, for example:

```bash
adb logcat -b all | grep -iE 'magisk|zygisk|cognac'
```

If the module causes problems, disable it in Magisk's Modules screen and
reboot, or create the module's `disable` marker under
`/data/adb/modules/cognac_zygisk/disable` with root access and reboot. To
remove it, uninstall the module from Magisk and reboot.

For general Zygisk lifecycle/API information, see [Zygisk integration](zygisk.md).
