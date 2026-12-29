#ifndef cognac_h
#define cognac_h

#include <stddef.h>
#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct cognac_touch_point {
    int32_t pointer_id;
    float x;
    float y;
} cognac_touch_point;

enum cognac_touch_action {
    cognac_action_down = 0,
    cognac_action_up = 1,
    cognac_action_move = 2,
    cognac_action_cancel = 3,
    cognac_action_pointer_down = 5,
    cognac_action_pointer_up = 6
};

enum cognac_status {
    cognac_status_ok = 0,
    cognac_status_touch_captured = 1,
    cognac_status_touch_passthrough = 2,
    cognac_status_input_handled = 3,
    cognac_status_input_ignored = 4,
    cognac_status_error_invalid_argument = -1,
    cognac_status_error_initialization_failed = -2,
    cognac_status_error_render_unavailable = -3,
    cognac_status_error_operation_failed = -4
};

/*
 * The library load callback starts generic asynchronous hook initialization.
 * Call initialize for synchronous confirmation; it is safe to call repeatedly.
 * Lifecycle functions return cognac_status_ok or a negative status.
 * Shutdown deactivates integrations but does not uninstall process-wide hooks.
 */
int32_t cognac_initialize(void);
int32_t cognac_shutdown(void);

/* Returns a NUL-terminated static version string owned by the library. */
const char *cognac_version(void);
int cognac_save_menu_config(bool volume_shortcut, bool hide_icon);
int cognac_load_menu_config(bool* volume_shortcut, bool* hide_icon);
int cognac_delete_menu_config(void);
int cognac_open_url(const char* url);

/*
 * Available only when built with Cargo feature "substrate". The backend is
 * implemented on armeabi-v7a, x86, and x86_64; other ABIs report unavailable.
 */
#ifdef cognac_substrate
int32_t cognac_substrate_available(void);
int32_t cognac_substrate_hook(
    void *target, void *replacement, void **original);
#endif

/*
 * Initialize, render, and shut down the ImGui overlay on the EGL render thread
 * with its context current. Shutdown returns an error if called from a thread
 * that does not own the active render context.
 */
int32_t cognac_initialize_imgui_overlay(float density);
int32_t cognac_render_imgui_overlay(int32_t width, int32_t height);
int32_t cognac_shutdown_imgui_overlay(void);

typedef void (*cognac_soft_keyboard_visibility_callback)(bool visible);

/*
 * Returns whether the most recently rendered ImGui frame requests text input.
 * Android hosts may poll this on the UI thread and show/hide the IME using
 * their actual focused View. Retry when the View is not ready or the IME
 * operation is rejected; this library does not call the IME itself.
 */
int32_t cognac_wants_text_input(void);

/*
 * Registers for text-input visibility transitions. Callbacks run serially on
 * whichever thread drains pending transitions; this may be a frame, EGL-hook,
 * or lifecycle caller. Treat `visible` as a notification: enqueue UI work and
 * reread cognac_wants_text_input() on the UI thread before applying visibility.
 * Callbacks must return promptly and must not throw or unwind across the C ABI.
 * Returns the initial requested visibility; apply it on the UI thread before
 * processing queued UI updates. Keep callback code loaded while registered or
 * potentially in flight. Pass NULL to unregister.
 */
int32_t cognac_set_soft_keyboard_visibility_callback(
    cognac_soft_keyboard_visibility_callback callback);

/*
 * Copy one borrowed Android NDK key or touch event into the ImGui input queue.
 * Safe to call synchronously from Android's input thread; queued input is
 * delivered on the EGL render thread before the next ImGui NewFrame.
 * Returns INPUT_HANDLED, INPUT_IGNORED, a touch capture status, or an error.
 */
int32_t cognac_handle_android_input_event(void *event);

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
int32_t cognac_touch_event(
    int32_t action,
    int32_t pointer_id,
    float x,
    float y,
    const cognac_touch_point *pointers,
    size_t pointer_count);

/*
 * Queue committed text from an Android IME. Pass UTF-16 code units obtained
 * from the Java String (for example via GetStringChars); the pointer is read
 * only during this call. May be called from any thread; text is delivered on
 * the ImGui render thread before the next frame. Requires an active ImGui
 * context. Inputs are capped at 64K UTF-16 units and the pending UTF-8 queue
 * is capped at 64 KiB.
 */
int32_t cognac_queue_committed_text_utf16(
    const uint16_t *text,
    size_t length);

#ifdef __cplusplus
}
#endif

#endif /* cognac_h */
