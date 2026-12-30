#ifndef IMGUI_WRAPPER_H
#define IMGUI_WRAPPER_H

#include <stddef.h>
#include <stdbool.h>
#include <stdint.h>

// C ABI shared with Rust FFI; keep declarations synchronized with
// imgui_wrapper.cpp.
#ifdef __cplusplus
extern "C" {
#endif

bool ImGui_CreateContext();
void ImGui_Shutdown();
void ImGui_AbandonContext();
bool ImGui_InitOpenGL3(const char* glsl_version);
bool ImGui_SetIniFilenameEnabled(bool enabled);
bool ImGui_ApplyTheme(int theme);
int ImGui_FontAddFromMemoryTTF(const unsigned char* data, size_t data_size,
                               float pixel_size, bool merge,
                               const uint16_t* glyph_ranges, size_t range_count);
int ImGui_FontAddNotoMono(float pixel_size, bool merge);
bool ImGui_FontAtlasRebuild();
bool ImGui_FontSetGlobalScale(float scale);
bool ImGui_FontPush(int font_id);
bool ImGui_FontPop();
int32_t ImGui_AndroidHandleInputEvent(void* input_event);
bool ImGui_AndroidIsKeyCodeSupported(int32_t key_code);
bool ImGui_AndroidQueueKeyEvent(int32_t key_code, int32_t scan_code, int32_t action, int32_t meta_state);
bool ImGui_AndroidQueueCommittedText(const char* utf8_text);
bool ImGui_AndroidSetRustTouchInput(bool enabled);
bool ImGui_AndroidQueueTouchEvent(int32_t action, float x, float y);
bool ImGui_AndroidUnityInputWantsCaptureMouse();
bool ImGui_AndroidNewFrame(int width, int height);
bool ImGui_OpenGL3NewFrame();
bool ImGui_NewFrame();
bool ImGui_Render();
bool ImGui_EndFrame();
bool ImGui_RenderDrawData();

void ImGui_Text(const char* text);
bool ImGui_Button(const char* label, float width, float height);
bool ImGui_Checkbox(const char* label, bool* v);
bool ImGui_SliderInt(const char* label, int* v, int v_min, int v_max);
bool ImGui_SliderFloat(const char* label, float* v, float v_min, float v_max);
void ImGui_Separator();
void ImGui_SameLine();
void ImGui_SameLineAt(float offset_from_start_x, float spacing);
void ImGui_Spacing();
bool ImGui_SetNextWindowPos(float x, float y, int condition);
bool ImGui_SetNextWindowPosPivot(float x, float y, int condition, float pivot_x, float pivot_y);
bool ImGui_SetCurrentWindowPos(float x, float y);
bool ImGui_SetNextWindowSize(float width, float height, int condition);
bool ImGui_SetNextWindowSizeConstraints(float min_width, float min_height,
                                        float max_width, float max_height);
bool ImGui_SetNextWindowBgAlpha(float alpha);
bool ImGui_GetCurrentWindowBounds(float* x, float* y, float* width, float* height);
bool ImGui_SetCursorPos(float x, float y);
bool ImGui_GetCursorScreenPos(float* x, float* y);
bool ImGui_InvisibleButton(const char* label, float width, float height);
bool ImGui_IsItemHovered();
bool ImGui_IsItemActive();
bool ImGui_WantsTextInput();
bool ImGui_IsMouseDragging(int button);
bool ImGui_IsMouseReleased(int button);
bool ImGui_GetMouseDelta(float* x, float* y);
float ImGui_GetDeltaTime();
bool ImGui_CalcTextSize(const char* text, float* width, float* height);
bool ImGui_DrawRectFilled(float min_x, float min_y, float max_x, float max_y,
                          float r, float g, float b, float a, float rounding);
bool ImGui_DrawTextAt(float x, float y, float r, float g, float b, float a,
                      const char* text);
bool ImGui_SetLogoTextureRGBA(const unsigned char* pixels, size_t byte_count,
                              int width, int height);
bool ImGui_DrawLogoAt(float x, float y, float width, float height, float alpha);
bool ImGui_SetTextureRGBA(const unsigned char* pixels, size_t byte_count,
                          int width, int height);
bool ImGui_DrawTextureAt(float x, float y, float width, float height, float alpha);
bool ImGui_GetStyleColor(int index, float* r, float* g, float* b, float* a);
bool ImGui_SetMouseCursor(int cursor);
bool ImGui_SetWindowFontScale(float scale);
bool ImGui_StyleScaleAllSizes(float scale);

bool ImGui_Begin(const char* name, bool* p_open, int flags);
void ImGui_End();
bool ImGui_BeginChild(const char* str_id, float width, float height, bool border, int flags);
void ImGui_EndChild();

void ImGui_OpenPopup(const char* str_id);
bool ImGui_BeginPopupModal(const char* name, bool* p_open, int flags);
void ImGui_EndPopup();
bool ImGui_CloseCurrentPopup();

void ImGui_PushStyleColor(int idx, float r, float g, float b, float a);
void ImGui_PopStyleColor(int count);
void ImGui_PushStyleVar(int idx, float val);
void ImGui_PushStyleVarVec2(int idx, float x, float y);
void ImGui_PopStyleVar(int count);
void ImGui_PushItemWidth(float width);
void ImGui_PopItemWidth();
void ImGui_BeginDisabled(bool disabled);
void ImGui_EndDisabled();

bool ImGui_InputText(const char* label, char* buf, size_t buf_size, int flags);

void ImGui_Columns(int count, const char* id, bool border);
void ImGui_NextColumn();
void ImGui_SetColumnOffset(int column_index, float offset_x);

bool ImGui_BeginTable(const char* str_id, int column, int flags);
void ImGui_EndTable();
void ImGui_TableNextColumn();

bool ImGui_BeginTabBar(const char* str_id, int flags);
void ImGui_EndTabBar();
bool ImGui_BeginTabItem(const char* label, bool* p_open, int flags);
void ImGui_EndTabItem();

float ImGui_GetFramerate();

#ifdef __cplusplus
}
#endif

#endif // IMGUI_WRAPPER_H