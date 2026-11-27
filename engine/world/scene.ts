import { ComponentStore } from "./component-store";
import { Entity, EntityId } from "./entity";
import { WorldSystem } from "./system";

export class Scene {
  public readonly id: string;
  public readonly components: ComponentStore;

  private nextEntityId: EntityId = 1;
  private entities = new Map<EntityId, Entity>();
  private systems: WorldSystem[] = [];
  private active = false;

  constructor(id: string) {
    this.id = id;
    this.components = new ComponentStore();
  }

  public createEntity(name = ""): Entity {
    const id = this.nextEntityId++;
    const entity = new Entity(id, name, true);
    this.entities.set(id, entity);
    return entity;
  }

  public getEntity(id: EntityId): Entity | undefined {
    return this.entities.get(id);
  }

  public getEntities(): Entity[] {
    return Array.from(this.entities.values());
  }

  public destroyEntity(id: EntityId): void {
    if (!this.entities.has(id)) return;
    this.components.removeAllForEntity(id);
    this.entities.delete(id);
  }

  public addSystem(system: WorldSystem): void {
    this.systems.push(system);
    this.systems.sort((a, b) => (a.priority ?? 0) - (b.priority ?? 0));
    if (this.active) {
      system.onInit?.(this);
    }
  }

  public removeSystem(systemId: string): void {
    const index = this.systems.findIndex((s) => s.id === systemId);
    if (index === -1) return;
    const [removed] = this.systems.splice(index, 1);
    removed.onDestroy?.(this);
  }

  public enter(): void {
    if (this.active) return;
    this.active = true;
    for (const system of this.systems) {
      system.onInit?.(this);
    }
  }

  public exit(): void {
    if (!this.active) return;
    this.active = false;
    for (let i = this.systems.length - 1; i >= 0; i--) {
      this.systems[i].onDestroy?.(this);
    }
  }

  public fixedUpdate(fixedDeltaSeconds: number): void {
    if (!this.active) return;
    for (const system of this.systems) {
      system.onFixedUpdate?.(this, fixedDeltaSeconds);
    }
  }

  public update(deltaSeconds: number): void {
    if (!this.active) return;
    for (const system of this.systems) {
      system.onUpdate?.(this, deltaSeconds);
    }
  }

  public clear(): void {
    this.exit();
    this.entities.clear();
    this.components.clear();
    this.systems = [];
    this.nextEntityId = 1;
  }

  public isActive(): boolean {
    return this.active;
  }
}
