import { EventBus } from "../kernel/event-bus";

export type PlatformKind = "web" | "desktop" | "console" | "mobile" | "unknown";

export interface ViewportSize {
  width: number;
  height: number;
  pixelRatio: number;
}

export interface PlatformInfo {
  kind: PlatformKind;
  name: string;
  viewport: ViewportSize;
  focused: boolean;
}

export class PlatformHost {
  private readonly events: EventBus;
  private info: PlatformInfo;

  constructor(
    events: EventBus = new EventBus(),
    initialInfo: Partial<PlatformInfo> = {}
  ) {
    this.events = events;
    this.info = {
      kind: initialInfo.kind ?? "unknown",
      name: initialInfo.name ?? "generic-host",
      viewport: {
        width: initialInfo.viewport?.width ?? 1280,
        height: initialInfo.viewport?.height ?? 720,
        pixelRatio: initialInfo.viewport?.pixelRatio ?? 1,
      },
      focused: initialInfo.focused ?? true,
    };
  }

  public getInfo(): Readonly<PlatformInfo> {
    return this.info;
  }

  public getViewport(): Readonly<ViewportSize> {
    return this.info.viewport;
  }

  public setViewport(width: number, height: number, pixelRatio = 1): void {
    this.info = {
      ...this.info,
      viewport: {
        width: Math.max(1, Math.floor(width)),
        height: Math.max(1, Math.floor(height)),
        pixelRatio: Math.max(0.25, pixelRatio),
      },
    };
    this.events.emit("platform:resize", this.info.viewport);
  }

  public setFocused(focused: boolean): void {
    if (this.info.focused === focused) return;
    this.info = {
      ...this.info,
      focused,
    };
    this.events.emit("platform:focus", { focused });
  }

  public isFocused(): boolean {
    return this.info.focused;
  }
}
