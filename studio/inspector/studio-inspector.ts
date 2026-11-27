import type { EngineRuntime } from "../../engine/runtime";
import { RuntimeSnapshot } from "./runtime-snapshot";

export class StudioInspector {
  private readonly maxHistory: number;
  private history: RuntimeSnapshot[] = [];

  constructor(maxHistory = 120) {
    this.maxHistory = Math.max(1, maxHistory);
  }

  public capture(runtime: EngineRuntime, nowMs: number = Date.now()): RuntimeSnapshot {
    const viewport = runtime.platform.getViewport();
    const snapshot: RuntimeSnapshot = {
      capturedAtMs: nowMs,
      running: runtime.loop.isRunning(),
      paused: runtime.clock.isPaused(),
      elapsedSeconds: runtime.clock.getElapsed(),
      lastDeltaSeconds: runtime.clock.getDelta(),
      activeSceneId: runtime.getScene()?.id ?? null,
      installedPlugins: runtime.plugins.list().map((p) => ({
        id: p.id,
        version: p.version,
      })),
      memory: {
        usedBytes: runtime.resources.budget.getUsedBytes(),
        maxBytes: runtime.resources.budget.getMaxBytes(),
        availableBytes: runtime.resources.budget.getAvailableBytes(),
      },
      viewport: {
        width: viewport.width,
        height: viewport.height,
        pixelRatio: viewport.pixelRatio,
      },
    };

    this.history.push(snapshot);
    if (this.history.length > this.maxHistory) {
      this.history.shift();
    }

    return snapshot;
  }

  public getHistory(): readonly RuntimeSnapshot[] {
    return this.history;
  }

  public getAverageFps(): number {
    if (this.history.length === 0) return 0;
    const validDeltas = this.history
      .map((s) => s.lastDeltaSeconds)
      .filter((d) => d > 0);
    if (validDeltas.length === 0) return 0;

    const avgDelta =
      validDeltas.reduce((acc, val) => acc + val, 0) / validDeltas.length;
    return Math.round(1 / avgDelta);
  }

  public formatSummary(snapshot: RuntimeSnapshot): string {
    const usedKb = (snapshot.memory.usedBytes / 1024).toFixed(1);
    const maxMb = (snapshot.memory.maxBytes / (1024 * 1024)).toFixed(1);
    const pluginsList =
      snapshot.installedPlugins.length > 0
        ? snapshot.installedPlugins.map((p) => `${p.id}@${p.version}`).join(", ")
        : "ninguno";

    return [
      `[Inspector] Estado: ${snapshot.running ? "corriendo" : "detenido"}${
        snapshot.paused ? " (pausado)" : ""
      }`,
      `Escena activa: ${snapshot.activeSceneId ?? "ninguna"} | Tiempo: ${snapshot.elapsedSeconds.toFixed(2)}s`,
      `Memoria: ${usedKb} KB usados / ${maxMb} MB límite`,
      `Pantalla: ${snapshot.viewport.width}x${snapshot.viewport.height} (@${snapshot.viewport.pixelRatio}x)`,
      `Plugins: ${pluginsList}`,
    ].join("\n");
  }

  public clearHistory(): void {
    this.history.length = 0;
  }
}
