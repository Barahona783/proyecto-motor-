#ifndef PROYECTO_MOTOR_PLUGIN_H
#define PROYECTO_MOTOR_PLUGIN_H

#include <stdint.h>

#if defined(_WIN32)
#define PM_PLUGIN_EXPORT __declspec(dllexport)
#else
#define PM_PLUGIN_EXPORT __attribute__((visibility("default")))
#endif

#ifdef __cplusplus
extern "C" {
#endif

#define PM_PLUGIN_ABI_VERSION 1u

typedef struct PmEngineApi {
  uint32_t struct_size;
  uint32_t abi_version;
  void *engine_context;
  void (*log)(void *engine_context, uint32_t level, const char *message);
} PmEngineApi;

typedef struct PmPluginDescriptor {
  uint32_t struct_size;
  uint32_t abi_version;
  const char *plugin_id;
  int32_t (*on_load)(const PmEngineApi *engine);
  void (*on_unload)(void);
} PmPluginDescriptor;

typedef const PmPluginDescriptor *(*PmPluginEntryPoint)(void);

PM_PLUGIN_EXPORT const PmPluginDescriptor *pm_plugin_entry(void);

#ifdef __cplusplus
}
#endif

#endif

