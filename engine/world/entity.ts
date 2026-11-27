export type EntityId = number;

export class Entity {
  public readonly id: EntityId;
  public name: string;
  public active: boolean;
  public readonly tags: Set<string>;

  constructor(id: EntityId, name = "", active = true) {
    this.id = id;
    this.name = name || `entity_${id}`;
    this.active = active;
    this.tags = new Set<string>();
  }

  public addTag(tag: string): void {
    this.tags.add(tag);
  }

  public removeTag(tag: string): void {
    this.tags.delete(tag);
  }

  public hasTag(tag: string): boolean {
    return this.tags.has(tag);
  }
}
