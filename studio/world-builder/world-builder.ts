import {
  PlacedEntityBlueprint,
  SceneBlueprint,
  WorldZoneBlueprint,
} from "./world-blueprint";

export class WorldBuilder {
  private blueprint: SceneBlueprint;

  constructor(sceneId: string) {
    this.blueprint = {
      sceneId,
      version: 1,
      requiredAssets: [],
      zones: [],
      entities: [],
    };
  }

  public addRequiredAsset(asset: {
    id: string;
    kind: string;
    source: string;
    estimatedBytes?: number;
  }): void {
    const exists = this.blueprint.requiredAssets.some((a) => a.id === asset.id);
    if (exists) return;
    this.blueprint.requiredAssets.push({ ...asset });
  }

  public addZone(zone: WorldZoneBlueprint): void {
    const exists = this.blueprint.zones.some((z) => z.id === zone.id);
    if (exists) {
      throw new Error(`Ya existe una zona con el id "${zone.id}" en esta escena.`);
    }
    this.blueprint.zones.push({
      ...zone,
      metadata: zone.metadata ? { ...zone.metadata } : undefined,
    });
  }

  public placeEntity(entity: PlacedEntityBlueprint): void {
    const exists = this.blueprint.entities.some((e) => e.uid === entity.uid);
    if (exists) {
      throw new Error(`Ya existe una entidad con uid "${entity.uid}" en esta escena.`);
    }
    this.blueprint.entities.push({
      uid: entity.uid,
      name: entity.name,
      tags: [...entity.tags],
      components: structuredClone(entity.components),
    });
  }

  public removeEntity(uid: string): void {
    this.blueprint.entities = this.blueprint.entities.filter(
      (e) => e.uid !== uid
    );
  }

  public getBlueprint(): Readonly<SceneBlueprint> {
    return structuredClone(this.blueprint);
  }

  public exportToJson(pretty = true): string {
    const cleanOutput: SceneBlueprint = {
      ...structuredClone(this.blueprint),
      version: this.blueprint.version,
    };
    return JSON.stringify(cleanOutput, null, pretty ? 2 : 0);
  }
}
