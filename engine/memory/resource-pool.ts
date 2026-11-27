import { MemoryBudget } from "./memory-budget";
import {
  ResourceDescriptor,
  ResourceLoader,
  ResourceRecord,
} from "./resource-types";

export class ResourcePool {
  public readonly budget: MemoryBudget;

  private loaders = new Map<string, ResourceLoader<any>>();
  private records = new Map<string, ResourceRecord<any>>();
  private inflight = new Map<string, Promise<unknown>>();

  constructor(budget: MemoryBudget = new MemoryBudget()) {
    this.budget = budget;
  }

  public registerLoader<TData>(loader: ResourceLoader<TData>): void {
    this.loaders.set(loader.kind, loader);
  }

  public registerDescriptor(descriptor: ResourceDescriptor): void {
    if (this.records.has(descriptor.id)) return;

    this.records.set(descriptor.id, {
      descriptor,
      state: "unloaded",
      data: null,
      byteSize: descriptor.estimatedBytes ?? 0,
      refCount: 0,
      lastUsedAtMs: 0,
    });
  }

  public async acquire<TData = unknown>(
    descriptorOrId: ResourceDescriptor | string
  ): Promise<TData> {
    const descriptor =
      typeof descriptorOrId === "string"
        ? this.records.get(descriptorOrId)?.descriptor
        : descriptorOrId;

    if (!descriptor) {
      throw new Error(`Recurso no registrado: ${String(descriptorOrId)}`);
    }

    this.registerDescriptor(descriptor);
    const record = this.records.get(descriptor.id)!;

    if (record.state === "ready" && record.data !== null) {
      record.refCount += 1;
      record.lastUsedAtMs = Date.now();
      return record.data as TData;
    }

    const existingPromise = this.inflight.get(descriptor.id);
    if (existingPromise) {
      await existingPromise;
      record.refCount += 1;
      record.lastUsedAtMs = Date.now();
      return record.data as TData;
    }

    const loader = this.loaders.get(descriptor.kind);
    if (!loader) {
      record.state = "error";
      record.error = `No hay cargador registrado para el tipo "${descriptor.kind}"`;
      throw new Error(record.error);
    }

    record.state = "loading";

    const loadTask = (async () => {
      try {
        const result = await loader.load(descriptor);
        const finalBytes = result.byteSize ?? descriptor.estimatedBytes ?? 0;

        record.data = result.data;
        record.byteSize = finalBytes;
        record.state = "ready";
        record.error = undefined;
        record.refCount += 1;
        record.lastUsedAtMs = Date.now();

        this.budget.allocate(finalBytes);
        return result.data;
      } catch (err) {
        record.state = "error";
        record.error = err instanceof Error ? err.message : String(err);
        throw err;
      } finally {
        this.inflight.delete(descriptor.id);
      }
    })();

    this.inflight.set(descriptor.id, loadTask);
    return (await loadTask) as TData;
  }

  public get<TData = unknown>(id: string): TData | null {
    const record = this.records.get(id);
    if (!record || record.state !== "ready") return null;
    record.lastUsedAtMs = Date.now();
    return record.data as TData;
  }

  public async release(id: string): Promise<void> {
    const record = this.records.get(id);
    if (!record) return;

    record.refCount = Math.max(0, record.refCount - 1);
    if (record.refCount === 0 && record.state === "ready") {
      await this.unload(id);
    }
  }

  public async unload(id: string): Promise<void> {
    const record = this.records.get(id);
    if (!record || record.state === "unloaded") return;

    const loader = this.loaders.get(record.descriptor.kind);
    if (loader?.dispose && record.data !== null) {
      await loader.dispose(record.data);
    }

    this.budget.release(record.byteSize);
    record.data = null;
    record.byteSize = record.descriptor.estimatedBytes ?? 0;
    record.state = "unloaded";
    record.refCount = 0;
  }

  public async unloadScope(scope: string): Promise<void> {
    const idsToUnload: string[] = [];
    for (const [id, record] of this.records.entries()) {
      if (record.descriptor.scope === scope && record.state === "ready") {
        idsToUnload.push(id);
      }
    }

    for (const id of idsToUnload) {
      await this.unload(id);
    }
  }

  public async clearAll(): Promise<void> {
    for (const id of Array.from(this.records.keys())) {
      await this.unload(id);
    }
    this.records.clear();
    this.budget.reset();
  }
}
