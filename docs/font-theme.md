# Fonts, icons, and themes

Font and theme changes require an initialized ImGui context, the EGL render
thread, and no active frame. Dear ImGui's built-in default font is available
without extra setup.

`register_default_fonts()` adds bundled Noto Mono at 18 px and merges the
bundled Font Awesome 7 Free Solid glyphs into it, then rebuilds the atlas. For
more control, use `add_noto_mono_font`, `add_font_awesome_7_solid`, or
`add_font_from_memory` with a licensed font and explicit glyph ranges. Add all
faces first, then call `rebuild_font_atlas()` once.

`FontId` belongs to the context generation that created it; using it after
shutdown or reinitialization returns an error. Prefer `Ui::with_font` while
building a frame so the native font stack is restored automatically.

`Theme` offers Dear ImGui's Dark, Light, and Classic presets, plus the bundled
cyan theme. The built-in overlay selects Dark. Call `apply_theme` after context
creation and outside a frame; themes do not register optional fonts.

`imgui_api::icons::fa7` contains Font Awesome 7.2.0 Free Solid codepoints and
the matching glyph ranges. The bundled font is under SIL Open Font License
1.1; see [`assets/OFL-1.1.txt`](../src/imgui_api/assets/OFL-1.1.txt). The icon
codepoints are attributed to Fonticons, Inc. under the Font Awesome Free
license: <https://fontawesome.com/license/free>.

The embedded Noto Mono font in `src/ImGui/Font.h` carries its upstream SIL Open
Font License notice. Dear ImGui and the GLES backends retain their upstream
license and attribution notices.
