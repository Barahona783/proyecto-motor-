#include "proyecto_motor_plugin.h"

namespace {

const PmEngineApi *engine_api = nullptr;

int32_t on_load(const PmEngineApi *engine) {
  if (engine == nullptr || engine->abi_version != PM_PLUGIN_ABI_VERSION) {
    return 0;
  }

  engine_api = engine;
  if (engine_api->log != nullptr) {
    engine_api->log(engine_api->engine_context, 1, "Hello from a C++ plugin");
  }
  return 1;
}

void on_unload() {
  engine_api = nullptr;
}

const PmPluginDescriptor descriptor = {
    sizeof(PmPluginDescriptor),
    PM_PLUGIN_ABI_VERSION,
    "hello-plugin",
    on_load,
    on_unload,
};

} // namespace

extern "C" PM_PLUGIN_EXPORT const PmPluginDescriptor *pm_plugin_entry(void) {
  return &descriptor;
}

