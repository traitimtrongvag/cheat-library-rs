# Rust ImGui API

The Rust API is public through `cheat_library_rs::imgui_api` and is also
re-exported from the crate root. `Context` owns the native ImGui context and
renderer. It is thread-bound: create, use, and shut it down on one thread while
the matching EGL display, context, and draw surface are current. Only one
ImGui context can be active at a time.

```rust
use cheat_library_rs::imgui_api::{font, theme, Context, Theme};

// EGL must already be current on this thread.
let mut imgui = Context::new(0, 0)?;
theme::apply_theme(Theme::Dark);
let (text_font, _icons) = font::register_default_fonts()?;

imgui.frame(width, height, |ui| {
    ui.with_font(text_font, |ui| {
        ui.text("Hello from Rust")?;
        Ok(())
    })?;
    Ok(())
})?;

imgui.shutdown();
```

The initial dimensions passed to `Context::new` are not used; each
`Context::frame(width, height, ...)` supplies the display size. A frame closure
gets a short-lived `Ui` and returns `Result<_, UiError>`. Scoped methods such
as `window`, `child`, `popup_modal`, `table`, `tab_bar`, `tab_item`, `with_font`,
and `with_style_color` balance their matching native ImGui stacks.

`Context::process_touch_event` accepts normalized `TouchEvent` values outside
an active frame. `TouchPoint` coordinates are display pixels with a top-left
origin. Moves carry all active pointers; pointer-up carries the lifted pointer
and the remaining pointers. The API tracks the primary pointer for ImGui mouse
input and releases it on up, cancel, or invalid active-pointer data.

`AndroidInputEvent` and `handle_input_event` forward borrowed NDK keyboard,
mouse, and stylus events to the backend. They are not a touch-acquisition
mechanism; use `TouchEvent` or the public C ABI for touch.
NDK key events provide keycodes and modifiers, not committed Unicode text.
Use `platform::android::queue_committed_text(&str)` from a Rust host's IME
callback; Android Java hosts can forward UTF-16 commits through the C ABI
bridge. Queueing requires an active context; text is delivered before the next
frame. Hosts can read the cached text-input request with
`imgui_api::wants_text_input()` and should manage the IME on the UI thread using
their focused Android View.

The older global lifecycle and manually balanced functions remain for
compatibility and are deprecated. Prefer an owned `Context`; do not mix the
global lifecycle with an owned context.

See [fonts and themes](font-theme.md) for bundled assets and atlas setup.
