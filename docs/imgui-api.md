# ImGui API foundation

## Current integration

Dear ImGui is vendored under `src/ImGui`. `build.rs` compiles the core, the
Android platform backend, the OpenGL3 renderer backend, and the project wrapper
into the native library. Android builds select GLES 3 and configure Bindgen
with the NDK target, sysroot, and Clang resource headers. Bindgen generates
declarations from `imgui_wrapper.h`.

The library boundary is:

1. `src/lib.rs` owns platform entry points and delegates to the Rust ImGui API.
2. `src/imgui_api.rs` is the Rust-facing API and converts Rust values into the
   narrow wrapper ABI.
3. `src/imgui_api/ffi.rs` privately includes generated Bindgen declarations.
4. `src/ImGui/imgui_wrapper.h` and `.cpp` define the C ABI and adapt calls to
   Dear ImGui.
5. Dear ImGui and its platform/renderer backends own context and graphics work.

Platform lifecycle and rendering calls must run on the graphics thread with
the matching graphics context current. Keep app-specific lifecycle and input
integration outside the reusable widget API.

## Boundaries and naming

- Rust API functions and modules use `snake_case`; public Rust types use
  `UpperCamelCase`; constants use `SCREAMING_SNAKE_CASE`.
- C ABI entry points use the existing `ImGui_*`/`DrawImGuiStyle_*` names and
  `extern "C"`. Keep generated declarations private to `imgui_api::ffi`.
- Keep C ABI arguments to scalar values, booleans, and borrowed buffers. Do
  not expose C++ classes, STL containers, templates, or ImGui internal types
  across the boundary.
- Platform-specific handles and backend calls belong behind the wrapper. Keep
  Android/EGL/JNI types out of the Rust-facing ImGui API.

## Ownership, lifetime, and threading

- Rust owns any `CString` passed to C++ and keeps it alive for the duration of
  the call. The wrapper must copy text if it needs to retain it after return.
- Mutable text buffers remain caller-owned and are borrowed only for the
  synchronous call. The existing `input_text` buffer must be NUL-terminated
  and its declared length must include writable terminator capacity; this
  requirement is not currently encoded in its Rust type.
- The ImGui context and renderer resources are owned by Dear ImGui and the
  backend. Do not return pointers into `ImGuiIO`, draw data, or other
  context-owned structures through the public Rust API.
- Initialize, begin/render frames, and handle ImGui state only on the graphics
  thread while the matching graphics context is current. Do not share
  context-owned pointers across threads.
- `Ui::wants_text_input()` exposes Dear ImGui's current text-input request.
  The most recently rendered frame's request is also cached for host polling
  via `cognac_wants_text_input()`. The C ABI can also notify a registered
  visibility callback on request transitions. Callbacks are serialized on the
  thread draining pending transitions and may run on frame, EGL-hook, or
  lifecycle callers. They must enqueue UI work and reread the current request
  with `cognac_wants_text_input()` on Android's UI thread before using the
  host's focused View. Cognac does not infer a View from an application
  Context or call the IME itself.
  The NDK adapter forwards keys, not Unicode text. Hosts can queue committed
  IME text with `platform::android::queue_committed_text`; composing text and
  IME edit commands are not bridged.
- If a future API passes an `ANativeWindow`, specify whether the wrapper
  borrows or retains it; retained Android native windows require balanced
  acquire/release ownership.

## Errors and API extension

- Do not allow Rust panics or C++ exceptions to cross an FFI boundary. C++ is
  currently built with exceptions disabled.
- Keep initialization failures visible through Rust/platform callers rather
  than silently continuing.
- Existing text-taking helpers use `CString::new(...).unwrap()`. Treat them as
  legacy behavior: new Rust-facing calls should validate interior NUL bytes
  and return a typed `Result` instead of panicking. Do not introduce a
  repository-wide error abstraction solely for ImGui.
- Add future helpers at the Rust API layer first. Add a C wrapper only when it
  needs C++/ImGui semantics, then add its declaration to the wrapper header
  and keep Bindgen allowlisting aligned with that ABI.
- Prefer small, composable API calls and Rust-owned values. Keep frame/context
  preconditions explicit; do not add global state, widget registries, or
  speculative abstractions before a concrete use case requires them.
- Preserve existing Rust-facing function names while auditing call sites.
  Deprecate or replace unsafe legacy contracts only in a focused change with
  migration notes and validation.

## Preserve, refactor, and review

- Preserve the vendored ImGui core and platform/renderer backends.
- Keep the wrapper C ABI as the sole Rust-to-C++ boundary. Bindgen allowlists
  project wrapper functions, and its generated module is private; system
  header declarations may still appear in generated output.
- The existing Rust convenience functions are a low-level façade, not yet a
  complete reusable widget API. Review their validation and frame/thread
  preconditions before expanding them.
- Legacy helper files such as `ImguiPP.*`, `Call_ImGui.h`, `Themes.h`, and
  `Touch.h` are not part of the current build list or Rust API call path. Audit
  their provenance and consumers before porting or removing them.
