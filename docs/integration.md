# Android integration

The library is package-independent: it does not look up an application's
package or call its classes. `JNI_OnLoad` stores the VM handle used by the
built-in volume helper, initializes logging, and schedules hook startup. The
helper uses Android's `ActivityThread`/`AudioManager` APIs only; no custom app
bridge is needed for menu volume controls. Volume sampling begins on the
render path and records the first successful value as a baseline, so startup
alone does not open or close the menu.

## Render path

The Dobby manager installs three hooks: `ANativeWindow_getWidth`,
`ANativeWindow_getHeight`, and `eglSwapBuffers`. The window hooks cache positive
dimensions. On an EGL swap, the replacement verifies that the current display
and draw surface match the swap, then:

1. defers initialization until a display, context, draw surface, and dimensions
   are valid;
2. initializes ImGui on the EGL render thread if needed;
3. drains queued touch events;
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

There is no InputConsumer, `libinput.so`, Java `MotionEvent`, or other native
input hook in the library. The host app owns input acquisition. An app-side
adapter converts events to `CheatLibraryRsTouchPoint` values and calls
`cheat_library_rs_touch_event()`.

The dispatcher checks the current menu capture rectangle on `DOWN`. Events
outside it pass through. Once the overlay captures a gesture, it retains
ownership through dragging and releases on `UP` or `CANCEL`. Events are queued
from the caller's thread and processed on the EGL thread before the next frame.
Coordinates must match the ImGui display's pixel dimensions and origin.

The bundled menu is a sample overlay: its option pages are placeholders, and
its save/delete controls only change in-memory demo state.

## Typical app setup

1. Load the shared library. `JNI_OnLoad` starts hook setup asynchronously.
2. If startup status matters immediately, call
   `cheat_library_rs_initialize()` and check its result.
3. Keep the existing EGL loop and let the installed `eglSwapBuffers` hook
   drive the built-in overlay.
4. In the app's existing input dispatch, forward normalized touch events.
   Preserve the app's normal handling when the C ABI reports passthrough.
5. Call `cheat_library_rs_shutdown()` to deactivate the integration. Installed
   process hooks remain present but inactive; keep the shared library loaded
   for the rest of the process lifetime.

The Android `libandroid.so` and `libEGL.so` hook paths are currently resolved
using their 64-bit system paths. Build targets are selected in `build.rs`;
actual availability and behavior still depend on the Android device/runtime.
