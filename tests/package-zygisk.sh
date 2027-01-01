#!/usr/bin/env bash
set -Eeuo pipefail

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
test_dir="$(mktemp -d "${TMPDIR:-/tmp}/cognac-package-zygisk-test.XXXXXX")"
trap 'rm -rf -- "$test_dir"' EXIT

fixture="$test_dir/repo"
fake_bin="$test_dir/bin"
mkdir -p "$fixture/scripts" "$fixture/src/zygisk" \
    "$fixture/target/aarch64-linux-android/release" "$fake_bin"
cp "$repo_root/scripts/package-zygisk.sh" "$fixture/scripts/"
cp "$repo_root/scripts/validate-zygisk-processes.rs" "$fixture/scripts/"
cp "$repo_root/src/zygisk/process_filter.rs" "$fixture/src/zygisk/"
printf 'AArch64\n' \
    >"$fixture/target/aarch64-linux-android/release/libcognac.so"

cat >"$fake_bin/cargo" <<'EOF'
#!/usr/bin/env bash
case "$1" in
    build) exit 0 ;;
    metadata)
        printf '%s\n' '{"packages":[{"name":"cognac","version":"0.1.0"}]}'
        ;;
    *) exit 1 ;;
esac
EOF
cat >"$fake_bin/llvm-readelf" <<'EOF'
#!/usr/bin/env bash
printf '  Machine: %s\n' "$(cat -- "$2")"
EOF
cat >"$fake_bin/llvm-nm" <<'EOF'
#!/usr/bin/env bash
[[ "${MISSING_ZYGISK_ENTRY:-}" != "$3" ]] || exit 0
printf '00000000 T zygisk_module_entry\n'
EOF
chmod +x "$fake_bin/cargo" "$fake_bin/llvm-readelf" "$fake_bin/llvm-nm"

export PATH="$fake_bin:$PATH"
export LLVM_READELF="$fake_bin/llvm-readelf"
export LLVM_NM="$fake_bin/llvm-nm"

printf 'primary=example.app\n' >"$fixture/processes.conf"
(
    cd "$fixture"
    bash scripts/package-zygisk.sh --output "$test_dir/with-root-config.zip"
)
python3 - "$test_dir/with-root-config.zip" <<'PY'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as package:
    assert "processes.conf" in package.namelist()
    assert package.read("processes.conf") == b"primary=example.app\n"
    customize = package.read("customize.sh").decode()
    assert "Configured processes.conf is missing from the installed module." in customize
PY

rm -- "$fixture/processes.conf"
(
    cd "$fixture"
    bash scripts/package-zygisk.sh --output "$test_dir/without-config.zip"
)
python3 - "$test_dir/without-config.zip" <<'PY'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as package:
    assert "processes.conf" not in package.namelist()
    customize = package.read("customize.sh").decode()
    assert "No processes.conf: Cognac stays disabled by default." in customize
PY

printf 'primary=invalid process name\n' >"$fixture/processes.conf"
if (
    cd "$fixture"
    bash scripts/package-zygisk.sh --output "$test_dir/invalid-config.zip"
); then
    printf 'expected invalid process configuration to fail packaging\n' >&2
    exit 1
fi
[[ ! -e "$test_dir/invalid-config.zip" ]]

prebuilt="$test_dir/prebuilt"
mkdir -p "$prebuilt"
printf 'AArch64\n' >"$prebuilt/arm64-v8a.so"
printf 'ARM\n' >"$prebuilt/armeabi-v7a.so"
printf 'Intel 80386\n' >"$prebuilt/x86.so"
printf 'Advanced Micro Devices X86-64\n' >"$prebuilt/x86_64.so"
printf 'primary=com.example\n' >"$test_dir/shared-processes.conf"
(
    cd "$fixture"
    bash scripts/package-zygisk.sh \
        --abi all \
        --prebuilt-dir "$prebuilt" \
        --process-config "$test_dir/shared-processes.conf" \
        --output "$test_dir/multi-abi.zip"
)
mkdir -p "$test_dir/multi-extracted"
python3 - "$test_dir/multi-abi.zip" "$test_dir/multi-extracted" <<'PY'
import sys
import zipfile

abis = {
    "arm64-v8a": b"AArch64\n",
    "armeabi-v7a": b"ARM\n",
    "x86": b"Intel 80386\n",
    "x86_64": b"Advanced Micro Devices X86-64\n",
}
expected = {
    "module.prop",
    "customize.sh",
    "processes.conf",
    *(f"zygisk/{abi}.so" for abi in abis),
}
with zipfile.ZipFile(sys.argv[1]) as package:
    assert set(package.namelist()) == expected
    assert package.testzip() is None
    assert package.read("processes.conf") == b"primary=com.example\n"
    customize = package.read("customize.sh").decode()
    for architecture in ("arm64", "arm)", "x86)", "x64)"):
        assert architecture in customize
    for abi, machine in abis.items():
        assert package.read(f"zygisk/{abi}.so") == machine
    for info in package.infolist():
        mode = (info.external_attr >> 16) & 0o777
        assert mode == (0o755 if info.filename == "customize.sh" else 0o644)
    package.extractall(sys.argv[2])
PY

for arch in arm64 arm x86 x64; do
    ARCH="$arch" MODPATH="$test_dir/multi-extracted" ZYGISK_ENABLED=1 \
        bash -c 'abort() { printf "%s\n" "$*" >&2; exit 1; }; ui_print() { :; }; . "$1"' \
        -- "$test_dir/multi-extracted/customize.sh"
done
if ARCH=mips MODPATH="$test_dir/multi-extracted" ZYGISK_ENABLED=1 \
    bash -c 'abort() { exit 1; }; ui_print() { :; }; . "$1"' \
    -- "$test_dir/multi-extracted/customize.sh"; then
    printf 'expected the multi-ABI installer to reject unsupported architectures\n' >&2
    exit 1
fi

cp -- "$prebuilt/x86.so" "$test_dir/x86.so"
printf 'ARM\n' >"$prebuilt/x86.so"
if (
    cd "$fixture"
    bash scripts/package-zygisk.sh \
        --abi all \
        --prebuilt-dir "$prebuilt" \
        --process-config "$test_dir/shared-processes.conf" \
        --output "$test_dir/wrong-architecture.zip"
); then
    printf 'expected an ABI architecture mismatch to fail packaging\n' >&2
    exit 1
fi
[[ ! -e "$test_dir/wrong-architecture.zip" ]]
cp -- "$test_dir/x86.so" "$prebuilt/x86.so"

if (
    cd "$fixture"
    MISSING_ZYGISK_ENTRY="$prebuilt/x86_64.so" \
        bash scripts/package-zygisk.sh \
            --abi all \
            --prebuilt-dir "$prebuilt" \
            --process-config "$test_dir/shared-processes.conf" \
            --output "$test_dir/missing-entry.zip"
); then
    printf 'expected a missing Zygisk entry symbol to fail packaging\n' >&2
    exit 1
fi
[[ ! -e "$test_dir/missing-entry.zip" ]]

rm -- "$prebuilt/x86_64.so"
if (
    cd "$fixture"
    bash scripts/package-zygisk.sh \
        --abi all \
        --prebuilt-dir "$prebuilt" \
        --process-config "$test_dir/shared-processes.conf" \
        --output "$test_dir/missing-abi.zip"
); then
    printf 'expected missing ABI library to fail multi-ABI packaging\n' >&2
    exit 1
fi
[[ ! -e "$test_dir/missing-abi.zip" ]]

printf 'Zygisk packaging regression tests passed.\n'
