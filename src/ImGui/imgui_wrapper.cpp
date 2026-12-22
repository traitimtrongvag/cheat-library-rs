#include "imgui.h"
#include "imgui_impl_android.h"
#include "imgui_impl_opengl3.h"
#include "imgui_wrapper.h"
#include "imgui_internal.h"
#include "Font.h"
#include "Themes.h"

#include <cmath>
#include <deque>
#include <limits>
#include <vector>

namespace {

bool g_renderer_initialized = false;
bool g_android_initialized = false;
bool g_frame_active = false;
bool g_renderer_frame_ready = false;
bool g_platform_frame_ready = false;
bool g_draw_data_ready = false;
size_t g_font_stack_depth = 0;
std::vector<ImFont*> g_fonts;
std::vector<int> g_font_config_indices;
std::deque<std::vector<ImWchar>> g_owned_glyph_ranges;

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

    ImFontConfig config;
    config.MergeMode = merge;
    config.FontDataOwnedByAtlas = false;
    config.PixelSnapH = true;
    config.OversampleH = 2;
    config.OversampleV = 2;

    const int config_index = io.Fonts->ConfigData.Size;
    ImFont* font = io.Fonts->AddFontFromMemoryTTF(
        const_cast<unsigned char*>(data), static_cast<int>(data_size), pixel_size,
        &config, glyph_ranges);
    if (font == nullptr) {
        return -1;
    }

    const int font_id = static_cast<int>(g_fonts.size());
    g_fonts.push_back(font);
    g_font_config_indices.push_back(config_index);
    return font_id;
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
    return true;
}

extern "C" void ImGui_Shutdown() {
    if (ImGui::GetCurrentContext() != nullptr && g_frame_active) {
        PopTrackedFonts();
        ImGui::EndFrame();
    }
    if (ImGui::GetCurrentContext() != nullptr && g_renderer_initialized) {
        ImGui_ImplOpenGL3_Shutdown();
    }
    if (ImGui::GetCurrentContext() != nullptr && g_android_initialized) {
        ImGui_ImplAndroid_Shutdown();
    }
    if (ImGui::GetCurrentContext() != nullptr) {
        ImGui::DestroyContext();
    }
    g_renderer_initialized = false;
    g_android_initialized = false;
    g_frame_active = false;
    g_renderer_frame_ready = false;
    g_platform_frame_ready = false;
    g_draw_data_ready = false;
    g_fonts.clear();
    g_font_config_indices.clear();
    g_owned_glyph_ranges.clear();
    g_font_stack_depth = 0;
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
    return g_renderer_initialized;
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
    ImFont* previous_current_font = context.Font;
    const int current_font_index = FindFontIndex(previous_atlas, previous_current_font);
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
        g_frame_active || width <= 0 || height <= 0) {
        return false;
    }
    ImGui_ImplAndroid_NewFrame(width, height);
    g_platform_frame_ready = true;
    return true;
}

extern "C" bool ImGui_OpenGL3NewFrame() {
    if (ImGui::GetCurrentContext() == nullptr || !g_renderer_initialized ||
        g_frame_active) {
        return false;
    }
    ImGui_ImplOpenGL3_NewFrame();
    g_renderer_frame_ready = true;
    return true;
}

extern "C" bool ImGui_NewFrame() {
    if (ImGui::GetCurrentContext() == nullptr || g_frame_active ||
        !g_renderer_frame_ready || !g_platform_frame_ready) {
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

extern "C" void ImGui_Spacing() {
    ImGui::Spacing();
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

extern "C" void ImGui_PushStyleColor(int idx, float r, float g, float b, float a) {
    ImGui::PushStyleColor(idx, ImVec4(r, g, b, a));
}

extern "C" void ImGui_PopStyleColor(int count) {
    ImGui::PopStyleColor(count);
}

extern "C" void ImGui_PushStyleVar(int idx, float val) {
    ImGui::PushStyleVar(idx, val);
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

extern "C" void* ImGui_GetIO() {
    return (void*)&ImGui::GetIO();
}

extern "C" float ImGui_GetFramerate() {
    return ImGui::GetIO().Framerate;
}

extern "C" void DrawImGuiStyle_Wrapper() {
    if (ImGui::GetCurrentContext() != nullptr) {
        DrawImGuiStyle();
    }
}