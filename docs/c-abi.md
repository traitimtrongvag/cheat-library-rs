# C ABI

The stable native interface is declared in
[`include/cognac.h`](../include/cognac.h). It uses
`extern "C"` symbols and plain C data; Java or Kotlin callers need a thin
app-side JNI adapter.

## Lifecycle and status

`cognac_version()` returns a library-owned, NUL-terminated version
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

`cognac_initialize()` synchronously confirms hook and integration
initialization. It is safe to call more than once.
`cognac_shutdown()` deactivates the integrations; process-wide hooks
remain installed but become inactive until initialization runs again. Keep the
library loaded for the process lifetime after hook installation; shutdown does
not uninstall hooks or make unloading the shared object safe.

The library also attempts generic asynchronous hook initialization from
`JNI_OnLoad`. That callback's successful return only confirms startup was
scheduled, not that hook installation finished. Use
`cognac_initialize()` when the caller needs a synchronous result.

## Forwarding Android NDK events

`cognac_handle_android_input_event(void *event)` accepts a borrowed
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
int32_t cognac_initialize_imgui_overlay(float density);
int32_t cognac_render_imgui_overlay(int32_t width, int32_t height);
int32_t cognac_shutdown_imgui_overlay(void);
```

Call them on the EGL render thread with the right context current. The library
attempts to install the EGL swap hook on load; do not also call
`cognac_render_imgui_overlay()` for every hooked swap, or the same
context may be framed twice. Shutting down only the overlay does not disable
automatic hook-driven initialization; use `cognac_shutdown()` to
deactivate integration callbacks.

## Forwarding touch

The library does not acquire application input or install an input hook.
Translate the app's input event into the C structures and forward it:

```c
cognac_touch_point points[] = {{4, 160.0f, 280.0f}};

int32_t result = cognac_touch_event(
    cognac_action_move,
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

Register `cognac_set_soft_keyboard_visibility_callback()` to receive visibility
transitions. Callbacks are serialized on the thread draining pending
transitions; this may be a frame, EGL-hook, or lifecycle caller, and isn't
guaranteed to be the thread which generated each transition. Treat the boolean
as a change notification: enqueue a UI reconciliation and reread
`cognac_wants_text_input()` there before using the host's focused View with
`InputMethodManager`. The callback is sent only when ImGui's request changes;
the current request is returned when registering. A transition back to false is
sent when the overlay shuts down, its ImGui context is reset, or the swap hook
detects that no EGL render context is current. Hosts should retry if the View
is not ready or a visibility request is rejected. Cognac does not infer a View
or call the IME itself. Register from the UI thread and apply the returned
initial state before processing queued UI updates. Keep callback code loaded
while registered or potentially in flight.

## Forwarding committed IME text

The NDK backend forwards keycodes and modifiers, but does not infer Unicode
from Android keycodes. A host with a Java/Kotlin `InputConnection` should pass
committed text to the C ABI bridge. It accepts UTF-16 code units, may be called
from the UI thread, and queues delivery on the ImGui render thread:

```cpp
const jchar* chars = env->GetStringChars(text, nullptr);
if (chars == nullptr) {
    return cognac_status_error_operation_failed;
}
const jsize length = env->GetStringLength(text);
int32_t result = cognac_queue_committed_text_utf16(
    reinterpret_cast<const uint16_t*>(chars), static_cast<size_t>(length));
env->ReleaseStringChars(text, chars);
```

The host remains responsible for creating the IME/input connection. Only
committed text is supported; composing text, selection replacement, and IME
delete commands are not bridged. The pending queue is bounded to 64 KiB of
UTF-8 text, and queueing requires an active ImGui context.
