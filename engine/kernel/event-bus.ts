export type EventHandler<TPayload = unknown> = (payload: TPayload) => void;

export class EventBus {
  private listeners = new Map<string, Set<EventHandler<any>>>();

  public on<TPayload = unknown>(
    eventName: string,
    handler: EventHandler<TPayload>
  ): () => void {
    let bucket = this.listeners.get(eventName);
    if (!bucket) {
      bucket = new Set();
      this.listeners.set(eventName, bucket);
    }
    bucket.add(handler);

    // Devuelve función de limpieza para evitar fugas de memoria al descargar escenas/sistemas
    return () => {
      this.off(eventName, handler);
    };
  }

  public off<TPayload = unknown>(
    eventName: string,
    handler: EventHandler<TPayload>
  ): void {
    const bucket = this.listeners.get(eventName);
    if (!bucket) return;
    bucket.delete(handler);
    if (bucket.size === 0) {
      this.listeners.delete(eventName);
    }
  }

  public emit<TPayload = unknown>(eventName: string, payload?: TPayload): void {
    const bucket = this.listeners.get(eventName);
    if (!bucket) return;

    // Copia para evitar problemas si un oyente se desuscribe durante la emisión
    for (const handler of Array.from(bucket)) {
      handler(payload);
    }
  }

  public clear(): void {
    this.listeners.clear();
  }
}
