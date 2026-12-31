// This adapter uses the reference Zygisk header for its exact module ABI. Rust
// owns lifecycle state and behavior; the bridge only translates virtual calls
// and the opaque Api handle across the C ABI.
#include <Zygisk.hpp>

#include <cstdint>

extern "C" {
void* cognac_zygisk_create();
void cognac_zygisk_on_load(void* state, void* api, void* env);
void cognac_zygisk_pre_app(void* state, void* api, int32_t uid, int32_t gid);
void cognac_zygisk_post_app(void* state, int32_t uid, int32_t gid);
void cognac_zygisk_pre_server(void* state, void* api, int32_t uid, int32_t gid);
void cognac_zygisk_post_server(void* state, int32_t uid, int32_t gid);

uint32_t cognac_zygisk_api_flags(void* api);
void cognac_zygisk_api_hook_jni_methods(void* api, void* env,
                                        const char* class_name, void* methods,
                                        int32_t count);
void cognac_zygisk_api_set_option(void* api, int32_t option);
int cognac_zygisk_api_connect_companion(void* api);
int cognac_zygisk_api_get_module_dir(void* api);
void cognac_zygisk_api_plt_hook_register(void* api, const char* regex,
                                         const char* symbol, void* new_func,
                                         void** old_func);
void cognac_zygisk_api_plt_hook_exclude(void* api, const char* regex,
                                        const char* symbol);
bool cognac_zygisk_api_plt_hook_commit(void* api);
}

namespace {

class CognacModule final : public zygisk::ModuleBase {
   public:
    void onLoad(zygisk::Api* api, JNIEnv* env) override {
        api_ = api;
        state_ = cognac_zygisk_create();
        if (state_ != nullptr) {
            cognac_zygisk_on_load(state_, api_, env);
        }
    }

    void preAppSpecialize(zygisk::AppSpecializeArgs* args) override {
        if (state_ != nullptr) {
            cognac_zygisk_pre_app(state_, api_, args->uid, args->gid);
        }
    }

    void postAppSpecialize(const zygisk::AppSpecializeArgs* args) override {
        if (state_ != nullptr) {
            cognac_zygisk_post_app(state_, args->uid, args->gid);
        }
    }

    void preServerSpecialize(zygisk::ServerSpecializeArgs* args) override {
        if (state_ != nullptr) {
            cognac_zygisk_pre_server(state_, api_, args->uid, args->gid);
        }
    }

    void postServerSpecialize(const zygisk::ServerSpecializeArgs* args) override {
        if (state_ != nullptr) {
            cognac_zygisk_post_server(state_, args->uid, args->gid);
        }
    }

   private:
    zygisk::Api* api_ = nullptr;
    void* state_ = nullptr;
};

}  // namespace

extern "C" void cognac_zygisk_module_entry(zygisk::internal::api_table* table,
                                           JNIEnv* env) {
    zygisk::internal::entry_impl<CognacModule>(table, env);
}

extern "C" uint32_t cognac_zygisk_api_flags(void* api) {
    return api == nullptr ? 0 : static_cast<zygisk::Api*>(api)->getFlags();
}

extern "C" void cognac_zygisk_api_hook_jni_methods(
    void* api, void* env, const char* class_name, void* methods, int32_t count) {
    if (api != nullptr && env != nullptr && methods != nullptr && count >= 0) {
        static_cast<zygisk::Api*>(api)->hookJniNativeMethods(
            static_cast<JNIEnv*>(env), class_name,
            static_cast<JNINativeMethod*>(methods), count);
    }
}

extern "C" void cognac_zygisk_api_set_option(void* api, int32_t option) {
    if (api != nullptr) {
        static_cast<zygisk::Api*>(api)->setOption(
            static_cast<zygisk::Option>(option));
    }
}

extern "C" int cognac_zygisk_api_connect_companion(void* api) {
    return api == nullptr ? -1
                          : static_cast<zygisk::Api*>(api)->connectCompanion();
}

extern "C" int cognac_zygisk_api_get_module_dir(void* api) {
    return api == nullptr ? -1 : static_cast<zygisk::Api*>(api)->getModuleDir();
}

extern "C" void cognac_zygisk_api_plt_hook_register(
    void* api, const char* regex, const char* symbol, void* new_func,
    void** old_func) {
    if (api != nullptr) {
        static_cast<zygisk::Api*>(api)->pltHookRegister(regex, symbol, new_func,
                                                        old_func);
    }
}

extern "C" void cognac_zygisk_api_plt_hook_exclude(void* api, const char* regex,
                                                   const char* symbol) {
    if (api != nullptr) {
        static_cast<zygisk::Api*>(api)->pltHookExclude(regex, symbol);
    }
}

extern "C" bool cognac_zygisk_api_plt_hook_commit(void* api) {
    return api != nullptr && static_cast<zygisk::Api*>(api)->pltHookCommit();
}
