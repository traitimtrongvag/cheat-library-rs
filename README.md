# cheat-library-rs

An experimental, reusable Android ImGui template written in Rust. It provides
an EGL/OpenGL ES overlay, Android input forwarding, Unity input integration,
IL2CPP runtime helpers, and both Rust and C APIs. The bundled overlay includes
generic checkbox examples that can be adapted by application developers.

Build the Android ARM64 library with:

```bash
cargo build --release --target aarch64-linux-android
```

See [`docs/README.md`](docs/README.md) for the API and integration guides.
