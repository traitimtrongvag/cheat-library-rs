// This adapter uses the reference Zygisk header for its exact module ABI. Rust
// owns lifecycle state and behavior; the bridge only translates virtual calls
// and the opaque Api handle across the C ABI.
#include <Zygisk.hpp>

#include <cstdint>

extern "C" {
void *cognac_zygisk_create();
void cognac_zygisk_log_bridge(int32_t level, const char *message);
void cognac_zygisk_on_load(void *state, void *api, void *env);
bool cognac_zygisk_process_selected(void *api, void *env, void *process_name);
void cognac_zygisk_pre_app(void *state, void *api, int32_t uid, int32_t gid);
bool cognac_zygisk_post_app_with_vm(void *state, void *vm, int32_t uid,
                                    int32_t gid);
void cognac_zygisk_pre_server(void *state, void *api, int32_t uid, int32_t gid);
void cognac_zygisk_post_server(void *state, int32_t uid, int32_t gid);

uint32_t cognac_zygisk_api_flags(void *api);
void cognac_zygisk_api_hook_jni_methods(void *api, void *env,
                                        const char *class_name, void *methods,
                                        int32_t count);
void cognac_zygisk_api_set_option(void *api, int32_t option);
int cognac_zygisk_api_connect_companion(void *api);
int cognac_zygisk_api_get_module_dir(void *api);
void cognac_zygisk_api_plt_hook_register(void *api, const char *regex,
                                         const char *symbol, void *new_func,
                                         void **old_func);
void cognac_zygisk_api_plt_hook_exclude(void *api, const char *regex,
                                        const char *symbol);
bool cognac_zygisk_api_plt_hook_commit(void *api);
}

namespace {

void log_stage(int32_t level, const char *message) {
  cognac_zygisk_log_bridge(level, message);
}

enum class StartupState {
  Uninitialized,
  Loaded,
  Rejected,
  Selected,
  Starting,
  Started,
  Failed,
};

class CognacModule final : public zygisk::ModuleBase {
public:
  void onLoad(zygisk::Api *api, JNIEnv *env) override {
    if (startup_state_ != StartupState::Uninitialized || api == nullptr ||
        env == nullptr) {
      startup_state_ = StartupState::Failed;
      api_ = nullptr;
      vm_ = nullptr;
      log_stage(2, "onLoad failed: invalid module state, API, or JNIEnv");
      return;
    }
    if (env->GetJavaVM(&vm_) != JNI_OK || vm_ == nullptr) {
      startup_state_ = StartupState::Failed;
      api_ = nullptr;
      vm_ = nullptr;
      log_stage(2, "onLoad failed: could not obtain JavaVM");
      return;
    }
    api_ = api;
    state_ = cognac_zygisk_create();
    if (state_ == nullptr) {
      startup_state_ = StartupState::Failed;
      api_ = nullptr;
      vm_ = nullptr;
      log_stage(2, "onLoad failed: Rust runtime creation failed");
      return;
    }
    startup_state_ = StartupState::Loaded;
    cognac_zygisk_on_load(state_, api_, env);
  }

  void preAppSpecialize(zygisk::AppSpecializeArgs *args) override {
    if (startup_state_ != StartupState::Loaded) {
      log_stage(1,
                "preAppSpecialize skipped: module is not in the initial state");
      return;
    }
    if (args == nullptr || api_ == nullptr || vm_ == nullptr || state_ == nullptr) {
      startup_state_ = StartupState::Failed;
      api_ = nullptr;
      vm_ = nullptr;
      log_stage(2, "preAppSpecialize failed: specialization arguments or saved "
                   "API state are invalid");
      return;
    }

    JNIEnv *env = nullptr;
    if (vm_->GetEnv(reinterpret_cast<void **>(&env), JNI_VERSION_1_6) !=
            JNI_OK ||
        env == nullptr) {
      startup_state_ = StartupState::Failed;
      api_ = nullptr;
      vm_ = nullptr;
      log_stage(2, "preAppSpecialize failed: JavaVM could not provide the "
                   "current JNIEnv");
      return;
    }

    const bool selected =
        cognac_zygisk_process_selected(api_, env, args->nice_name);
    if (selected) {
      startup_state_ = StartupState::Selected;
      cognac_zygisk_pre_app(state_, api_, args->uid, args->gid);
    } else {
      startup_state_ = StartupState::Rejected;
    }
    api_ = nullptr;
    if (!selected) {
      vm_ = nullptr;
    }
  }

  void postAppSpecialize(const zygisk::AppSpecializeArgs *args) override {
    if (startup_state_ == StartupState::Uninitialized ||
        startup_state_ == StartupState::Loaded) {
      startup_state_ = StartupState::Failed;
      vm_ = nullptr;
      log_stage(
          2, "postAppSpecialize failed: pre-specialization did not complete");
      return;
    }
    if (startup_state_ != StartupState::Selected) {
      return;
    }
    startup_state_ = StartupState::Starting;
    if (args == nullptr || vm_ == nullptr) {
      startup_state_ = StartupState::Failed;
      vm_ = nullptr;
      log_stage(2, "postAppSpecialize failed: specialization arguments or "
                   "JavaVM are invalid");
      return;
    }

    if (!cognac_zygisk_post_app_with_vm(state_, vm_, args->uid, args->gid)) {
      startup_state_ = StartupState::Failed;
      vm_ = nullptr;
      log_stage(
          2, "postAppSpecialize failed: Rust lifecycle initialization failed");
      return;
    }
    startup_state_ = StartupState::Started;
    vm_ = nullptr;
    log_stage(0, "postAppSpecialize completed");
  }

  void preServerSpecialize(zygisk::ServerSpecializeArgs *args) override {
    if (state_ != nullptr && api_ != nullptr && args != nullptr) {
      cognac_zygisk_pre_server(state_, api_, args->uid, args->gid);
    }
  }

  void postServerSpecialize(const zygisk::ServerSpecializeArgs *args) override {
    if (state_ != nullptr && args != nullptr) {
      cognac_zygisk_post_server(state_, args->uid, args->gid);
    }
  }

private:
  StartupState startup_state_ = StartupState::Uninitialized;
  zygisk::Api *api_ = nullptr;
  JavaVM *vm_ = nullptr;
  void *state_ = nullptr;
};

} // namespace

extern "C" void cognac_zygisk_module_entry(zygisk::internal::api_table *table,
                                           JNIEnv *env) {
  zygisk::internal::entry_impl<CognacModule>(table, env);
}

extern "C" uint32_t cognac_zygisk_api_flags(void *api) {
  return api == nullptr ? 0 : static_cast<zygisk::Api *>(api)->getFlags();
}

extern "C" void cognac_zygisk_api_hook_jni_methods(
    void *api, void *env, const char *class_name, void *methods, int32_t count) {
  if (api != nullptr && env != nullptr && class_name != nullptr &&
      methods != nullptr && count >= 0) {
    static_cast<zygisk::Api *>(api)->hookJniNativeMethods(
        static_cast<JNIEnv *>(env), class_name,
        static_cast<JNINativeMethod *>(methods), count);
  }
}

extern "C" void cognac_zygisk_api_set_option(void *api, int32_t option) {
  if (api != nullptr) {
    static_cast<zygisk::Api *>(api)->setOption(
        static_cast<zygisk::Option>(option));
  }
}

extern "C" int cognac_zygisk_api_connect_companion(void *api) {
  return api == nullptr ? -1
                        : static_cast<zygisk::Api *>(api)->connectCompanion();
}

extern "C" int cognac_zygisk_api_get_module_dir(void *api) {
  return api == nullptr ? -1 : static_cast<zygisk::Api *>(api)->getModuleDir();
}

extern "C" void cognac_zygisk_api_plt_hook_register(void *api,
                                                    const char *regex,
                                                    const char *symbol,
                                                    void *new_func,
                                                    void **old_func) {
  if (api != nullptr) {
    static_cast<zygisk::Api *>(api)->pltHookRegister(regex, symbol, new_func,
                                                     old_func);
  }
}

extern "C" void cognac_zygisk_api_plt_hook_exclude(void *api, const char *regex,
                                                   const char *symbol) {
  if (api != nullptr) {
    static_cast<zygisk::Api *>(api)->pltHookExclude(regex, symbol);
  }
}

extern "C" bool cognac_zygisk_api_plt_hook_commit(void *api) {
  return api != nullptr && static_cast<zygisk::Api *>(api)->pltHookCommit();
}
