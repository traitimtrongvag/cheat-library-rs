# C ABI

The stable native interface is declared in
[`include/cheat_library_rs.h`](../include/cheat_library_rs.h). It uses
`extern "C"` symbols and plain C data; Java or Kotlin callers need a thin
app-side JNI adapter.

## Lifecycle and status

`cheat_library_rs_version()` returns a library-owned, NUL-terminated version
string. The other functions return one of these status values:

| Value | Meaning |
| ---: | --- |
| `0` | Operation succeeded |
| `1` | Touch gesture captured by the overlay |
| `2` | Touch should continue through the application |
| `3` | Android input event handled |
| `4` | Android input event ignored |
| `-1` | Invalid argument |
| `-2` | Library initialization failed |
| `-3` | EGL/render operation unavailable |
| `-4` | Operation failed |

`cheat_library_rs_initialize()` synchronously confirms hook and integration
initialization. It is safe to call more than once.
`cheat_library_rs_shutdown()` deactivates the integrations; process-wide hooks
remain installed but become inactive until initialization runs again. Keep the
library loaded for the process lifetime after hook installation; shutdown does
not uninstall hooks or make unloading the shared object safe.

The library also attempts generic asynchronous hook initialization from
`JNI_OnLoad`. That callback's successful return only confirms startup was
scheduled, not that hook installation finished. Use
`cheat_library_rs_initialize()` when the caller needs a synchronous result.

## Forwarding Android NDK events

`cheat_library_rs_handle_android_input_event(void *event)` accepts a borrowed
Android `AInputEvent` while it is valid. The host can call it synchronously
from its Android input thread; the library copies key data into a bounded
queue and delivers it before the next ImGui frame. Motion events are converted
to normalized touch events and use the touch-capture statuses above. Unsupported
events or events received before input is ready return `INPUT_IGNORED`.

This function does not retain the `AInputEvent` pointer or install an Android
input-dispatch hook. The host remains responsible for normal event dispatch
when the overlay reports passthrough.

## Overlay calls

The EGL swap hook is the default frame driver when installation succeeds. It
initializes the built-in overlay once a current EGL display/context/draw
surface and positive window dimensions are available, then renders before
forwarding to the original `eglSwapBuffers`.

The explicit overlay functions remain available:

```c
int32_t cheat_library_rs_initialize_imgui_overlay(float density);
int32_t cheat_library_rs_render_imgui_overlay(int32_t width, int32_t height);
int32_t cheat_library_rs_shutdown_imgui_overlay(void);
```

Call them on the EGL render thread with the right context current. The library
attempts to install the EGL swap hook on load; do not also call
`cheat_library_rs_render_imgui_overlay()` for every hooked swap, or the same
context may be framed twice. Shutting down only the overlay does not disable
automatic hook-driven initialization; use `cheat_library_rs_shutdown()` to
deactivate integration callbacks.

## Forwarding touch

The library does not acquire application input or install an input hook.
Translate the app's input event into the C structures and forward it:

```c
CheatLibraryRsTouchPoint points[] = {{4, 160.0f, 280.0f}};

int32_t result = cheat_library_rs_touch_event(
    CHEAT_LIBRARY_RS_ACTION_MOVE,
    4, 160.0f, 280.0f,
    points, sizeof(points) / sizeof(points[0]));
```

Coordinates are display pixels with a top-left origin, in the same space as
the ImGui display. Android action constants are used; packed pointer-index
bits are ignored: `DOWN=0`, `UP=1`, `MOVE=2`, `CANCEL=3`,
`POINTER_DOWN=5`, and `POINTER_UP=6`.
`MOVE` must include every active pointer. `POINTER_UP` must include
the full event pointer list, including the lifted pointer. The library removes
that pointer when forming the Rust event. The pointer array is ignored for
other actions.

A nonzero pointer count requires a valid readable array; up to 32 pointers are
accepted. The C ABI returns `TOUCH_CAPTURED` when the overlay owns the gesture
and `TOUCH_PASSTHROUGH` otherwise. Keep routing a captured gesture until
`UP` or `CANCEL`, even if it moves outside the menu. Touch events are queued
and drained on the render thread before the next ImGui frame.

For Java/Kotlin input, the app-side adapter should preserve ordinary application
dispatch when the result is `TOUCH_PASSTHROUGH`. No Java package names or app
classes are required by this library's C ABI.

## Soft-keyboard visibility

Poll `cheat_library_rs_wants_text_input()` from the Android UI thread. It
reports the most recently rendered ImGui frame's text-input request; use the
host's focused View with `InputMethodManager` to show or hide the keyboard.
Retry when the View has not gained focus or a visibility request is rejected.
The native library intentionally does not try to find a View or operate the
IME from its render thread.

## Forwarding committed IME text

The NDK backend forwards keycodes and modifiers, but does not infer Unicode
from Android keycodes. A host with a Java/Kotlin `InputConnection` should pass
committed text to the C ABI bridge. It accepts UTF-16 code units, may be called
from the UI thread, and queues delivery on the ImGui render thread:

```cpp
const jchar* chars = env->GetStringChars(text, nullptr);
if (chars == nullptr) {
    return CHEAT_LIBRARY_RS_ERROR_OPERATION_FAILED;
}
const jsize length = env->GetStringLength(text);
int32_t result = cheat_library_rs_queue_committed_text_utf16(
    reinterpret_cast<const uint16_t*>(chars), static_cast<size_t>(length));
env->ReleaseStringChars(text, chars);
```

The host remains responsible for creating the IME/input connection. Only
committed text is supported; composing text, selection replacement, and IME
delete commands are not bridged. The pending queue is bounded to 64 KiB of
UTF-8 text, and queueing requires an active ImGui context.
