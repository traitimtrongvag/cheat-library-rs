# cognac

[![Build Android Libraries](https://github.com/traitimtrongvag/cheat-library-rs/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/traitimtrongvag/cheat-library-rs/actions/workflows/build.yml)
[![Cargo Tests](https://github.com/traitimtrongvag/cheat-library-rs/actions/workflows/cargo-test.yml/badge.svg?branch=main)](https://github.com/traitimtrongvag/cheat-library-rs/actions/workflows/cargo-test.yml)

![Demo](.github/assets/demo.gif)

Cognac is an Android menu template built primarily using Rust.

## Build

**Requirements:**
- Rust 1.90 or newer (recommended).
- Android NDK r25.

```bash
rustup target add \
  aarch64-linux-android \
  armv7-linux-androideabi \
  i686-linux-android \
  x86_64-linux-android
```

Configure the Android NDK toolchain and linker for your environment before building.

### arm64-v8a

```bash
cargo build --release --target aarch64-linux-android
```

### armeabi-v7a

```bash
cargo build --release --target armv7-linux-androideabi
```

### x86

```bash
cargo build --release --target i686-linux-android
```

### x86_64

```bash
cargo build --release --target x86_64-linux-android
```

See [docs](docs/README.md).

## License

MIT © [cognac](LICENSE)
