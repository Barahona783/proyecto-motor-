import type { EngineRuntime } from "../runtime";

export interface EnginePlugin {
  readonly id: string;
  readonly version: string;
  readonly requires?: string[];
  install: (runtime: EngineRuntime) => void;
  uninstall?: (runtime: EngineRuntime) => void;
}
