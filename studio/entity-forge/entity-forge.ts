import { EntityArchetype, ForgedEntityInstance } from "./entity-archetype";

export class EntityForge {
  private archetypes = new Map<string, EntityArchetype>();

  public defineArchetype(archetype: EntityArchetype): void {
    this.archetypes.set(archetype.archetypeId, {
      ...archetype,
      tags: [...archetype.tags],
      defaultComponents: structuredClone(archetype.defaultComponents),
    });
  }

  public getArchetype(archetypeId: string): EntityArchetype | undefined {
    const found = this.archetypes.get(archetypeId);
    if (!found) return undefined;
    return {
      ...found,
      tags: [...found.tags],
      defaultComponents: structuredClone(found.defaultComponents),
    };
  }

  public removeArchetype(archetypeId: string): void {
    this.archetypes.delete(archetypeId);
  }

  public listArchetypes(): EntityArchetype[] {
    return Array.from(this.archetypes.values()).map((arch) => ({
      ...arch,
      tags: [...arch.tags],
      defaultComponents: structuredClone(arch.defaultComponents),
    }));
  }

  public forgeInstance(
    archetypeId: string,
    uid: string,
    options?: {
      name?: string;
      extraTags?: string[];
      componentOverrides?: Record<string, Record<string, unknown>>;
    }
  ): ForgedEntityInstance {
    const base = this.archetypes.get(archetypeId);
    if (!base) {
      throw new Error(`No existe el arquetipo de entidad "${archetypeId}".`);
    }

    const mergedComponents = structuredClone(base.defaultComponents);

    if (options?.componentOverrides) {
      for (const [compKey, patch] of Object.entries(
        options.componentOverrides
      )) {
        mergedComponents[compKey] = {
          ...(mergedComponents[compKey] ?? {}),
          ...structuredClone(patch),
        };
      }
    }

    const mergedTags = Array.from(
      new Set([...base.tags, ...(options?.extraTags ?? [])])
    );

    return {
      uid,
      archetypeId: base.archetypeId,
      name: options?.name ?? base.displayName,
      tags: mergedTags,
      components: mergedComponents,
    };
  }

  public exportCatalogJson(pretty = true): string {
    const catalog = this.listArchetypes();
    return JSON.stringify({ version: 1, archetypes: catalog }, null, pretty ? 2 : 0);
  }
}
