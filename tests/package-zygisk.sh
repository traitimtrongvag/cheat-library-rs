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
printf 'fake arm64 shared library\n' \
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
printf '  Machine: AArch64\n'
EOF
cat >"$fake_bin/llvm-nm" <<'EOF'
#!/usr/bin/env bash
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

printf 'Zygisk packaging regression tests passed.\n'
