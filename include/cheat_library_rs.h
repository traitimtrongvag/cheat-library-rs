#ifndef CHEAT_LIBRARY_RS_H
#define CHEAT_LIBRARY_RS_H

#include <stddef.h>
#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct CheatLibraryRsTouchPoint {
    int32_t pointer_id;
    float x;
    float y;
} CheatLibraryRsTouchPoint;

enum CheatLibraryRsTouchAction {
    CHEAT_LIBRARY_RS_ACTION_DOWN = 0,
    CHEAT_LIBRARY_RS_ACTION_UP = 1,
    CHEAT_LIBRARY_RS_ACTION_MOVE = 2,
    CHEAT_LIBRARY_RS_ACTION_CANCEL = 3,
    CHEAT_LIBRARY_RS_ACTION_POINTER_DOWN = 5,
    CHEAT_LIBRARY_RS_ACTION_POINTER_UP = 6
};

enum CheatLibraryRsStatus {
    CHEAT_LIBRARY_RS_OK = 0,
    CHEAT_LIBRARY_RS_TOUCH_CAPTURED = 1,
    CHEAT_LIBRARY_RS_TOUCH_PASSTHROUGH = 2,
    CHEAT_LIBRARY_RS_INPUT_HANDLED = 3,
    CHEAT_LIBRARY_RS_INPUT_IGNORED = 4,
    CHEAT_LIBRARY_RS_ERROR_INVALID_ARGUMENT = -1,
    CHEAT_LIBRARY_RS_ERROR_INITIALIZATION_FAILED = -2,
    CHEAT_LIBRARY_RS_ERROR_RENDER_UNAVAILABLE = -3,
    CHEAT_LIBRARY_RS_ERROR_OPERATION_FAILED = -4
};

/*
 * The library load callback starts generic asynchronous hook initialization.
 * Call initialize for synchronous confirmation; it is safe to call repeatedly.
 * Lifecycle functions return CHEAT_LIBRARY_RS_OK or a negative status.
 * Shutdown deactivates integrations but does not uninstall process-wide hooks.
 */
int32_t cheat_library_rs_initialize(void);
int32_t cheat_library_rs_shutdown(void);

/* Returns a NUL-terminated static version string owned by the library. */
const char *cheat_library_rs_version(void);
int cheat_library_rs_save_menu_config(bool volume_shortcut, bool hide_icon);
int cheat_library_rs_load_menu_config(bool* volume_shortcut, bool* hide_icon);
int cheat_library_rs_delete_menu_config(void);
int cheat_library_rs_open_url(const char* url);

/*
 * Available only when built with Cargo feature "substrate". The backend is
 * implemented on armeabi-v7a, x86, and x86_64; other ABIs report unavailable.
 */
#ifdef CHEAT_LIBRARY_RS_SUBSTRATE
int32_t cheat_library_rs_substrate_available(void);
int32_t cheat_library_rs_substrate_hook(
    void *target, void *replacement, void **original);
#endif

/*
 * Initialize, render, and shut down the ImGui overlay on the EGL render thread
 * with its context current. Shutdown returns an error if called from a thread
 * that does not own the active render context.
 */
int32_t cheat_library_rs_initialize_imgui_overlay(float density);
int32_t cheat_library_rs_render_imgui_overlay(int32_t width, int32_t height);
int32_t cheat_library_rs_shutdown_imgui_overlay(void);

/*
 * Returns whether the most recently rendered ImGui frame requests text input.
 * Android hosts should poll this on the UI thread, then show/hide the IME using
 * their actual focused View. Retry when the View is not ready or the IME
 * operation is rejected; this library does not toggle the keyboard itself.
 */
int32_t cheat_library_rs_wants_text_input(void);

/*
 * Copy one borrowed Android NDK key or touch event into the ImGui input queue.
 * Safe to call synchronously from Android's input thread; queued input is
 * delivered on the EGL render thread before the next ImGui NewFrame.
 * Returns INPUT_HANDLED, INPUT_IGNORED, a touch capture status, or an error.
 */
int32_t cheat_library_rs_handle_android_input_event(void *event);

/*
 * Forward one Android MotionEvent action. `action` uses Android action values
 * (DOWN=0, UP=1, MOVE=2, CANCEL=3, POINTER_DOWN=5, POINTER_UP=6); packed
 * pointer-index bits are ignored. `pointer_id`, x, and y identify the action
 * pointer, with coordinates in the same display-pixel space as ImGui.
 *
 * For MOVE, `pointers` contains every active pointer. For POINTER_UP, it
 * contains every pointer from the MotionEvent, including the lifted pointer.
 * These arrays are ignored for other actions. At most 32 points are accepted.
 * A nonzero pointer_count requires a readable array of that many points.
 * The callback may run on the app's input thread; touch processing is drained
 * on the render thread before the next ImGui frame.
 *
 * Returns TOUCH_CAPTURED for a gesture owned by the overlay,
 * TOUCH_PASSTHROUGH when the application should continue normal dispatch, or
 * a negative error status. Callers must keep routing a captured gesture until
 * UP or CANCEL, even when later coordinates leave the overlay bounds.
 */
int32_t cheat_library_rs_touch_event(
    int32_t action,
    int32_t pointer_id,
    float x,
    float y,
    const CheatLibraryRsTouchPoint *pointers,
    size_t pointer_count);

/*
 * Queue committed text from an Android IME. Pass UTF-16 code units obtained
 * from the Java String (for example via GetStringChars); the pointer is read
 * only during this call. May be called from any thread; text is delivered on
 * the ImGui render thread before the next frame. Requires an active ImGui
 * context. Inputs are capped at 64K UTF-16 units and the pending UTF-8 queue
 * is capped at 64 KiB.
 */
int32_t cheat_library_rs_queue_committed_text_utf16(
    const uint16_t *text,
    size_t length);

#ifdef __cplusplus
}
#endif

#endif /* CHEAT_LIBRARY_RS_H */
