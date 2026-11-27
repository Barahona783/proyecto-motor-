import { EngineRuntime, RuntimeConfig } from "../../engine/runtime";
import { SceneBlueprint } from "../../studio/world-builder/world-blueprint";
import { GAME_MANIFEST, GameManifest } from "../data/manifest";
import { SceneLoader } from "./scene-loader";

export interface GameBootstrapOptions {
  manifest?: GameManifest;
  runtimeConfig?: RuntimeConfig;
  initialBlueprint: SceneBlueprint;
}

export async function createGameSession(options: GameBootstrapOptions): Promise<{
  runtime: EngineRuntime;
  sceneLoader: SceneLoader;
}> {
  const manifest = options.manifest ?? GAME_MANIFEST;
  const runtime = new EngineRuntime(options.runtimeConfig);

  for (const asset of manifest.assets) {
    runtime.resources.registerDescriptor(asset);
  }

  const sceneLoader = new SceneLoader(runtime.resources);
  const initialScene = await sceneLoader.loadBlueprint(options.initialBlueprint);
  runtime.setScene(initialScene);

  return {
    runtime,
    sceneLoader,
  };
}
