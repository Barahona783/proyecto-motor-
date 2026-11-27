export class MemoryBudget {
  private maxBytes: number;
  private usedBytes = 0;

  constructor(maxBytes: number = 256 * 1024 * 1024) {
    // Por defecto 256 MB de presupuesto base; ajustable según dispositivo
    this.maxBytes = Math.max(0, maxBytes);
  }

  public getMaxBytes(): number {
    return this.maxBytes;
  }

  public setMaxBytes(bytes: number): void {
    this.maxBytes = Math.max(0, bytes);
  }

  public getUsedBytes(): number {
    return this.usedBytes;
  }

  public getAvailableBytes(): number {
    return Math.max(0, this.maxBytes - this.usedBytes);
  }

  public canAllocate(bytes: number): boolean {
    if (this.maxBytes === 0) return true;
    return this.usedBytes + Math.max(0, bytes) <= this.maxBytes;
  }

  public allocate(bytes: number): void {
    this.usedBytes += Math.max(0, bytes);
  }

  public release(bytes: number): void {
    this.usedBytes = Math.max(0, this.usedBytes - Math.max(0, bytes));
  }

  public reset(): void {
    this.usedBytes = 0;
  }
}
