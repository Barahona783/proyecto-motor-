import { Camera } from "./camera";
import { DrawCommand, RenderLayer } from "./render-layer";

export interface RenderFrameContext {
  viewportWidth: number;
  viewportHeight: number;
  clearColor: string;
  camera: Camera;
}

export interface RenderBackend {
  beginFrame: (ctx: RenderFrameContext) => void;
  drawCommand: (command: DrawCommand, ctx: RenderFrameContext) => void;
  endFrame: (ctx: RenderFrameContext) => void;
}

export class RenderPipeline {
  public readonly camera: Camera;
  public clearColor = "#101216";

  private layers = new Map<string, RenderLayer>();
  private backend: RenderBackend | null = null;

  constructor(backend?: RenderBackend, camera: Camera = new Camera()) {
    this.backend = backend ?? null;
    this.camera = camera;
    this.createLayer("background", -10);
    this.createLayer("world", 0);
    this.createLayer("ui", 100);
  }

  public setBackend(backend: RenderBackend | null): void {
    this.backend = backend;
  }

  public createLayer(id: string, zIndex = 0, visible = true): RenderLayer {
    const layer = new RenderLayer(id, zIndex, visible);
    this.layers.set(id, layer);
    return layer;
  }

  public getLayer(id: string): RenderLayer | undefined {
    return this.layers.get(id);
  }

  public submit(layerId: string, command: DrawCommand): void {
    this.layers.get(layerId)?.submit(command);
  }

  public render(viewportWidth: number, viewportHeight: number): void {
    const ctx: RenderFrameContext = {
      viewportWidth,
      viewportHeight,
      clearColor: this.clearColor,
      camera: this.camera,
    };

    const sortedLayers = Array.from(this.layers.values())
      .filter((layer) => layer.visible)
      .sort((a, b) => a.zIndex - b.zIndex);

    if (this.backend) {
      this.backend.beginFrame(ctx);

      for (const layer of sortedLayers) {
        for (const cmd of layer.getCommands()) {
          const transformed = this.transformCommand(cmd, ctx);
          this.backend.drawCommand(transformed, ctx);
        }
      }

      this.backend.endFrame(ctx);
    }

    for (const layer of this.layers.values()) {
      layer.clearCommands();
    }
  }

  private transformCommand(
    cmd: DrawCommand,
    ctx: RenderFrameContext
  ): DrawCommand {
    const space = cmd.space ?? "world";
    if (space === "screen") {
      return cmd;
    }

    const cam = ctx.camera;

    if (cmd.type === "rect") {
      const topLeft = cam.worldToScreen(
        { x: cmd.x, y: cmd.y },
        ctx.viewportWidth,
        ctx.viewportHeight
      );
      return {
        ...cmd,
        x: topLeft.x,
        y: topLeft.y,
        width: cmd.width * cam.zoom,
        height: cmd.height * cam.zoom,
      };
    }

    if (cmd.type === "sprite") {
      const center = cam.worldToScreen(
        { x: cmd.x, y: cmd.y },
        ctx.viewportWidth,
        ctx.viewportHeight
      );
      return {
        ...cmd,
        x: center.x,
        y: center.y,
        width: cmd.width * cam.zoom,
        height: cmd.height * cam.zoom,
        rotation: (cmd.rotation ?? 0) + cam.rotation,
      };
    }

    if (cmd.type === "text") {
      const pos = cam.worldToScreen(
        { x: cmd.x, y: cmd.y },
        ctx.viewportWidth,
        ctx.viewportHeight
      );
      return {
        ...cmd,
        x: pos.x,
        y: pos.y,
      };
    }

    return cmd;
  }
}
