// Implements the stable C ABI used by Rust. This layer owns ImGui's native
// context and frame state, and validates queued input before updating ImGuiIO.
#include "imgui.h"
#include "imgui_impl_android.h"
#include "imgui_impl_opengl3.h"
#include "imgui_wrapper.h"
#include "imgui_internal.h"
#include "Font.h"
#include "Themes.h"

#include <cmath>
#include <deque>
#include <GLES3/gl3.h>
#include <limits>
#include <utility>
#include <vector>

namespace {

bool g_renderer_initialized = false;
bool g_android_initialized = false;
bool g_rust_touch_input_enabled = false;
bool g_frame_active = false;
bool g_renderer_frame_ready = false;
bool g_platform_frame_ready = false;
bool g_draw_data_ready = false;
GLuint g_logo_texture = 0;
GLuint g_texture = 0;
size_t g_font_stack_depth = 0;
std::vector<ImFont*> g_fonts;
std::vector<int> g_font_config_indices;
std::deque<std::vector<ImWchar>> g_owned_glyph_ranges;
std::vector<std::vector<unsigned char>> g_owned_font_data;

void PopTrackedFonts() {
    while (g_font_stack_depth > 0) {
        ImGui::PopFont();
        --g_font_stack_depth;
    }
}

int FindFontIndex(const ImFontAtlas* atlas, const ImFont* font) {
    if (font == nullptr) {
        return -1;
    }
    for (int i = 0; i < atlas->Fonts.Size; ++i) {
        if (atlas->Fonts[i] == font) {
            return i;
        }
    }
    return -1;
}

int AddFontToAtlas(const unsigned char* data, size_t data_size, float pixel_size,
                   bool merge, const ImWchar* glyph_ranges) {
    if (ImGui::GetCurrentContext() == nullptr || data == nullptr ||
        data_size <= 100 || data_size > static_cast<size_t>(std::numeric_limits<int>::max()) ||
        !std::isfinite(pixel_size) || pixel_size <= 0.0f ||
        g_fonts.size() >= static_cast<size_t>(std::numeric_limits<int>::max())) {
        return -1;
    }

    ImGuiIO& io = ImGui::GetIO();
    if (g_frame_active || io.Fonts->Locked || (merge && io.Fonts->Fonts.Size == 0)) {
        return -1;
    }

    std::vector<unsigned char> owned_data(data, data + data_size);
    ImFontConfig config;
    config.MergeMode = merge;
    config.FontDataOwnedByAtlas = false;
    config.PixelSnapH = true;
    config.OversampleH = 2;
    config.OversampleV = 2;

    const int config_index = io.Fonts->ConfigData.Size;
    ImFont* font = io.Fonts->AddFontFromMemoryTTF(
        owned_data.data(), static_cast<int>(data_size), pixel_size,
        &config, glyph_ranges);
    if (font == nullptr) {
        return -1;
    }

    const int font_id = static_cast<int>(g_fonts.size());
    g_owned_font_data.push_back(std::move(owned_data));
    g_fonts.push_back(font);
    g_font_config_indices.push_back(config_index);
    return font_id;
}

void ShutdownContext(bool gl_context_current) {
    if (ImGui::GetCurrentContext() != nullptr && g_frame_active) {
        PopTrackedFonts();
        ImGui::EndFrame();
    }
    if (g_logo_texture != 0 && gl_context_current) {
        glDeleteTextures(1, &g_logo_texture);
    }
    if (g_texture != 0 && gl_context_current) {
        glDeleteTextures(1, &g_texture);
    }
    g_logo_texture = 0;
    g_texture = 0;
    if (ImGui::GetCurrentContext() != nullptr && g_renderer_initialized) {
        if (gl_context_current) {
            ImGui_ImplOpenGL3_Shutdown();
        } else {
            ImGui_ImplOpenGL3_Abandon();
        }
    }
    if (ImGui::GetCurrentContext() != nullptr && g_android_initialized) {
        ImGui_ImplAndroid_Shutdown();
    }
    if (ImGui::GetCurrentContext() != nullptr) {
        ImGui::DestroyContext();
    }
    g_renderer_initialized = false;
    g_android_initialized = false;
    g_rust_touch_input_enabled = false;
    g_frame_active = false;
    g_renderer_frame_ready = false;
    g_platform_frame_ready = false;
    g_draw_data_ready = false;
    g_fonts.clear();
    g_font_config_indices.clear();
    g_owned_glyph_ranges.clear();
    g_owned_font_data.clear();
    g_font_stack_depth = 0;
}

} // namespace

extern "C" bool ImGui_CreateContext() {
    ImGui_Shutdown();
    if (ImGui::CreateContext() == nullptr) {
        return false;
    }
    if (!ImGui_ImplAndroid_Init(nullptr)) {
        ImGui::DestroyContext();
        return false;
    }
    g_android_initialized = true;
    g_rust_touch_input_enabled = false;
    return true;
}

extern "C" void ImGui_Shutdown() {
    ShutdownContext(true);
}

extern "C" void ImGui_AbandonContext() {
    ShutdownContext(false);
}

extern "C" bool ImGui_InitOpenGL3(const char* glsl_version) {
    if (ImGui::GetCurrentContext() == nullptr || glsl_version == nullptr) {
        return false;
    }
    if (g_renderer_initialized) {
        return true;
    }
    if (!ImGui_ImplOpenGL3_Init(glsl_version)) {
        return false;
    }
    g_renderer_initialized = true;
    return true;
}

extern "C" bool ImGui_SetIniFilenameEnabled(bool enabled) {
    if (ImGui::GetCurrentContext() == nullptr || g_frame_active) {
        return false;
    }
    ImGui::GetIO().IniFilename = enabled ? "imgui.ini" : nullptr;
    return true;
}

extern "C" bool ImGui_ApplyTheme(int theme) {
    if (ImGui::GetCurrentContext() == nullptr || g_frame_active) {
        return false;
    }
    switch (theme) {
        case 0:
            ImGui::StyleColorsDark();
            break;
        case 1:
            ImGui::StyleColorsLight();
            break;
        case 2:
            ImGui::StyleColorsClassic();
            break;
        case 3:
            DrawImGuiStyle();
            break;
        default:
            return false;
    }
    return true;
}

extern "C" int ImGui_FontAddFromMemoryTTF(
    const unsigned char* data, size_t data_size, float pixel_size, bool merge,
    const uint16_t* glyph_ranges, size_t range_count) {
    if ((range_count > 0 && glyph_ranges == nullptr) ||
        range_count > 0xFFFF ||
        range_count > (std::numeric_limits<size_t>::max() - 1) / 2) {
        return -1;
    }
    if (range_count == 0) {
        return AddFontToAtlas(data, data_size, pixel_size, merge, nullptr);
    }

    g_owned_glyph_ranges.emplace_back();
    std::vector<ImWchar>& stored_ranges = g_owned_glyph_ranges.back();
    stored_ranges.reserve(range_count * 2 + 1);
    uint16_t previous_last = 0;
    for (size_t i = 0; i < range_count; ++i) {
        const uint16_t first = glyph_ranges[i * 2];
        const uint16_t last = glyph_ranges[i * 2 + 1];
        if (first == 0 || first > last || first <= previous_last || last == 0xFFFF ||
            (first <= 0xDFFF && last >= 0xD800)) {
            g_owned_glyph_ranges.pop_back();
            return -1;
        }
        stored_ranges.push_back(static_cast<ImWchar>(first));
        stored_ranges.push_back(static_cast<ImWchar>(last));
        previous_last = last;
    }
    stored_ranges.push_back(0);

    const int font_id = AddFontToAtlas(
        data, data_size, pixel_size, merge, stored_ranges.data());
    if (font_id < 0) {
        g_owned_glyph_ranges.pop_back();
    }
    return font_id;
}

extern "C" int ImGui_FontAddNotoMono(float pixel_size, bool merge) {
    if (ImGui::GetCurrentContext() == nullptr) {
        return -1;
    }
    return AddFontToAtlas(
        Custom, sizeof(Custom), pixel_size, merge,
        ImGui::GetIO().Fonts->GetGlyphRangesVietnamese());
}

extern "C" bool ImGui_FontAtlasRebuild() {
    if (ImGui::GetCurrentContext() == nullptr || g_frame_active ||
        ImGui::GetIO().Fonts->Locked) {
        return false;
    }

    ImGuiIO& io = ImGui::GetIO();
    ImFontAtlas* previous_atlas = io.Fonts;
    ImFontAtlas* candidate = IM_NEW(ImFontAtlas)();
    candidate->Flags = previous_atlas->Flags;
    candidate->TexDesiredWidth = previous_atlas->TexDesiredWidth;
    candidate->TexGlyphPadding = previous_atlas->TexGlyphPadding;
    candidate->UserData = previous_atlas->UserData;
    candidate->FontBuilderIO = previous_atlas->FontBuilderIO;
    candidate->FontBuilderFlags = previous_atlas->FontBuilderFlags;

    std::vector<ImFont*> config_fonts;
    config_fonts.reserve(static_cast<size_t>(previous_atlas->ConfigData.Size));
    for (const ImFontConfig& previous_config : previous_atlas->ConfigData) {
        ImFontConfig config = previous_config;
        config.FontDataOwnedByAtlas = false;
        config.DstFont = nullptr;
        ImFont* font = candidate->AddFont(&config);
        if (font == nullptr) {
            IM_DELETE(candidate);
            return false;
        }
        config_fonts.push_back(font);
    }

    if (!candidate->Build()) {
        IM_DELETE(candidate);
        return false;
    }

    std::vector<ImFont*> rebuilt_fonts;
    rebuilt_fonts.reserve(g_font_config_indices.size());
    for (int config_index : g_font_config_indices) {
        if (config_index < 0 || config_index >= static_cast<int>(config_fonts.size())) {
            IM_DELETE(candidate);
            return false;
        }
        rebuilt_fonts.push_back(config_fonts[static_cast<size_t>(config_index)]);
    }

    if (g_renderer_initialized) {
        if (!ImGui_ImplOpenGL3_CreateFontsTextureForAtlas(candidate)) {
            IM_DELETE(candidate);
            return false;
        }
    } else {
        candidate->SetTexID(previous_atlas->TexID);
    }

    ImGuiContext& context = *ImGui::GetCurrentContext();
    const int current_font_index = FindFontIndex(previous_atlas, context.Font);
    const int default_font_index = FindFontIndex(previous_atlas, io.FontDefault);
    for (int i = 0; i < context.FontStack.Size; ++i) {
        const int font_index = FindFontIndex(previous_atlas, context.FontStack[i]);
        if (font_index >= 0 && font_index < candidate->Fonts.Size) {
            context.FontStack[i] = candidate->Fonts[font_index];
        }
    }
    if (default_font_index >= 0 && default_font_index < candidate->Fonts.Size) {
        io.FontDefault = candidate->Fonts[default_font_index];
    }

    context.FontAtlasOwnedByContext = false;
    io.Fonts = candidate;
    context.FontAtlasOwnedByContext = true;
    g_fonts.swap(rebuilt_fonts);
    if (current_font_index >= 0 && current_font_index < candidate->Fonts.Size) {
        ImGui::SetCurrentFont(candidate->Fonts[current_font_index]);
    } else if (candidate->Fonts.Size > 0) {
        ImGui::SetCurrentFont(candidate->Fonts[0]);
    }
    IM_DELETE(previous_atlas);
    return true;
}

extern "C" bool ImGui_FontSetGlobalScale(float scale) {
    if (ImGui::GetCurrentContext() == nullptr || g_frame_active ||
        !std::isfinite(scale) || scale <= 0.0f) {
        return false;
    }
    ImGui::GetIO().FontGlobalScale = scale;
    return true;
}

extern "C" bool ImGui_FontPush(int font_id) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active || font_id < 0 ||
        static_cast<size_t>(font_id) >= g_fonts.size()) {
        return false;
    }
    ImGui::PushFont(g_fonts[static_cast<size_t>(font_id)]);
    ++g_font_stack_depth;
    return true;
}

extern "C" bool ImGui_FontPop() {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        g_font_stack_depth == 0) {
        return false;
    }
    ImGui::PopFont();
    --g_font_stack_depth;
    return true;
}

extern "C" bool ImGui_AndroidNewFrame(int width, int height) {
    if (ImGui::GetCurrentContext() == nullptr || !g_android_initialized ||
        !g_renderer_frame_ready ||
        g_frame_active || g_platform_frame_ready || width <= 0 || height <= 0) {
        g_renderer_frame_ready = false;
        g_platform_frame_ready = false;
        return false;
    }
    ImGui_ImplAndroid_NewFrame(width, height);
    g_platform_frame_ready = true;
    return true;
}

extern "C" bool ImGui_OpenGL3NewFrame() {
    if (ImGui::GetCurrentContext() == nullptr || !g_renderer_initialized ||
        g_frame_active || g_renderer_frame_ready || g_platform_frame_ready) {
        g_renderer_frame_ready = false;
        g_platform_frame_ready = false;
        return false;
    }
    ImGui_ImplOpenGL3_NewFrame();
    g_renderer_frame_ready = true;
    return true;
}

extern "C" bool ImGui_NewFrame() {
    if (ImGui::GetCurrentContext() == nullptr || g_frame_active ||
        !g_renderer_frame_ready || !g_platform_frame_ready) {
        g_renderer_frame_ready = false;
        g_platform_frame_ready = false;
        return false;
    }
    ImGui::NewFrame();
    g_frame_active = true;
    g_renderer_frame_ready = false;
    g_platform_frame_ready = false;
    g_draw_data_ready = false;
    g_font_stack_depth = 0;
    return true;
}

extern "C" int32_t ImGui_AndroidHandleInputEvent(void* input_event) {
    if (ImGui::GetCurrentContext() == nullptr || !g_android_initialized ||
        g_frame_active || input_event == nullptr) {
        return -1;
    }
    return ImGui_ImplAndroid_HandleInputEvent(static_cast<AInputEvent*>(input_event));
}

extern "C" bool ImGui_AndroidIsKeyCodeSupported(int32_t key_code) {
    return ImGui_ImplAndroid_IsKeyCodeSupported(key_code);
}

extern "C" bool ImGui_AndroidQueueKeyEvent(
    int32_t key_code, int32_t scan_code, int32_t action, int32_t meta_state) {
    if (ImGui::GetCurrentContext() == nullptr || !g_android_initialized ||
        g_frame_active) {
        return false;
    }
    return ImGui_ImplAndroid_HandleKeyEvent(
        key_code, scan_code, action, meta_state) != 0;
}

extern "C" bool ImGui_AndroidQueueCommittedText(const char* utf8_text) {
    if (ImGui::GetCurrentContext() == nullptr || !g_android_initialized ||
        g_frame_active || utf8_text == nullptr) {
        return false;
    }
    ImGui::GetIO().AddInputCharactersUTF8(utf8_text);
    return true;
}

extern "C" bool ImGui_AndroidSetRustTouchInput(bool enabled) {
    if (ImGui::GetCurrentContext() == nullptr || !g_android_initialized ||
        g_frame_active) {
        return false;
    }
    g_rust_touch_input_enabled = enabled;
    ImGui_ImplAndroid_SetTouchInputMode(enabled);
    return true;
}

extern "C" bool ImGui_AndroidQueueTouchEvent(int32_t action, float x, float y) {
    if (ImGui::GetCurrentContext() == nullptr || !g_android_initialized ||
        !g_rust_touch_input_enabled || g_frame_active) {
        return false;
    }
    if (action != 3 && (!std::isfinite(x) || !std::isfinite(y))) {
        return false;
    }

    ImGuiIO& io = ImGui::GetIO();
    io.AddMouseSourceEvent(ImGuiMouseSource_TouchScreen);
    // Keep action values in sync with Rust's NativeTouchAction.
    switch (action) {
        case 0:
            io.AddMousePosEvent(x, y);
            return true;
        case 1:
            io.AddMousePosEvent(x, y);
            io.AddMouseButtonEvent(0, true);
            return true;
        case 2:
            io.AddMousePosEvent(x, y);
            io.AddMouseButtonEvent(0, false);
            io.AddMousePosEvent(-std::numeric_limits<float>::max(),
                                -std::numeric_limits<float>::max());
            return true;
        case 3:
            io.AddMouseButtonEvent(0, false);
            io.AddMousePosEvent(-std::numeric_limits<float>::max(),
                                -std::numeric_limits<float>::max());
            return true;
        default:
            return false;
    }
}

extern "C" bool ImGui_AndroidUnityInputWantsCaptureMouse() {
    return ImGui::GetCurrentContext() != nullptr &&
           ImGui::GetIO().WantCaptureMouse;
}

extern "C" bool ImGui_Render() {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active) {
        return false;
    }
    PopTrackedFonts();
    ImGui::Render();
    g_frame_active = false;
    g_draw_data_ready = true;
    return true;
}

extern "C" bool ImGui_EndFrame() {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active) {
        return false;
    }
    PopTrackedFonts();
    ImGui::EndFrame();
    g_frame_active = false;
    g_draw_data_ready = false;
    return true;
}

extern "C" bool ImGui_RenderDrawData() {
    if (ImGui::GetCurrentContext() == nullptr || !g_renderer_initialized ||
        !g_draw_data_ready) {
        return false;
    }
    ImGui_ImplOpenGL3_RenderDrawData(ImGui::GetDrawData());
    g_draw_data_ready = false;
    return true;
}

extern "C" void ImGui_Text(const char* text) {
    ImGui::Text("%s", text);
}

extern "C" bool ImGui_Button(const char* label, float width, float height) {
    return ImGui::Button(label, ImVec2(width, height));
}

extern "C" bool ImGui_Checkbox(const char* label, bool* v) {
    return ImGui::Checkbox(label, v);
}

extern "C" bool ImGui_SliderInt(const char* label, int* v, int v_min, int v_max) {
    return ImGui::SliderInt(label, v, v_min, v_max);
}

extern "C" bool ImGui_SliderFloat(const char* label, float* v, float v_min, float v_max) {
    return ImGui::SliderFloat(label, v, v_min, v_max);
}

extern "C" void ImGui_Separator() {
    ImGui::Separator();
}

extern "C" void ImGui_SameLine() {
    ImGui::SameLine();
}

extern "C" void ImGui_SameLineAt(float offset_from_start_x, float spacing) {
    ImGui::SameLine(offset_from_start_x, spacing);
}

extern "C" void ImGui_Spacing() {
    ImGui::Spacing();
}

extern "C" bool ImGui_SetNextWindowPos(float x, float y, int condition) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        !std::isfinite(x) || !std::isfinite(y)) {
        return false;
    }
    ImGui::SetNextWindowPos(ImVec2(x, y), static_cast<ImGuiCond>(condition));
    return true;
}

extern "C" bool ImGui_SetNextWindowPosPivot(
    float x, float y, int condition, float pivot_x, float pivot_y) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        !std::isfinite(x) || !std::isfinite(y) ||
        !std::isfinite(pivot_x) || !std::isfinite(pivot_y)) {
        return false;
    }
    ImGui::SetNextWindowPos(
        ImVec2(x, y), static_cast<ImGuiCond>(condition), ImVec2(pivot_x, pivot_y));
    return true;
}

extern "C" bool ImGui_SetCurrentWindowPos(float x, float y) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        !std::isfinite(x) || !std::isfinite(y)) {
        return false;
    }
    ImGui::SetWindowPos(ImVec2(x, y), ImGuiCond_Always);
    return true;
}

extern "C" bool ImGui_SetNextWindowSize(float width, float height, int condition) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        !std::isfinite(width) || !std::isfinite(height) || width < 0.0f || height < 0.0f) {
        return false;
    }
    ImGui::SetNextWindowSize(ImVec2(width, height), static_cast<ImGuiCond>(condition));
    return true;
}

extern "C" bool ImGui_SetNextWindowSizeConstraints(
    float min_width, float min_height, float max_width, float max_height) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        !std::isfinite(min_width) || !std::isfinite(min_height) ||
        !std::isfinite(max_width) || !std::isfinite(max_height) ||
        min_width < 0.0f || min_height < 0.0f ||
        max_width < min_width || max_height < min_height) {
        return false;
    }
    ImGui::SetNextWindowSizeConstraints(
        ImVec2(min_width, min_height), ImVec2(max_width, max_height));
    return true;
}

extern "C" bool ImGui_SetCursorPos(float x, float y) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        !std::isfinite(x) || !std::isfinite(y)) {
        return false;
    }
    ImGui::SetCursorPos(ImVec2(x, y));
    return true;
}

extern "C" bool ImGui_GetCursorScreenPos(float* x, float* y) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active || x == nullptr || y == nullptr) {
        return false;
    }
    const ImVec2 position = ImGui::GetCursorScreenPos();
    *x = position.x;
    *y = position.y;
    return true;
}

extern "C" bool ImGui_InvisibleButton(const char* label, float width, float height) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active || label == nullptr ||
        !std::isfinite(width) || !std::isfinite(height) || width < 0.0f || height < 0.0f) {
        return false;
    }
    return ImGui::InvisibleButton(label, ImVec2(width, height));
}

extern "C" bool ImGui_IsItemHovered() {
    return ImGui::GetCurrentContext() != nullptr && g_frame_active && ImGui::IsItemHovered();
}

extern "C" bool ImGui_IsItemActive() {
    return ImGui::GetCurrentContext() != nullptr && g_frame_active && ImGui::IsItemActive();
}

extern "C" bool ImGui_WantsTextInput() {
    return ImGui::GetCurrentContext() != nullptr &&
        (g_frame_active || g_draw_data_ready) &&
        ImGui::GetIO().WantTextInput;
}

extern "C" bool ImGui_IsMouseDragging(int button) {
    return ImGui::GetCurrentContext() != nullptr && g_frame_active &&
        button >= 0 && button < ImGuiMouseButton_COUNT && ImGui::IsMouseDragging(button);
}

extern "C" bool ImGui_IsMouseReleased(int button) {
    return ImGui::GetCurrentContext() != nullptr && g_frame_active &&
        button >= 0 && button < ImGuiMouseButton_COUNT && ImGui::IsMouseReleased(button);
}

extern "C" bool ImGui_GetMouseDelta(float* x, float* y) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active || x == nullptr || y == nullptr) {
        return false;
    }
    const ImVec2 delta = ImGui::GetIO().MouseDelta;
    *x = delta.x;
    *y = delta.y;
    return true;
}

extern "C" float ImGui_GetDeltaTime() {
    return ImGui::GetCurrentContext() != nullptr && g_frame_active
        ? ImGui::GetIO().DeltaTime
        : 0.0f;
}

extern "C" bool ImGui_CalcTextSize(const char* text, float* width, float* height) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        text == nullptr || width == nullptr || height == nullptr) {
        return false;
    }
    const ImVec2 size = ImGui::CalcTextSize(text);
    *width = size.x;
    *height = size.y;
    return true;
}

extern "C" bool ImGui_DrawRectFilled(
    float min_x, float min_y, float max_x, float max_y,
    float r, float g, float b, float a, float rounding) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        !std::isfinite(min_x) || !std::isfinite(min_y) ||
        !std::isfinite(max_x) || !std::isfinite(max_y) ||
        !std::isfinite(r) || !std::isfinite(g) ||
        !std::isfinite(b) || !std::isfinite(a) || !std::isfinite(rounding)) {
        return false;
    }
    ImGui::GetWindowDrawList()->AddRectFilled(
        ImVec2(min_x, min_y), ImVec2(max_x, max_y),
        ImGui::ColorConvertFloat4ToU32(ImVec4(r, g, b, a)), rounding);
    return true;
}

extern "C" bool ImGui_DrawTextAt(
    float x, float y, float r, float g, float b, float a, const char* text) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active || text == nullptr ||
        !std::isfinite(x) || !std::isfinite(y) ||
        !std::isfinite(r) || !std::isfinite(g) ||
        !std::isfinite(b) || !std::isfinite(a)) {
        return false;
    }
    ImGui::GetWindowDrawList()->AddText(
        ImVec2(x, y), ImGui::ColorConvertFloat4ToU32(ImVec4(r, g, b, a)), text);
    return true;
}

extern "C" bool ImGui_SetLogoTextureRGBA(
    const unsigned char* pixels, size_t byte_count, int width, int height) {
    if (ImGui::GetCurrentContext() == nullptr || !g_renderer_initialized ||
        g_frame_active || pixels == nullptr || width <= 0 || height <= 0 ||
        static_cast<size_t>(width) > std::numeric_limits<size_t>::max() /
                                         static_cast<size_t>(height) / 4 ||
        byte_count != static_cast<size_t>(width) * static_cast<size_t>(height) * 4) {
        return false;
    }

    GLint previous_texture = 0;
    GLint previous_unpack_alignment = 4;
    glGetIntegerv(GL_TEXTURE_BINDING_2D, &previous_texture);
    glGetIntegerv(GL_UNPACK_ALIGNMENT, &previous_unpack_alignment);

    GLuint texture = 0;
    glGenTextures(1, &texture);
    if (texture == 0) {
        return false;
    }

    glBindTexture(GL_TEXTURE_2D, texture);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
    glTexImage2D(
        GL_TEXTURE_2D, 0, GL_RGBA, width, height, 0, GL_RGBA, GL_UNSIGNED_BYTE, pixels);
    glPixelStorei(GL_UNPACK_ALIGNMENT, previous_unpack_alignment);
    glBindTexture(GL_TEXTURE_2D, static_cast<GLuint>(previous_texture));

    if (g_logo_texture != 0) {
        glDeleteTextures(1, &g_logo_texture);
    }
    g_logo_texture = texture;
    return true;
}

extern "C" bool ImGui_DrawLogoAt(
    float x, float y, float width, float height, float alpha) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        g_logo_texture == 0 || !std::isfinite(x) || !std::isfinite(y) ||
        !std::isfinite(width) || !std::isfinite(height) ||
        !std::isfinite(alpha) || width <= 0.0f || height <= 0.0f ||
        alpha < 0.0f || alpha > 1.0f) {
        return false;
    }

    ImGui::GetWindowDrawList()->AddImage(
        (ImTextureID)(intptr_t)g_logo_texture,
        ImVec2(x, y), ImVec2(x + width, y + height),
        ImVec2(0, 0), ImVec2(1, 1),
        ImGui::ColorConvertFloat4ToU32(ImVec4(1, 1, 1, alpha)));
    return true;
}

extern "C" bool ImGui_SetTextureRGBA(
    const unsigned char* pixels, size_t byte_count, int width, int height) {
    if (ImGui::GetCurrentContext() == nullptr || !g_renderer_initialized ||
        g_frame_active || pixels == nullptr || width <= 0 || height <= 0 ||
        static_cast<size_t>(width) > std::numeric_limits<size_t>::max() /
                                         static_cast<size_t>(height) / 4 ||
        byte_count != static_cast<size_t>(width) * static_cast<size_t>(height) * 4) {
        return false;
    }

    GLint previous_texture = 0;
    GLint previous_unpack_alignment = 4;
    glGetIntegerv(GL_TEXTURE_BINDING_2D, &previous_texture);
    glGetIntegerv(GL_UNPACK_ALIGNMENT, &previous_unpack_alignment);

    GLuint texture = 0;
    glGenTextures(1, &texture);
    if (texture == 0) {
        return false;
    }
    glBindTexture(GL_TEXTURE_2D, texture);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
    glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, width, height, 0,
                 GL_RGBA, GL_UNSIGNED_BYTE, pixels);
    glPixelStorei(GL_UNPACK_ALIGNMENT, previous_unpack_alignment);
    glBindTexture(GL_TEXTURE_2D, static_cast<GLuint>(previous_texture));

    if (g_texture != 0) {
        glDeleteTextures(1, &g_texture);
    }
    g_texture = texture;
    return true;
}

extern "C" bool ImGui_DrawTextureAt(
    float x, float y, float width, float height, float alpha) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        g_texture == 0 || !std::isfinite(x) || !std::isfinite(y) ||
        !std::isfinite(width) || !std::isfinite(height) ||
        !std::isfinite(alpha) || width <= 0.0f || height <= 0.0f ||
        alpha < 0.0f || alpha > 1.0f) {
        return false;
    }
    ImGui::GetWindowDrawList()->AddImage(
        reinterpret_cast<ImTextureID>(static_cast<intptr_t>(g_texture)),
        ImVec2(x, y), ImVec2(x + width, y + height),
        ImVec2(0, 0), ImVec2(1, 1),
        ImGui::ColorConvertFloat4ToU32(ImVec4(1, 1, 1, alpha)));
    return true;
}

extern "C" bool ImGui_GetStyleColor(
    int index, float* r, float* g, float* b, float* a) {
    if (ImGui::GetCurrentContext() == nullptr || index < 0 || index >= ImGuiCol_COUNT ||
        r == nullptr || g == nullptr || b == nullptr || a == nullptr) {
        return false;
    }
    const ImVec4 color = ImGui::GetStyle().Colors[index];
    *r = color.x;
    *g = color.y;
    *b = color.z;
    *a = color.w;
    return true;
}

extern "C" bool ImGui_SetMouseCursor(int cursor) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        cursor < 0 || cursor >= ImGuiMouseCursor_COUNT) {
        return false;
    }
    ImGui::SetMouseCursor(static_cast<ImGuiMouseCursor>(cursor));
    return true;
}

extern "C" bool ImGui_SetWindowFontScale(float scale) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        !std::isfinite(scale) || scale <= 0.0f) {
        return false;
    }
    ImGui::SetWindowFontScale(scale);
    return true;
}

extern "C" bool ImGui_SetNextWindowBgAlpha(float alpha) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        !std::isfinite(alpha) || alpha < 0.0f || alpha > 1.0f) {
        return false;
    }
    ImGui::SetNextWindowBgAlpha(alpha);
    return true;
}

extern "C" bool ImGui_GetCurrentWindowBounds(
    float* x, float* y, float* width, float* height) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        x == nullptr || y == nullptr || width == nullptr || height == nullptr) {
        return false;
    }

    const ImVec2 position = ImGui::GetWindowPos();
    const ImVec2 size = ImGui::GetWindowSize();
    if (!std::isfinite(position.x) || !std::isfinite(position.y) ||
        !std::isfinite(size.x) || !std::isfinite(size.y) ||
        size.x <= 0.0f || size.y <= 0.0f) {
        return false;
    }

    *x = position.x;
    *y = position.y;
    *width = size.x;
    *height = size.y;
    return true;
}

extern "C" bool ImGui_StyleScaleAllSizes(float scale) {
    if (ImGui::GetCurrentContext() == nullptr || g_frame_active ||
        !std::isfinite(scale) || scale <= 0.0f) {
        return false;
    }
    ImGui::GetStyle().ScaleAllSizes(scale);
    return true;
}

extern "C" bool ImGui_Begin(const char* name, bool* p_open, int flags) {
    return ImGui::Begin(name, p_open, flags);
}

extern "C" void ImGui_End() {
    ImGui::End();
}

extern "C" bool ImGui_BeginChild(const char* str_id, float width, float height, bool border, int flags) {
    return ImGui::BeginChild(str_id, ImVec2(width, height), border, flags);
}

extern "C" void ImGui_EndChild() {
    ImGui::EndChild();
}

extern "C" void ImGui_OpenPopup(const char* str_id) {
    ImGui::OpenPopup(str_id);
}

extern "C" bool ImGui_BeginPopupModal(const char* name, bool* p_open, int flags) {
    return ImGui::BeginPopupModal(name, p_open, flags);
}

extern "C" void ImGui_EndPopup() {
    ImGui::EndPopup();
}

extern "C" bool ImGui_CloseCurrentPopup() {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active) {
        return false;
    }
    ImGui::CloseCurrentPopup();
    return true;
}

extern "C" void ImGui_PushStyleColor(int idx, float r, float g, float b, float a) {
    ImGui::PushStyleColor(idx, ImVec4(r, g, b, a));
}

extern "C" void ImGui_PopStyleColor(int count) {
    ImGui::PopStyleColor(count);
}

extern "C" void ImGui_PushStyleVar(int idx, float val) {
    ImGui::PushStyleVar(idx, val);
}

extern "C" void ImGui_PushStyleVarVec2(int idx, float x, float y) {
    if (ImGui::GetCurrentContext() == nullptr || !g_frame_active ||
        !std::isfinite(x) || !std::isfinite(y)) {
        return;
    }
    ImGui::PushStyleVar(idx, ImVec2(x, y));
}

extern "C" void ImGui_PopStyleVar(int count) {
    ImGui::PopStyleVar(count);
}

extern "C" void ImGui_PushItemWidth(float width) {
    ImGui::PushItemWidth(width);
}

extern "C" void ImGui_PopItemWidth() {
    ImGui::PopItemWidth();
}

extern "C" void ImGui_BeginDisabled(bool disabled) {
    if (ImGui::GetCurrentContext() != nullptr && g_frame_active) {
        ImGui::BeginDisabled(disabled);
    }
}

extern "C" void ImGui_EndDisabled() {
    if (ImGui::GetCurrentContext() != nullptr && g_frame_active) {
        ImGui::EndDisabled();
    }
}

extern "C" bool ImGui_InputText(const char* label, char* buf, size_t buf_size, int flags) {
    return ImGui::InputText(label, buf, buf_size, flags);
}

extern "C" void ImGui_Columns(int count, const char* id, bool border) {
    ImGui::Columns(count, id, border);
}

extern "C" void ImGui_NextColumn() {
    ImGui::NextColumn();
}

extern "C" void ImGui_SetColumnOffset(int column_index, float offset_x) {
    ImGui::SetColumnOffset(column_index, offset_x);
}

extern "C" bool ImGui_BeginTable(const char* str_id, int column, int flags) {
    return ImGui::BeginTable(str_id, column, flags);
}

extern "C" void ImGui_EndTable() {
    ImGui::EndTable();
}

extern "C" void ImGui_TableNextColumn() {
    ImGui::TableNextColumn();
}

extern "C" bool ImGui_BeginTabBar(const char* str_id, int flags) {
    return ImGui::BeginTabBar(str_id, flags);
}

extern "C" void ImGui_EndTabBar() {
    ImGui::EndTabBar();
}

extern "C" bool ImGui_BeginTabItem(const char* label, bool* p_open, int flags) {
    return ImGui::BeginTabItem(label, p_open, flags);
}

extern "C" void ImGui_EndTabItem() {
    ImGui::EndTabItem();
}

extern "C" float ImGui_GetFramerate() {
    return ImGui::GetIO().Framerate;
}
