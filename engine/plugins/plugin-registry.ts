import type { EngineRuntime } from "../runtime";
import { EnginePlugin } from "./plugin-contract";

export class PluginRegistry {
  private plugins = new Map<string, EnginePlugin>();
  private installOrder: string[] = [];

  public install(plugin: EnginePlugin, runtime: EngineRuntime): void {
    if (this.plugins.has(plugin.id)) {
      throw new Error(`El plugin "${plugin.id}" ya está instalado.`);
    }

    if (plugin.requires) {
      for (const depId of plugin.requires) {
        if (!this.plugins.has(depId)) {
          throw new Error(
            `El plugin "${plugin.id}" requiere "${depId}", pero no está instalado.`
          );
        }
      }
    }

    plugin.install(runtime);
    this.plugins.set(plugin.id, plugin);
    this.installOrder.push(plugin.id);
    runtime.events.emit("plugin:installed", {
      id: plugin.id,
      version: plugin.version,
    });
  }

  public uninstall(pluginId: string, runtime: EngineRuntime): void {
    const plugin = this.plugins.get(pluginId);
    if (!plugin) return;

    // Evita quitar un plugin si otro activo depende de él
    for (const active of this.plugins.values()) {
      if (active.id !== pluginId && active.requires?.includes(pluginId)) {
        throw new Error(
          `No se puede desinstalar "${pluginId}" porque "${active.id}" depende de él.`
        );
      }
    }

    plugin.uninstall?.(runtime);
    this.plugins.delete(pluginId);
    this.installOrder = this.installOrder.filter((id) => id !== pluginId);
    runtime.events.emit("plugin:uninstalled", { id: pluginId });
  }

  public has(pluginId: string): boolean {
    return this.plugins.has(pluginId);
  }

  public get(pluginId: string): EnginePlugin | undefined {
    return this.plugins.get(pluginId);
  }

  public list(): EnginePlugin[] {
    return this.installOrder
      .map((id) => this.plugins.get(id))
      .filter((p): p is EnginePlugin => Boolean(p));
  }

  public uninstallAll(runtime: EngineRuntime): void {
    for (let i = this.installOrder.length - 1; i >= 0; i--) {
      const id = this.installOrder[i];
      const plugin = this.plugins.get(id);
      plugin?.uninstall?.(runtime);
      this.plugins.delete(id);
    }
    this.installOrder = [];
  }
}
