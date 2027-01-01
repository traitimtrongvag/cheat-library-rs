#!/usr/bin/env bash
set -Eeuo pipefail

usage() {
    cat <<'EOF'
Usage: scripts/package-zygisk.sh [--abi ABI|all] [--prebuilt-dir DIR]
                                 [--process-config FILE] [--output ZIP]

Build and validate an installable Magisk-app Zygisk module ZIP.

Supported ABIs: arm64-v8a, armeabi-v7a, x86, x86_64
Use --abi all for one module containing all four ABIs.
Default ABI: arm64-v8a; default output: dist/cognac-zygisk-<ABI>.zip
The all-ABI output defaults to dist/cognac-zygisk-multi-abi.zip.
--prebuilt-dir packages <ABI>.so libraries from that directory without rebuilding.
Repository-root processes.conf is included automatically; without a config file
the module denies all processes at runtime. --process-config overrides the file.
EOF
}

fail() {
    printf 'error: %s\n' "$*" >&2
    exit 1
}

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
repo_root="$(cd -- "$script_dir/.." && pwd -P)"
caller_dir="$PWD"

abi="arm64-v8a"
prebuilt_dir_input=""
custom_output=""
custom_process_config=""
while (($#)); do
    case "$1" in
        --abi)
            (($# >= 2)) || fail "--abi requires a value"
            abi="$2"
            shift 2
            ;;
        --abi=*)
            abi="${1#*=}"
            shift
            ;;
        --prebuilt-dir)
            (($# >= 2)) || fail "--prebuilt-dir requires a value"
            prebuilt_dir_input="$2"
            shift 2
            ;;
        --prebuilt-dir=*)
            prebuilt_dir_input="${1#*=}"
            shift
            ;;
        --output)
            (($# >= 2)) || fail "--output requires a path"
            custom_output="$2"
            shift 2
            ;;
        --output=*)
            custom_output="${1#*=}"
            shift
            ;;
        --process-config)
            (($# >= 2)) || fail "--process-config requires a path"
            custom_process_config="$2"
            shift 2
            ;;
        --process-config=*)
            custom_process_config="${1#*=}"
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            fail "unknown argument: $1"
            ;;
    esac
done

abi_target() {
    case "$1" in
        arm64-v8a) printf '%s\n' aarch64-linux-android ;;
        armeabi-v7a) printf '%s\n' armv7-linux-androideabi ;;
        x86) printf '%s\n' i686-linux-android ;;
        x86_64) printf '%s\n' x86_64-linux-android ;;
        *) fail "unsupported ABI '$1' (supported: arm64-v8a, armeabi-v7a, x86, x86_64)" ;;
    esac
}

abi_elf_machine() {
    case "$1" in
        arm64-v8a) printf '%s\n' AArch64 ;;
        armeabi-v7a) printf '%s\n' ARM ;;
        x86) printf '%s\n' 'Intel 80386' ;;
        x86_64) printf '%s\n' 'Advanced Micro Devices X86-64' ;;
        *) fail "unsupported ABI '$1' (supported: arm64-v8a, armeabi-v7a, x86, x86_64)" ;;
    esac
}

abi_magisk_arch() {
    case "$1" in
        arm64-v8a) printf '%s\n' arm64 ;;
        armeabi-v7a) printf '%s\n' arm ;;
        x86) printf '%s\n' x86 ;;
        x86_64) printf '%s\n' x64 ;;
        *) fail "unsupported ABI '$1' (supported: arm64-v8a, armeabi-v7a, x86, x86_64)" ;;
    esac
}

if [[ "$abi" == "all" ]]; then
    selected_abis=(arm64-v8a armeabi-v7a x86 x86_64)
else
    abi_target "$abi" >/dev/null
    selected_abis=("$abi")
fi

prebuilt_dir=""
if [[ -n "$prebuilt_dir_input" ]]; then
    if [[ "$prebuilt_dir_input" == /* ]]; then
        prebuilt_dir="$prebuilt_dir_input"
    else
        prebuilt_dir="$caller_dir/$prebuilt_dir_input"
    fi
    [[ -d "$prebuilt_dir" && -r "$prebuilt_dir" ]] ||
        fail "prebuilt library directory is not readable: $prebuilt_dir_input"
fi

process_config_path=""
root_process_config="$repo_root/processes.conf"
if [[ -n "$custom_process_config" ]]; then
    if [[ "$custom_process_config" == /* ]]; then
        process_config_path="$custom_process_config"
    else
        process_config_path="$caller_dir/$custom_process_config"
    fi
    [[ -f "$process_config_path" && -r "$process_config_path" ]] ||
        fail "process config must be a readable regular file: $custom_process_config"
elif [[ -e "$root_process_config" || -L "$root_process_config" ]]; then
    process_config_path="$root_process_config"
    [[ -f "$process_config_path" && -r "$process_config_path" ]] ||
        fail "repository-root process config must be a readable regular file: $process_config_path"
fi

if [[ -n "$custom_process_config" && \
      ( -e "$root_process_config" || -L "$root_process_config" ) && \
      "$process_config_path" != "$root_process_config" ]]; then
    printf 'Using --process-config override; repository-root processes.conf is not packaged.\n' >&2
fi

has_process_config=0
if [[ -n "$process_config_path" ]]; then
    has_process_config=1
fi

validator_dir=""
temp_dir=""
cleanup() {
    for path in "$validator_dir" "$temp_dir"; do
        if [[ -n "$path" && -d "$path" ]]; then
            rm -rf -- "$path"
        fi
    done
}
trap cleanup EXIT

if [[ "$has_process_config" -eq 1 ]]; then
    rustc_command="${RUSTC:-rustc}"
    command -v "$rustc_command" >/dev/null 2>&1 ||
        fail "rustc is required to validate processes.conf"
    validator_dir="$(mktemp -d "${TMPDIR:-/tmp}/cognac-zygisk-config.XXXXXX")" ||
        fail "unable to create a temporary process-config validation directory"
    "$rustc_command" --edition=2021 \
        "$repo_root/scripts/validate-zygisk-processes.rs" \
        -o "$validator_dir/validate-zygisk-processes" ||
        fail "unable to compile process-config validator"
    "$validator_dir/validate-zygisk-processes" "$process_config_path" ||
        fail "process config is invalid: $process_config_path"
fi

for root in "${ANDROID_NDK_HOME:-}" "${ANDROID_NDK_ROOT:-}" "${NDK_HOME:-}"; do
    [[ -n "$root" ]] || continue
    for candidate in "$root"/toolchains/llvm/prebuilt/*/bin; do
        if [[ -x "$candidate/aarch64-linux-android21-clang++" ]]; then
            PATH="$candidate:$PATH"
            export PATH
            break 2
        fi
    done
done

resolve_llvm_tool() {
    local name="$1"
    local configured="$2"
    local root candidate

    if [[ -n "$configured" ]]; then
        [[ -x "$configured" ]] || fail "$name is not executable: $configured"
        printf '%s\n' "$configured"
        return
    fi

    for root in "${ANDROID_NDK_HOME:-}" "${ANDROID_NDK_ROOT:-}" "${NDK_HOME:-}"; do
        [[ -n "$root" ]] || continue
        for candidate in "$root"/toolchains/llvm/prebuilt/*/bin/"$name"; do
            if [[ -x "$candidate" ]]; then
                printf '%s\n' "$candidate"
                return
            fi
        done
    done

    command -v "$name" || fail "could not find $name; set ANDROID_NDK_HOME or add the NDK LLVM tools to PATH"
}

llvm_readelf="$(resolve_llvm_tool llvm-readelf "${LLVM_READELF:-}")"
llvm_nm="$(resolve_llvm_tool llvm-nm "${LLVM_NM:-}")"

command -v cargo >/dev/null 2>&1 || fail "cargo is required"
command -v python3 >/dev/null 2>&1 || fail "python3 is required"

validate_library() {
    local path="$1"
    local context="$2"
    local expected_machine="$3"
    local header machine entry_count

    header="$("$llvm_readelf" -h "$path")" || fail "unable to inspect $context ELF header: $path"
    machine="$(awk -F: '/Machine:/ { sub(/^[[:space:]]+/, "", $2); print $2; exit }' <<<"$header")"
    [[ "$machine" == "$expected_machine" ]] ||
        fail "$context architecture mismatch (expected $expected_machine, found ${machine:-unknown})"

    entry_count="$("$llvm_nm" -D --defined-only "$path" |
        awk '$NF == "zygisk_module_entry" { count++ } END { print count + 0 }')" ||
        fail "unable to inspect $context dynamic symbols: $path"
    [[ "$entry_count" == "1" ]] ||
        fail "$context must export zygisk_module_entry exactly once (found $entry_count)"
}

cd "$repo_root"
declare -A libraries
for selected_abi in "${selected_abis[@]}"; do
    expected_machine="$(abi_elf_machine "$selected_abi")"
    if [[ -n "$prebuilt_dir" ]]; then
        library="$prebuilt_dir/$selected_abi.so"
        [[ -f "$library" && -r "$library" ]] ||
            fail "prebuilt library is missing or unreadable for $selected_abi: $library"
        printf 'Validating prebuilt Cognac library for %s...\n' "$selected_abi"
    else
        target="$(abi_target "$selected_abi")"
        printf 'Building Cognac for %s (%s) with the zygisk feature...\n' "$selected_abi" "$target"
        cargo build --release --target "$target" --features zygisk ||
            fail "Cognac build failed for $selected_abi ($target)"
        library="$repo_root/target/$target/release/libcognac.so"
        [[ -f "$library" ]] ||
            fail "build succeeded but shared library is missing for $selected_abi: $library"
    fi
    validate_library "$library" "$selected_abi library" "$expected_machine"
    libraries["$selected_abi"]="$library"
done

metadata_json="$(cargo metadata --format-version 1 --no-deps)" ||
    fail "cargo metadata failed"
mapfile -t metadata < <(
    python3 -c '
import json, re, sys
data = json.load(sys.stdin)
package = next((p for p in data["packages"] if p["name"] == "cognac"), None)
if package is None:
    raise SystemExit("Cargo metadata does not contain package cognac")
version = package["version"]
match = re.fullmatch(r"([0-9]+)\.([0-9]+)\.([0-9]+)(?:[-+].*)?", version)
if not match:
    raise SystemExit(f"cannot generate Magisk versionCode from Cargo version {version!r}")
major, minor, patch = map(int, match.groups())
if max(major, minor, patch) >= 1000:
    raise SystemExit("Cargo version components must each be below 1000 for versionCode generation")
print(version)
print(major * 1_000_000 + minor * 1_000 + patch)
' <<<"$metadata_json"
) || fail "unable to derive module version metadata"
[[ "${#metadata[@]}" -eq 2 ]] || fail "invalid version metadata returned by cargo"
version="${metadata[0]}"
version_code="${metadata[1]}"

if [[ -n "$custom_output" ]]; then
    [[ "$custom_output" == /* ]] && output_path="$custom_output" ||
        output_path="$caller_dir/$custom_output"
else
    if [[ "$abi" == "all" ]]; then
        output_path="$repo_root/dist/cognac-zygisk-multi-abi.zip"
    else
        output_path="$repo_root/dist/cognac-zygisk-$abi.zip"
    fi
fi
output_parent="$(dirname -- "$output_path")"
output_name="$(basename -- "$output_path")"
[[ "$output_name" == *.zip ]] || fail "output filename must end in .zip: $output_path"
mkdir -p -- "$output_parent"
output_parent="$(cd -- "$output_parent" && pwd -P)"
output_path="$output_parent/$output_name"
[[ ! -d "$output_path" ]] || fail "output path is a directory: $output_path"

temp_dir="$(mktemp -d "$output_parent/.cognac-zygisk-package.XXXXXX")" ||
    fail "unable to create a temporary package directory in $output_parent"
stage="$temp_dir/module"
mkdir -p -- "$stage/zygisk"
for selected_abi in "${selected_abis[@]}"; do
    install -m 0644 -- "${libraries[$selected_abi]}" "$stage/zygisk/$selected_abi.so"
done
if [[ "$abi" == "all" ]]; then
    module_description="Cognac optional Zygisk integration for all supported ABIs"
else
    module_description="Cognac optional Zygisk integration for $abi"
fi
cat >"$stage/module.prop" <<EOF
id=cognac_zygisk
name=Cognac Zygisk
version=$version
versionCode=$version_code
author=Cognac contributors
description=$module_description
EOF
if [[ "$abi" == "all" ]]; then
    cat >"$stage/customize.sh" <<'EOF'
case "${ARCH:-}" in
    arm64) zygisk_library="arm64-v8a.so" ;;
    arm) zygisk_library="armeabi-v7a.so" ;;
    x86) zygisk_library="x86.so" ;;
    x64) zygisk_library="x86_64.so" ;;
    *) abort "This module does not support device architecture '${ARCH:-unknown}'." ;;
esac
if [ ! -r "$MODPATH/zygisk/$zygisk_library" ]; then
    abort "The Zygisk library for ${ARCH:-unknown} is missing from the installed module."
fi
EOF
else
    magisk_arch="$(abi_magisk_arch "$abi")"
    cat >"$stage/customize.sh" <<EOF
if [ "\${ARCH:-}" != "$magisk_arch" ]; then
    abort "This package targets $abi devices only."
fi
if [ ! -r "\$MODPATH/zygisk/$abi.so" ]; then
    abort "The $abi Zygisk library is missing from the installed module."
fi
EOF
fi
if [[ "$has_process_config" -eq 1 ]]; then
    cat >>"$stage/customize.sh" <<'EOF'
if [ ! -r "$MODPATH/processes.conf" ]; then
    abort "Configured processes.conf is missing from the installed module."
fi
EOF
else
    cat >>"$stage/customize.sh" <<'EOF'
if [ ! -r "$MODPATH/processes.conf" ]; then
    ui_print "No processes.conf: Cognac stays disabled by default."
fi
EOF
fi
cat >>"$stage/customize.sh" <<EOF
if [ "\${ZYGISK_ENABLED:-0}" != "1" ]; then
    ui_print "Warning: Zygisk is not enabled; enable it in Magisk and reboot."
fi
ui_print "Cognac Zygisk module files installed for $abi."
EOF
chmod 0644 "$stage/module.prop"
chmod 0755 "$stage/customize.sh"
if [[ -n "$process_config_path" ]]; then
    install -m 0644 -- "$process_config_path" "$stage/processes.conf"
    "$validator_dir/validate-zygisk-processes" "$stage/processes.conf" ||
        fail "staged process config is invalid: $process_config_path"
fi

archive="$temp_dir/module.zip"
packaged_library_dir="$temp_dir/packaged-libraries"
mkdir -p -- "$packaged_library_dir"
abi_csv="$(IFS=,; printf '%s' "${selected_abis[*]}")"
python3 - "$stage" "$archive" "$packaged_library_dir" "$abi_csv" "$version" "$version_code" "$has_process_config" <<'PY'
import os
import re
import shutil
import stat
import sys
import zipfile

stage, archive, packaged_library_dir, abi_csv, version, version_code, has_process_config = sys.argv[1:]
abis = abi_csv.split(",")
expected = {
    "module.prop",
    "customize.sh",
    *(f"zygisk/{abi}.so" for abi in abis),
}
if has_process_config == "1":
    expected.add("processes.conf")

actual = set()
for root, dirs, files in os.walk(stage):
    dirs.sort()
    files.sort()
    for filename in files:
        path = os.path.join(root, filename)
        actual.add(os.path.relpath(path, stage).replace(os.sep, "/"))
if actual != expected:
    raise SystemExit(f"staging contents mismatch: expected {sorted(expected)}, found {sorted(actual)}")

with open(os.path.join(stage, "module.prop"), encoding="utf-8") as prop_file:
    fields = {}
    for line in prop_file:
        line = line.rstrip("\n")
        if "=" not in line:
            raise SystemExit(f"invalid module.prop line: {line!r}")
        key, value = line.split("=", 1)
        if key in fields:
            raise SystemExit(f"duplicate module.prop key: {key}")
        fields[key] = value
required = {"id", "name", "version", "versionCode", "author", "description"}
if not required.issubset(fields):
    raise SystemExit(f"module.prop is missing fields: {sorted(required - fields.keys())}")
if not re.fullmatch(r"[a-zA-Z][a-zA-Z0-9._-]+", fields["id"]):
    raise SystemExit("module.prop has an invalid module id")
if not fields["versionCode"].isdigit():
    raise SystemExit("module.prop versionCode must be an integer")
if fields["version"] != version or fields["versionCode"] != version_code:
    raise SystemExit("module.prop version differs from Cargo package metadata")

with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as output:
    for relative in sorted(expected):
        source = os.path.join(stage, *relative.split("/"))
        info = zipfile.ZipInfo(relative, date_time=(2024, 1, 1, 0, 0, 0))
        info.create_system = 3
        mode = 0o755 if relative == "customize.sh" else 0o644
        info.external_attr = (stat.S_IFREG | mode) << 16
        info.compress_type = zipfile.ZIP_DEFLATED
        with open(source, "rb") as source_file:
            output.writestr(info, source_file.read())

with zipfile.ZipFile(archive, "r") as package:
    names = package.namelist()
    if len(names) != len(set(names)):
        raise SystemExit("ZIP contains duplicate paths")
    if set(names) != expected:
        raise SystemExit(f"ZIP layout mismatch: found {sorted(names)}")
    if package.testzip() is not None:
        raise SystemExit("ZIP CRC/integrity check failed")
    if any(name.startswith("/") or ".." in name.split("/") for name in names):
        raise SystemExit("ZIP contains an unsafe archive path")
    archived_prop = {}
    with package.open("module.prop") as prop_file:
        for raw_line in prop_file:
            line = raw_line.decode("utf-8").rstrip("\n")
            key, separator, value = line.partition("=")
            if not separator or key in archived_prop:
                raise SystemExit(f"invalid module.prop in ZIP: {line!r}")
            archived_prop[key] = value
    if archived_prop != fields:
        raise SystemExit("ZIP module.prop does not match generated module metadata")
    if has_process_config == "1":
        with open(os.path.join(stage, "processes.conf"), "rb") as source:
            expected_config = source.read()
        if package.read("processes.conf") != expected_config:
            raise SystemExit("ZIP processes.conf differs from validated staging file")
    for info in package.infolist():
        expected_mode = 0o755 if info.filename == "customize.sh" else 0o644
        actual_mode = (info.external_attr >> 16) & 0o777
        if actual_mode != expected_mode:
            raise SystemExit(f"unexpected archive permissions for {info.filename}: {oct(actual_mode)}")
    for abi in abis:
        with package.open(f"zygisk/{abi}.so") as source:
            with open(os.path.join(packaged_library_dir, f"{abi}.so"), "wb") as target:
                shutil.copyfileobj(source, target)
PY

[[ -s "$archive" ]] || fail "ZIP generation failed"
for selected_abi in "${selected_abis[@]}"; do
    packaged_library="$packaged_library_dir/$selected_abi.so"
    [[ -s "$packaged_library" ]] ||
        fail "ZIP does not contain a readable $selected_abi library"
    validate_library "$packaged_library" "packaged $selected_abi library" \
        "$(abi_elf_machine "$selected_abi")"
done
mv -f -- "$archive" "$output_path" || fail "unable to write ZIP to $output_path"
printf 'Validated Magisk-app module ZIP: %s\n' "$output_path"
printf 'ABIs: %s; exported zygisk_module_entry: exactly once for each ABI\n' \
    "${selected_abis[*]}"
if [[ "$has_process_config" -eq 1 ]]; then
    printf 'Process filter: processes.conf included; malformed or unavailable config denies all\n'
else
    printf 'Process filter: no processes.conf; all processes denied by default\n'
fi
