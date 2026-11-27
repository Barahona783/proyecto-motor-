import { ResourceDescriptor } from "../../engine/memory/resource-types";

export interface GameManifest {
  gameId: string;
  title: string;
  initialSceneId: string;
  assets: ResourceDescriptor[];
}

export const GAME_MANIFEST: GameManifest = {
  gameId: "base-game",
  title: "Proyecto Base del Motor",
  initialSceneId: "escena-inicial",
  assets: [],
};
