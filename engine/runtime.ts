import { Clock } from "./kernel/clock";
import { EventBus } from "./kernel/event-bus";
import { GameLoop, GameLoopConfig } from "./kernel/game-loop";
import { MemoryBudget } from "./memory/memory-budget";
import { ResourcePool } from "./memory/resource-pool";
import { AudioMixer } from "./platform/audio-channel";
import { InputMap } from "./platform/input-map";
import { PlatformHost, PlatformInfo } from "./platform/platform-host";
import { EnginePlugin } from "./plugins/plugin-contract";
import { PluginRegistry } from "./plugins/plugin-registry";
import { RenderPipeline } from "./render/render-pipeline";
import { Scene } from "./world/scene";

export interface RuntimeConfig {
  loop?: GameLoopConfig;
  maxMemoryBytes?: number;
  platform?: Partial<PlatformInfo>;
}

export class EngineRuntime {
  public readonly events: EventBus;
  public readonly clock: Clock;
  public readonly loop: GameLoop;
  public readonly resources: ResourcePool;
  public readonly input: InputMap;
  public readonly audio: AudioMixer;
  public readonly platform: PlatformHost;
  public readonly renderer: RenderPipeline;
  public readonly plugins: PluginRegistry;

  private activeScene: Scene | null = null;

  constructor(config: RuntimeConfig = {}) {
    this.events = new EventBus();
    this.clock = new Clock();
    this.resources = new ResourcePool(new MemoryBudget(config.maxMemoryBytes));
    this.input = new InputMap();
    this.audio = new AudioMixer();
    this.platform = new PlatformHost(this.events, config.platform);
    this.renderer = new RenderPipeline();
    this.plugins = new PluginRegistry();

    this.loop = new GameLoop(
      {
        onFixedUpdate: (fixedDelta) => {
          this.activeScene?.fixedUpdate(fixedDelta);
        },
        onUpdate: (delta) => {
          this.input.update();
          this.activeScene?.update(delta);
        },
        onRender: () => {
          const viewport = this.platform.getViewport();
          this.renderer.render(viewport.width, viewport.height);
        },
      },
      config.loop,
      this.clock,
      this.events
    );
  }

  public setScene(nextScene: Scene | null): void {
    if (this.activeScene) {
      const prevId = this.activeScene.id;
      this.activeScene.exit();
      this.events.emit("scene:exited", { sceneId: prevId });
    }

    this.activeScene = nextScene;

    if (this.activeScene) {
      this.activeScene.enter();
      this.events.emit("scene:entered", { sceneId: this.activeScene.id });
    }
  }

  public getScene(): Scene | null {
    return this.activeScene;
  }

  public usePlugin(plugin: EnginePlugin): void {
    this.plugins.install(plugin, this);
  }

  public removePlugin(pluginId: string): void {
    this.plugins.uninstall(pluginId, this);
  }

  public start(nowMs?: number): void {
    this.loop.start(nowMs);
  }

  public stop(): void {
    this.loop.stop();
  }

  public async shutdown(): Promise<void> {
    this.stop();
    this.setScene(null);
    this.plugins.uninstallAll(this);
    this.audio.stopAll();
    await this.resources.clearAll();
    this.events.clear();
  }
}
