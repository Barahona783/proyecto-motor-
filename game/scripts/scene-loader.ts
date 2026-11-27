import { ResourcePool } from "../../engine/memory/resource-pool";
import { SceneBlueprint } from "../../studio/world-builder/world-blueprint";
import { Scene } from "../../engine/world/scene";

export class SceneLoader {
  private readonly resources: ResourcePool;

  constructor(resources: ResourcePool) {
    this.resources = resources;
  }

  public async loadBlueprint(blueprint: SceneBlueprint): Promise<Scene> {
    for (const asset of blueprint.requiredAssets) {
      await this.resources.acquire({
        ...asset,
        scope: blueprint.sceneId,
      });
    }

    const scene = new Scene(blueprint.sceneId);

    for (const placed of blueprint.entities) {
      const entity = scene.createEntity(placed.name);
      for (const tag of placed.tags) {
        entity.addTag(tag);
      }

      for (const [componentKey, componentData] of Object.entries(
        placed.components
      )) {
        scene.components.add(
          entity.id,
          componentKey,
          structuredClone(componentData)
        );
      }
    }

    return scene;
  }
}
