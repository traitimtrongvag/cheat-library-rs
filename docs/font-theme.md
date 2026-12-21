# Font and theme API

The font APIs require an initialized ImGui context and must be called on the
graphics thread, outside an active ImGui frame. Font additions copy the supplied
bytes into the atlas. The Rust slice only needs to live through the call.

`try_setup_imgui` initializes the context, applies the existing cyan theme, and
starts the Android/OpenGL ES 3 backends. It does not register optional fonts;
Dear ImGui's built-in default font remains available. Use
`register_default_fonts` to opt in to Noto Mono at 18 px merged with Font
Awesome 7 Free Solid, or call `add_noto_mono_font`,
`add_font_awesome_7_solid`, and `add_font_from_memory` for a custom
configuration. The latter accepts caller-owned font bytes and explicit
`(first, last)` glyph ranges. Set a font's `merge` argument to `true` to merge
its glyphs into the previously added face. Merge ranges are retained for the
context lifetime. Batch font additions, then call `rebuild_font_atlas` once
before rendering. `set_font_global_scale` scales all loaded fonts without
rebuilding the atlas.

`FontId` values are tied to the ImGui context generation and are rejected after
shutdown or reinitialization. Use `push_font` and `pop_font` as a balanced pair
while building a frame. Stack entries are automatically popped at frame end.
Atlas construction happens before replacing the renderer texture; if building
or uploading a new atlas fails, the previous GPU texture remains in place.
Rebuild only while the graphics context is current and no ImGui frame is active.

Use `try_setup_imgui`, `try_imgui_new_frame`, and `try_imgui_render` when the
caller needs structured initialization/frame errors. The existing
`setup_imgui`, `imgui_new_frame`, and `imgui_render` convenience functions log
failures. Shutdown is idempotent and resets both backend and frame state.
All ImGui operations must be serialized on the same render thread; this API
does not support concurrent calls. Setup, font-atlas changes, frame operations,
and shutdown must run with the relevant EGL context current. The Android backend
accepts a null `ANativeWindow` here because this integration supplies display
dimensions directly to `NewFrame`; it does not retain or own an app window.

`icons::fa7` exposes character constants for Font Awesome 7.2.0 Free Solid and
the exact glyph ranges used by its font. For an icon codepoint from another
licensed font, `icons::icon_from_codepoint` converts a BMP codepoint into a
Rust `char`. Font Awesome 5 loading is supported through
`add_font_from_memory`; pass the licensed FA5 font and its glyph ranges. No FA5
font is bundled by this API because the legacy FA5 asset's license and Pro
content could not be verified.

`apply_theme` selects Dear ImGui's Dark, Light, or Classic style, or the
existing cyan theme from `src/ImGui/Themes.h`. The cyan theme remains the
default applied by setup. Existing style push/pop APIs remain available for
per-application customization; apply a preset outside an active frame.

## Asset origins and licenses

- `src/ImGui/Font.h` already embeds Noto Mono Regular 1.00, Copyright 2007
  Google Inc. Its font metadata identifies the SIL Open Font License 1.1.
- `src/imgui_api/assets/fa7-solid-900.otf` is Font Awesome 7.2.0 Free Solid,
  copied from the read-only `Android-Imgui-Template` reference. Font software
  is licensed under SIL OFL 1.1; the license text and attribution are in
  `src/imgui_api/assets/OFL-1.1.txt`.
- `src/imgui_api/icons.rs` derives the Solid-only codepoint names and ranges
  from the template's Font Awesome Free 7.2.0 metadata. Icons are attributed
  to Fonticons, Inc. and licensed under CC BY 4.0:
  <https://fontawesome.com/license/free>.
- Dear ImGui and the existing theme support retain their upstream/project
  notices. No Touch/Input or Menu System code is included.

## Example

```rust
let font = add_font_from_memory(
    licensed_font_bytes,
    20.0,
    false,
    &[(0x0020, 0x007e)],
)?;
set_font_global_scale(1.0)?;

// In a frame:
push_font(font)?;
let mut icon_utf8 = [0; 4];
text(icons::fa7::ICON_FA7_HOUSE.encode_utf8(&mut icon_utf8));
pop_font();
```
