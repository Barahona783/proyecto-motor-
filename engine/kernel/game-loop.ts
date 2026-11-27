import { Clock } from "./clock";
import { EventBus } from "./event-bus";

export interface LoopCallbacks {
  onFixedUpdate?: (fixedDeltaSeconds: number) => void;
  onUpdate?: (deltaSeconds: number) => void;
  onRender?: (deltaSeconds: number, elapsedSeconds: number) => void;
}

export interface GameLoopConfig {
  fixedStepSeconds?: number;
  maxSubSteps?: number;
}

export class GameLoop {
  public readonly clock: Clock;
  public readonly events: EventBus;

  private readonly fixedStepSeconds: number;
  private readonly maxSubSteps: number;
  private callbacks: LoopCallbacks;

  private running = false;
  private accumulator = 0;
  private frameHandle: number | null = null;
  private scheduleFrame: (cb: (nowMs: number) => void) => number;
  private cancelFrame: (id: number) => void;

  constructor(
    callbacks: LoopCallbacks = {},
    config: GameLoopConfig = {},
    clock: Clock = new Clock(),
    events: EventBus = new EventBus()
  ) {
    this.callbacks = callbacks;
    this.fixedStepSeconds = config.fixedStepSeconds ?? 1 / 60;
    this.maxSubSteps = config.maxSubSteps ?? 5;
    this.clock = clock;
    this.events = events;

    // Adaptador seguro para entorno navegador o entorno sin requestAnimationFrame
    const hasRaf = typeof globalThis.requestAnimationFrame === "function";
    this.scheduleFrame = hasRaf
      ? (cb) => globalThis.requestAnimationFrame(cb)
      : (cb) =>
          globalThis.setTimeout(() => cb(Date.now()), 16) as unknown as number;

    this.cancelFrame = hasRaf
      ? (id) => globalThis.cancelAnimationFrame(id)
      : (id) => globalThis.clearTimeout(id as unknown as number);
  }

  public setCallbacks(callbacks: LoopCallbacks): void {
    this.callbacks = callbacks;
  }

  public start(nowMs: number = Date.now()): void {
    if (this.running) return;
    this.running = true;
    this.accumulator = 0;
    this.clock.start(nowMs);
    this.events.emit("kernel:started", { timestampMs: nowMs });

    const step = (frameNowMs: number) => {
      if (!this.running) return;
      this.tick(frameNowMs);
      this.frameHandle = this.scheduleFrame(step);
    };

    this.frameHandle = this.scheduleFrame(step);
  }

  public stop(): void {
    if (!this.running) return;
    this.running = false;
    if (this.frameHandle !== null) {
      this.cancelFrame(this.frameHandle);
      this.frameHandle = null;
    }
    this.events.emit("kernel:stopped", {
      elapsedSeconds: this.clock.getElapsed(),
    });
  }

  public tick(nowMs: number): void {
    const delta = this.clock.tick(nowMs);

    if (this.callbacks.onFixedUpdate && !this.clock.isPaused()) {
      this.accumulator += delta;
      let steps = 0;
      while (this.accumulator >= this.fixedStepSeconds && steps < this.maxSubSteps) {
        this.callbacks.onFixedUpdate(this.fixedStepSeconds);
        this.accumulator -= this.fixedStepSeconds;
        steps++;
      }
    }

    if (this.callbacks.onUpdate) {
      this.callbacks.onUpdate(delta);
    }

    if (this.callbacks.onRender) {
      this.callbacks.onRender(delta, this.clock.getElapsed());
    }

    this.events.emit("kernel:frame", {
      delta,
      elapsed: this.clock.getElapsed(),
    });
  }

  public isRunning(): boolean {
    return this.running;
  }
}
