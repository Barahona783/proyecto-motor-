export class Clock {
  private lastTimestamp: number | null = null;
  private elapsedSeconds = 0;
  private deltaSeconds = 0;
  private timeScale = 1;
  private paused = false;

  public start(nowMs: number): void {
    this.lastTimestamp = nowMs;
    this.deltaSeconds = 0;
  }

  public tick(nowMs: number): number {
    if (this.lastTimestamp === null) {
      this.lastTimestamp = nowMs;
      this.deltaSeconds = 0;
      return 0;
    }

    const rawDelta = Math.max(0, (nowMs - this.lastTimestamp) / 1000);
    this.lastTimestamp = nowMs;

    // Limita saltos grandes (por ejemplo, si el usuario cambia de pestaña o ventana)
    const clampedDelta = Math.min(rawDelta, 0.1);

    if (this.paused) {
      this.deltaSeconds = 0;
      return 0;
    }

    this.deltaSeconds = clampedDelta * this.timeScale;
    this.elapsedSeconds += this.deltaSeconds;
    return this.deltaSeconds;
  }

  public getDelta(): number {
    return this.deltaSeconds;
  }

  public getElapsed(): number {
    return this.elapsedSeconds;
  }

  public setTimeScale(scale: number): void {
    this.timeScale = Math.max(0, scale);
  }

  public getTimeScale(): number {
    return this.timeScale;
  }

  public setPaused(paused: boolean): void {
    this.paused = paused;
  }

  public isPaused(): boolean {
    return this.paused;
  }
}
