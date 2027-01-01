# Android integration

The native overlay startup is package-independent. `JNI_OnLoad` stores the VM
handle used by the built-in volume helper, initializes logging, and schedules
hook startup. The helper uses Android's `ActivityThread`/`AudioManager` APIs;
volume sampling begins on the render path and records the first successful
value as a baseline, so startup alone does not open or close the menu.

## Initialization and component boundaries

The ordinary JNI and optional Zygisk entry points feed the same gated native
initialization coordinator. It starts Dobby hook installation and EGL
integration independently from IL2CPP discovery. The EGL swap hook initializes
and renders the overlay on the render thread; IL2CPP discovery can retry or
remain unavailable without preventing that path from running.

KittyMemory discovers and validates `libil2cpp.so` mappings. On Android,
Cognac matches the discovered base against public `dl_iterate_phdr` entries,
uses xDL's `xdl_open2` to open that already-loaded image, then resolves
exports with `xdl_sym`. The Rust SDK validates its required function table and
checks for a non-null IL2CPP domain before reporting readiness. Mapping,
exports, and SDK readiness remain separately observable through
`il2cpp_readiness_diagnostics()`. A mapping or xDL handle alone is not SDK
readiness.

Dobby owns native hook installation; xDL is only the symbol-resolution
backend. Unity input hooks are attempted after the SDK is ready and are
independent of Dobby's Android window/EGL hooks. The Unity hooks suppress
Unity's legacy touch or mouse input while ImGui captures the pointer; they do
not acquire Android input or change host event dispatch. Hook and IL2CPP
failures are available through `runtime_diagnostics()` and
`il2cpp_readiness_diagnostics()`.

The Zygisk API-v2 adapter preserves its public lifecycle callbacks and filters
app processes during pre-specialization. User-provided `on_load` callbacks
retain their original timing; Cognac's JNI helpers and native initialization
run only after app specialization in a selected process. See
[Zygisk integration](zygisk.md) for the exact filter format, lifecycle, and
linker-visibility limitation.

## Android helpers

The Rust API exposes `get_android_package_info()` for the app package and
version, `get_android_build_info()` for the Android SDK/release and native ABI,
and `get_media_volume()` for the current media-stream volume. JNI-dependent
helpers return an error or an empty clipboard result when the VM or application
context is unavailable. Android 10+ may restrict clipboard reads while the app
is in the background.

`open_url()` launches an `ACTION_VIEW` intent with `FLAG_ACTIVITY_NEW_TASK`,
so it can use the application context. Clipboard reads and writes use Android's
primary-clip APIs. No Android permissions are added by these helpers.

The library does not call the soft keyboard from the render thread.
`cognac_set_soft_keyboard_visibility_callback()` can notify the host when
ImGui's request changes. Callbacks are serialized on the thread draining pending
transitions; this may be a frame, EGL-hook, or lifecycle caller. They must enqueue
the show/hide operation on Android's UI thread using the host's focused `View`
and window token. Treat each boolean as a change notification and reread
`cognac_wants_text_input()` on the UI thread when processing it, so a delayed
task cannot apply a stale request. Registration returns the current requested
state; apply it synchronously on the UI thread before processing queued UI
updates. Keep callback code loaded while registered or potentially in flight.
A false transition is emitted when the ImGui context is reset or shut down, or
the swap hook detects that no EGL render context is current.
Retry when the View is not focused or attached, or the IME operation is not
accepted; an application `Context` alone is not sufficient.
`cognac_wants_text_input()` and Rust's `imgui_api::wants_text_input()` remain
available for polling.

The NDK backend forwards key and modifier events; NDK keycodes are not treated
as Unicode. Rust callers can forward a borrowed event through
`imgui_api::platform::android::handle_input_event()` on the ImGui thread.
Android hosts that receive events on a separate input thread can instead call
`cognac_handle_android_input_event()`. It copies supported key data
into a bounded queue and delivers it before the next ImGui frame.

For soft-keyboard text, forward committed text from the host's Android IME via
`imgui_api::platform::android::queue_committed_text(&str)` or
`cognac_queue_committed_text_utf16()` from a JNI adapter. The queue is
thread-safe and delivers text before the next ImGui frame. This supports
committed text only; composing text and IME edit commands are not bridged.
Hosts must use an input connection and their focused View to manage keyboard
visibility and text delivery.

## Render path

The Dobby manager installs three hooks: `ANativeWindow_getWidth`,
`ANativeWindow_getHeight`, and `eglSwapBuffers`. The window hooks cache positive
dimensions. On an EGL swap, the replacement verifies that the current display
and draw surface match the swap, then:

1. defers initialization until a display, context, draw surface, and dimensions
   are valid;
2. initializes ImGui on the EGL render thread if needed;
3. drains queued touch and keyboard events;
4. builds and draws one ImGui frame;
5. calls the original `eglSwapBuffers`.

Surface changes on the same EGL context keep context-owned renderer resources.
A new context causes old resources to be abandoned and the overlay to be
recreated. The integration runtime is bound to its first render thread; moving
it to another thread requires orderly shutdown and reinitialization. Hook
startup does not create an ImGui context on the JNI load or worker thread.

The explicit C ABI overlay lifecycle is still exported for compatibility. The
EGL swap hook is installed by default, so an application must not add another
per-swap render call on top of it. See the [C ABI guide](c-abi.md) for the
current lifecycle caveats.

## Touch path

The Android integration does not acquire system input through InputConsumer,
`libinput.so`, or Java `MotionEvent`; the host app owns Android input
acquisition. The library does include a Unity input hook: after IL2CPP becomes
ready, a background discovery worker resolves `UnityEngine.Input` methods by
name and suppresses Unity touch or mouse input while ImGui captures the
pointer. IL2CPP discovery does not gate Android/EGL hook installation, overlay
registration, or rendering. If `libil2cpp.so` is absent or attachment fails,
IL2CPP features remain unavailable while discovery retries; a later load can
enable Unity input without restarting or re-registering the overlay. It does
not use game-specific offsets.

An Android host can pass a borrowed NDK event to
`cognac_handle_android_input_event()` or convert touch input into
`cognac_touch_point` values and call `cognac_touch_event()`.
The native event function does not retain the Android event pointer or replace
the host's normal input dispatch.

The dispatcher checks the current menu capture rectangle on `DOWN`. Events
outside it pass through. Once the overlay captures a gesture, it retains
ownership through dragging and releases on `UP` or `CANCEL`. Events are queued
from the caller's thread and processed on the EGL thread before the next frame.
Coordinates must match the ImGui display's pixel dimensions and origin.

The bundled menu is a generic sample overlay. Its first five tabs show ten
checkbox examples backed by the menu configuration; the Settings tab contains
the built-in menu options, and About displays the host application's package
and version.

## Typical app setup

1. Load the shared library with `System.loadLibrary("cognac")`.
   `JNI_OnLoad` starts hook setup asynchronously.
2. If startup status matters immediately, call
   `cognac_initialize()` and check its result.
3. Keep the existing EGL loop and let the installed `eglSwapBuffers` hook
   drive the built-in overlay.
4. In the app's existing input dispatch, forward either NDK events or
   normalized touch events. Preserve normal handling when the C ABI reports
   `INPUT_IGNORED` or `TOUCH_PASSTHROUGH`.
5. Call `cognac_shutdown()` to deactivate the integration. Installed
   process hooks remain present but inactive; keep the shared library loaded
   for the rest of the process lifetime.

Build targets are selected in `build.rs`; actual availability and behavior
still depend on the Android device/runtime. xDL resolution is limited to
already-loaded images visible through public program-header enumeration.
Cognac does not access another application's linker namespace or use private
Android linker APIs.
