


#pragma once
#include "../imgui.h"      // IMGUI_IMPL_API
#ifndef IMGUI_DISABLE

// Android platform backend entry points used by the C++ wrapper.
struct ANativeWindow;
struct AInputEvent;

IMGUI_IMPL_API bool     ImGui_ImplAndroid_Init(ANativeWindow* window);
IMGUI_IMPL_API int32_t  ImGui_ImplAndroid_HandleInputEvent(AInputEvent* input_event);
IMGUI_IMPL_API int32_t  ImGui_ImplAndroid_HandleKeyEvent(int32_t key_code, int32_t scan_code, int32_t action, int32_t meta_state);
IMGUI_IMPL_API bool     ImGui_ImplAndroid_IsKeyCodeSupported(int32_t key_code);
IMGUI_IMPL_API void     ImGui_ImplAndroid_SetTouchInputMode(bool rust_owned);
IMGUI_IMPL_API void     ImGui_ImplAndroid_Shutdown();
IMGUI_IMPL_API void     ImGui_ImplAndroid_NewFrame(int width, int height);

#endif // #ifndef IMGUI_DISABLE
