export class EventBus {
  constructor() {
    this.map = {};
  }
  on(eventName, handler) {
    if (!this.map[eventName]) this.map[eventName] = [];
    this.map[eventName].push(handler);
  }
  emit(eventName, payload) {
    const list = this.map[eventName] || [];
    for (let i = 0; i < list.length; i++) list[i](payload);
  }
}

export class EntityStore {
  constructor(initialItems) {
    this.items = initialItems || [];
  }
  get(id) {
    return this.items.find((item) => item.id === id) || null;
  }
  add(entity) {
    this.items.push(entity);
    return entity;
  }
  remove(id) {
    this.items = this.items.filter((item) => item.id !== id);
  }
}

export class EngineKernel {
  constructor(store) {
    this.store = store || new EntityStore();
    this.bus = new EventBus();
    this.running = false;
    this.time = 0;
    this.ticks = 0;
  }
  step(dt) {
    if (!this.running) return;
    this.time += dt;
    this.ticks++;
    this.bus.emit("kernel:step", { dt, time: this.time, ticks: this.ticks });
  }
}

export function projectToScreen(x, y, z, cam) {
  const cosY = Math.cos(cam.yaw);
  const sinY = Math.sin(cam.yaw);
  const rx = x * cosY - y * sinY;
  const ry = x * sinY + y * cosY;
  return {
    sx: cam.cx + rx * cam.zoom,
    sy: cam.cy + (ry * cam.pitch - z) * cam.zoom,
    depth: ry,
  };
}
