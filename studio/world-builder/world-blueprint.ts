export interface PlacedEntityBlueprint {
  uid: string;
  name: string;
  tags: string[];
  components: Record<string, Record<string, unknown>>;
}

export interface WorldZoneBlueprint {
  id: string;
  label: string;
  x: number;
  y: number;
  width: number;
  height: number;
  metadata?: Record<string, unknown>;
}

export interface SceneBlueprint {
  sceneId: string;
  version: number;
  requiredAssets: Array<{
    id: string;
    kind: string;
    source: string;
    estimatedBytes?: number;
  }>;
  zones: WorldZoneBlueprint[];
  entities: PlacedEntityBlueprint[];
}
