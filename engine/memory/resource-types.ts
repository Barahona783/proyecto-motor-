export type ResourceState = "unloaded" | "loading" | "ready" | "error";

export interface ResourceDescriptor {
  id: string;
  kind: string;
  source: string;
  estimatedBytes?: number;
  scope?: string;
}

export interface ResourceRecord<TData = unknown> {
  descriptor: ResourceDescriptor;
  state: ResourceState;
  data: TData | null;
  byteSize: number;
  refCount: number;
  lastUsedAtMs: number;
  error?: string;
}

export interface ResourceLoader<TData = unknown> {
  kind: string;
  load: (descriptor: ResourceDescriptor) => Promise<{
    data: TData;
    byteSize?: number;
  }>;
  dispose?: (data: TData) => void | Promise<void>;
}
