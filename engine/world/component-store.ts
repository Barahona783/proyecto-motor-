import { EntityId } from "./entity";

export type ComponentTypeKey<TComponent> = string & { __type?: TComponent };

export class ComponentStore {
  private stores = new Map<string, Map<EntityId, unknown>>();

  public add<TComponent>(
    entityId: EntityId,
    componentKey: string,
    component: TComponent
  ): void {
    let bucket = this.stores.get(componentKey);
    if (!bucket) {
      bucket = new Map<EntityId, unknown>();
      this.stores.set(componentKey, bucket);
    }
    bucket.set(entityId, component);
  }

  public get<TComponent>(
    entityId: EntityId,
    componentKey: string
  ): TComponent | undefined {
    const bucket = this.stores.get(componentKey);
    if (!bucket) return undefined;
    return bucket.get(entityId) as TComponent | undefined;
  }

  public has(entityId: EntityId, componentKey: string): boolean {
    return this.stores.get(componentKey)?.has(entityId) ?? false;
  }

  public remove(entityId: EntityId, componentKey: string): void {
    const bucket = this.stores.get(componentKey);
    if (!bucket) return;
    bucket.delete(entityId);
    if (bucket.size === 0) {
      this.stores.delete(componentKey);
    }
  }

  public removeAllForEntity(entityId: EntityId): void {
    for (const [key, bucket] of this.stores.entries()) {
      bucket.delete(entityId);
      if (bucket.size === 0) {
        this.stores.delete(key);
      }
    }
  }

  public query(requiredKeys: string[]): EntityId[] {
    if (requiredKeys.length === 0) return [];

    const buckets = requiredKeys.map((k) => this.stores.get(k));
    if (buckets.some((b) => !b || b.size === 0)) {
      return [];
    }

    // Parte desde el conjunto más pequeño para iterar menos
    const sorted = [...buckets].sort((a, b) => a!.size - b!.size) as Map<
      EntityId,
      unknown
    >[];
    const smallest = sorted[0];
    const others = sorted.slice(1);

    const matches: EntityId[] = [];
    for (const entityId of smallest.keys()) {
      if (others.every((other) => other.has(entityId))) {
        matches.push(entityId);
      }
    }
    return matches;
  }

  public clear(): void {
    this.stores.clear();
  }
}
