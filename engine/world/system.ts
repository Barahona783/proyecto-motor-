import type { Scene } from "./scene";

export interface WorldSystem {
  readonly id: string;
  readonly priority?: number;
  onInit?: (scene: Scene) => void;
  onFixedUpdate?: (scene: Scene, fixedDeltaSeconds: number) => void;
  onUpdate?: (scene: Scene, deltaSeconds: number) => void;
  onDestroy?: (scene: Scene) => void;
}
