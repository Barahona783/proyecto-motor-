export interface RuntimeSnapshot {
  capturedAtMs: number;
  running: boolean;
  paused: boolean;
  elapsedSeconds: number;
  lastDeltaSeconds: number;
  activeSceneId: string | null;
  installedPlugins: Array<{ id: string; version: string }>;
  memory: {
    usedBytes: number;
    maxBytes: number;
    availableBytes: number;
  };
  viewport: {
    width: number;
    height: number;
    pixelRatio: number;
  };
}
