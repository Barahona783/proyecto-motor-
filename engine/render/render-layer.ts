import { Vec2 } from "./camera";

export type DrawCommand =
  | {
      type: "rect";
      x: number;
      y: number;
      width: number;
      height: number;
      color: string;
      filled?: boolean;
      space?: "world" | "screen";
    }
  | {
      type: "sprite";
      textureId: string;
      x: number;
      y: number;
      width: number;
      height: number;
      rotation?: number;
      alpha?: number;
      space?: "world" | "screen";
    }
  | {
      type: "text";
      text: string;
      x: number;
      y: number;
      color: string;
      font?: string;
      space?: "world" | "screen";
    }
  | {
      type: "custom";
      draw: (context: unknown, origin: Vec2, zoom: number) => void;
      space?: "world" | "screen";
    };

export class RenderLayer {
  public readonly id: string;
  public zIndex: number;
  public visible: boolean;
  private commands: DrawCommand[] = [];

  constructor(id: string, zIndex = 0, visible = true) {
    this.id = id;
    this.zIndex = zIndex;
    this.visible = visible;
  }

  public submit(command: DrawCommand): void {
    if (!this.visible) return;
    this.commands.push(command);
  }

  public getCommands(): readonly DrawCommand[] {
    return this.commands;
  }

  public clearCommands(): void {
    this.commands.length = 0;
  }
}
