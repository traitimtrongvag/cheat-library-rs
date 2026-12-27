# cognac

> Android menu template built primarily using Rust.

[![Build Android Libraries](https://github.com/traitimtrongvag/cheat-library-rs/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/traitimtrongvag/cheat-library-rs/actions/workflows/build.yml)
[![Cargo Tests](https://github.com/traitimtrongvag/cheat-library-rs/actions/workflows/cargo-test.yml/badge.svg?branch=main)](https://github.com/traitimtrongvag/cheat-library-rs/actions/workflows/cargo-test.yml)
![Rust](https://img.shields.io/badge/Rust-1.90%2B-orange?logo=rust)
![Android NDK](https://img.shields.io/badge/Android_NDK-r25-brightgreen?logo=android)
![License](https://img.shields.io/github/license/traitimtrongvag/cognac)

![Demo](.github/assets/demo.gif)

---

## Requirements

- Rust 1.90 or newer (recommended).
- Android NDK r25 (tested and compatible).

## Build Locally

Install the required Rust targets:

```bash
rustup target add \
  aarch64-linux-android \
  armv7-linux-androideabi \
  i686-linux-android \
  x86_64-linux-android
```

Configure the Android NDK toolchain and linker for your environment before building.

**arm64-v8a**
```bash
cargo build --release --target aarch64-linux-android
```

**armeabi-v7a**
```bash
cargo build --release --target armv7-linux-androideabi
```

**x86**
```bash
cargo build --release --target i686-linux-android
```

**x86_64**
```bash
cargo build --release --target x86_64-linux-android
```

The compiled native library is located in `target/<target>/release/`.

See [docs](docs/README.md) for integration and API documentation.

---

## CI/CD

GitHub Actions workflows are included:

- **Build Android Libraries** — builds the supported Android ABIs.
- **Cargo Tests** — runs the project's host tests.

Build artifacts are available from [GitHub Actions](https://github.com/traitimtrongvag/cognac/actions).

---

## License

MIT © [cognac](LICENSE)
