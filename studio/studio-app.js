import { EngineKernel, EntityStore, projectToScreen } from "../engine/core-runtime.js";
import { renderScene3D } from "./viewport-3d.js";
import { renderGraphCanvas, renderNodeList } from "./graph-view.js";
import { renderCoreOutput, renderDetailsPanel, renderOutlinerList } from "./inspector-view.js";

const SPECS = {
  actor: { prefix: "BP_Actor", color: "#38bdf8", w: 32, d: 32, h: 54, ctrl: true, speed: 150 },
  cube: { prefix: "SM_Cube", color: "#64748b", w: 64, d: 64, h: 46, ctrl: false, speed: 0 },
  ramp: { prefix: "SM_Ramp", color: "#71717a", w: 84, d: 66, h: 50, ctrl: false, speed: 0 },
  trigger: { prefix: "BP_Trig", color: "#eab308", w: 54, d: 54, h: 24, ctrl: false, speed: 0 },
};

class StudioApp {
  constructor() {
    const store = new EntityStore([
      { id: "BP_Player", kind: "actor", x: 0, y: 0, z: 0, w: 32, d: 32, h: 54, color: "#38bdf8", ctrl: true, speed: 150 },
      { id: "SM_Cube_01", kind: "cube", x: 85, y: -35, z: 0, w: 66, d: 66, h: 48, color: "#64748b", ctrl: false, speed: 0 },
      { id: "SM_Ramp_01", kind: "ramp", x: 10, y: -115, z: 0, w: 86, d: 66, h: 50, color: "#71717a", ctrl: false, speed: 0 },
      { id: "BP_Trigger_01", kind: "trigger", x: -80, y: -60, z: 0, w: 54, d: 54, h: 24, color: "#eab308", ctrl: false, speed: 0, fired: false },
    ]);

    this.kernel = new EngineKernel(store);
    this.cam = { cx: 340, cy: 225, yaw: 0.78, pitch: 0.55, zoom: 1.0 };
    this.view = "outliner";
    this.outMode = "rt";
    this.toolMode = "move";
    this.spawnKind = "cube";
    this.selectedId = "BP_Player";
    this.actionTargetId = "BP_Player";
    this.selectedNodeId = "node_1";

    this.keys = { up: false, down: false, left: false, right: false, jump: false };
    this.vz = 0;
    this.counter = 1;
    this.nodeCounter = 1;
    this.lastMs = 0;
    this.raf = null;
    this.dragging = false;
    this.lastPointer = { x: 0, y: 0 };

    this.nodes = [
      { id: "node_1", label: "Node_1", trigger: "trigger", action: "color" },
      { id: "node_2", label: "Node_2", trigger: "interact", action: "jump" },
    ];
    this.logs = ["[EngineKernel] Módulos conectados."];

    this.bindBus();
    this.bindUI();
    this.bindCanvas();
    this.bindKeyboard();
    this.renderAll();
  }

  bindBus() {
    this.kernel.bus.on("trigger:enter", (z) => {
      this.log("trigger:enter -> " + z.id);
      this.runNodes("trigger");
    });
    this.kernel.bus.on("player:interact", () => {
      this.log("player:interact (E)");
      this.runNodes("interact");
    });
  }

  log(msg) {
    this.logs.unshift("[" + this.kernel.time.toFixed(1) + "s] " + msg);
    if (this.logs.length > 16) this.logs.pop();
    const el = document.getElementById("event-log");
    if (el) el.textContent = this.logs.join("\n");
  }

  createEntity(kind, x, y, focusNew) {
    const s = SPECS[kind] || SPECS.cube;
    const id = s.prefix + "_" + (++this.counter);
    this.kernel.store.add({
      id, kind,
      x: Math.max(-180, Math.min(180, Math.round(x))),
      y: Math.max(-180, Math.min(180, Math.round(y))),
      z: 0, w: s.w, d: s.d, h: s.h,
      color: s.color, ctrl: s.ctrl, speed: s.speed, fired: false,
    });
    this.selectedId = id;
    if (focusNew) this.actionTargetId = id;
    this.log("Creado [" + kind + "]: " + id);
    this.renderAll();
  }

  runNodes(trigFilter) {
    for (let i = 0; i < this.nodes.length; i++) {
      const n = this.nodes[i];
      if (!trigFilter || n.trigger === trigFilter) this.executeAction(n.action, n.id);
    }
    renderGraphCanvas(document.getElementById("bp-canvas"), this.nodes, this.selectedNodeId);
  }

  executeAction(action, nodeId) {
    const target = this.kernel.store.get(this.actionTargetId) || this.kernel.store.get(this.selectedId) || this.kernel.store.items[0];
    if (!target) return;
    if (action === "color") {
      const palette = ["#38bdf8", "#10b981", "#f59e0b", "#ec4899", "#a855f7"];
      target.color = palette[this.kernel.ticks % palette.length];
      this.log("[" + nodeId + "] color -> " + target.id);
    } else if (action === "jump") {
      this.vz = 185;
      if (target.z <= 0) target.z = 2;
      this.log("[" + nodeId + "] impulso Z -> " + target.id);
    } else if (action === "spawn") {
      this.createEntity(this.spawnKind, target.x + 28, target.y + 28, false);
      this.log("[" + nodeId + "] spawn " + this.spawnKind);
    }
    this.draw3D();
  }

  setTool(mode) {
    this.toolMode = mode;
    document.getElementById("btn-mode-move")?.classList.toggle("active-tool", mode === "move");
    document.getElementById("btn-mode-place")?.classList.toggle("active-tool", mode === "place");
    document.getElementById("btn-mode-orbit")?.classList.toggle("active-tool", mode === "orbit");
    this.log("Modo 3D: " + mode.toUpperCase());
  }

  bindUI() {
    const on = (id, ev, fn) => {
      const el = document.getElementById(id);
      if (el) el.addEventListener(ev, fn);
    };

    on("btn-play", "click", () => {
      if (this.kernel.running) return;
      this.kernel.running = true;
      document.getElementById("engine-led")?.classList.add("running");
      this.log("Kernel Loop iniciado");
      this.lastMs = performance.now();
      const loop = (now) => {
        if (!this.kernel.running) return;
        const dt = Math.min(0.05, (now - this.lastMs) / 1000);
        this.lastMs = now;
        this.kernel.step(dt);
        this.updateSim(dt);
        this.draw3D();
        this.updateBadge();
        if (this.view === "output" && this.outMode === "rt") this.drawOutput();
        this.raf = requestAnimationFrame(loop);
      };
      this.raf = requestAnimationFrame(loop);
    });

    on("btn-stop", "click", () => {
      this.kernel.running = false;
      document.getElementById("engine-led")?.classList.remove("running");
      if (this.raf) cancelAnimationFrame(this.raf);
      this.log("Kernel detenido en tick " + this.kernel.ticks);
      this.updateBadge();
      this.drawOutput();
    });

    on("btn-key-pad", "click", () => {
      const sink = document.getElementById("mobile-key-sink");
      if (sink) { sink.focus(); this.log("Teclado enfocado (w/a/s/d/e/espacio)"); }
    });

    on("sel-spawn-kind", "change", (e) => { this.spawnKind = e.target.value; });
    on("sel-action-target", "change", (e) => {
      this.actionTargetId = e.target.value;
      this.selectedId = e.target.value;
      this.renderAll();
    });

    on("btn-spawn-chosen", "click", () => {
      const base = this.kernel.store.get(this.actionTargetId) || this.kernel.store.items[0];
      this.createEntity(this.spawnKind, (base ? base.x : 0) + 25, (base ? base.y : 0) + 25, false);
    });

    on("btn-mode-move", "click", () => this.setTool("move"));
    on("btn-mode-place", "click", () => this.setTool("place"));
    on("btn-mode-orbit", "click", () => this.setTool("orbit"));
    on("btn-zoom-in", "click", () => { this.cam.zoom = Math.min(1.8, Number((this.cam.zoom + 0.15).toFixed(2))); this.draw3D(); });
    on("btn-zoom-out", "click", () => { this.cam.zoom = Math.max(0.6, Number((this.cam.zoom - 0.15).toFixed(2))); this.draw3D(); });
    on("btn-reset-cam", "click", () => { this.cam.yaw = 0.78; this.cam.pitch = 0.55; this.cam.zoom = 1.0; this.draw3D(); });

    on("btn-del", "click", () => {
      if (!this.selectedId) return;
      this.kernel.store.remove(this.selectedId);
      this.selectedId = this.kernel.store.items[0] ? this.kernel.store.items[0].id : null;
      if (!this.kernel.store.get(this.actionTargetId)) this.actionTargetId = this.selectedId;
      this.renderAll();
    });

    on("btn-add-node", "click", () => {
      const id = "node_" + (++this.nodeCounter);
      this.nodes.push({ id, label: "Node_" + this.nodeCounter, trigger: "interact", action: "color" });
      this.selectedNodeId = id;
      this.log("Nodo creado: " + id);
      this.drawNodes();
    });

    on("btn-trigger-bp", "click", () => this.runNodes(null));
    on("btn-mode-rt", "click", () => { this.outMode = "rt"; this.drawOutput(); });
    on("btn-mode-json", "click", () => { this.outMode = "json"; this.drawOutput(); });

    document.querySelectorAll(".main-tab").forEach((tab) => {
      tab.addEventListener("click", () => {
        this.view = tab.getAttribute("data-view");
        document.querySelectorAll(".main-tab").forEach((t) => t.classList.toggle("active", t === tab));
        document.querySelectorAll(".tab-view").forEach((v) => v.classList.toggle("active", v.id === "view-" + this.view));
        if (this.view === "blueprint") this.drawNodes();
        if (this.view === "output") this.drawOutput();
      });
    });
  }

  bindKeyboard() {
    const mapKey = (k, down) => {
      const key = (k || "").toLowerCase();
      if (key === "w" || key === "arrowup") this.keys.up = down;
      if (key === "s" || key === "arrowdown") this.keys.down = down;
      if (key === "a" || key === "arrowleft") this.keys.left = down;
      if (key === "d" || key === "arrowright") this.keys.right = down;
      if (key === " ") this.keys.jump = down;
      if (down && key === "e") this.kernel.bus.emit("player:interact");
    };
    window.addEventListener("keydown", (e) => mapKey(e.key, true));
    window.addEventListener("keyup", (e) => mapKey(e.key, false));

    const sink = document.getElementById("mobile-key-sink");
    if (sink) {
      sink.addEventListener("input", (e) => {
        const ch = (e.target.value || "").slice(-1).toLowerCase();
        e.target.value = "";
        if (!ch) return;
        if (ch === "e") { this.kernel.bus.emit("player:interact"); return; }
        this.keys.up = this.keys.down = this.keys.left = this.keys.right = false;
        if (ch === "w") this.keys.up = true;
        if (ch === "s") this.keys.down = true;
        if (ch === "a") this.keys.left = true;
        if (ch === "d") this.keys.right = true;
        if (ch === " ") this.keys.jump = true;
        setTimeout(() => { this.keys.up = this.keys.down = this.keys.left = this.keys.right = this.keys.jump = false; }, 180);
      });
    }
  }

  updateSim(dt) {
    const mx = (this.keys.right ? 1 : 0) - (this.keys.left ? 1 : 0);
    const my = (this.keys.down ? 1 : 0) - (this.keys.up ? 1 : 0);
    const controlled = this.kernel.store.get(this.actionTargetId) || this.kernel.store.items.find((e) => e.ctrl);
    if (!controlled || !controlled.ctrl) return;

    if (mx || my) {
      controlled.x = Math.max(-180, Math.min(180, Math.round(controlled.x + mx * controlled.speed * dt)));
      controlled.y = Math.max(-180, Math.min(180, Math.round(controlled.y + my * controlled.speed * dt)));
    }
    if (this.keys.jump && controlled.z <= 0.2) this.vz = 180;
    if (controlled.z > 0 || this.vz > 0) {
      this.vz -= 450 * dt;
      controlled.z = Math.max(0, Number((controlled.z + this.vz * dt).toFixed(1)));
      if (controlled.z === 0 && this.vz < 0) this.vz = 0;
    }

    for (let i = 0; i < this.kernel.store.items.length; i++) {
      const z = this.kernel.store.items[i];
      if (z.kind !== "trigger") continue;
      const inside = Math.abs(controlled.x - z.x) < z.w * 0.65 && Math.abs(controlled.y - z.y) < z.d * 0.65;
      if (inside && !z.fired) { z.fired = true; this.kernel.bus.emit("trigger:enter", z); }
      else if (!inside && z.fired) { z.fired = false; }
    }

    const c = document.getElementById("viewport-coords");
    if (c) c.textContent = "X:" + controlled.x + " Y:" + controlled.y + " Z:" + Math.round(controlled.z);
  }

  bindCanvas() {
    const canvas = document.getElementById("studio-canvas");
    if (!canvas) return;
    const getPt = (e) => {
      const r = canvas.getBoundingClientRect();
      return { x: ((e.clientX - r.left) * canvas.width) / (r.width || 1), y: ((e.clientY - r.top) * canvas.height) / (r.height || 1) };
    };
    const toGround = (sx, sy) => {
      const rx = (sx - this.cam.cx) / this.cam.zoom;
      const ry = (sy - this.cam.cy) / (this.cam.zoom * this.cam.pitch);
      const cosY = Math.cos(-this.cam.yaw);
      const sinY = Math.sin(-this.cam.yaw);
      return {
        x: Math.max(-180, Math.min(180, Math.round(rx * cosY - ry * sinY))),
        y: Math.max(-180, Math.min(180, Math.round(rx * sinY + ry * cosY))),
      };
    };

    canvas.addEventListener("pointerdown", (e) => {
      try { canvas.setPointerCapture(e.pointerId); } catch (_err) {}
      const pt = getPt(e);
      this.lastPointer = pt;
      if (this.toolMode === "place") {
        const g = toGround(pt.x, pt.y);
        this.createEntity(this.spawnKind, g.x, g.y, false);
        return;
      }
      if (this.toolMode === "move") {
        for (let i = this.kernel.store.items.length - 1; i >= 0; i--) {
          const ent = this.kernel.store.items[i];
          const p = projectToScreen(ent.x, ent.y, ent.z + ent.h * 0.4, this.cam);
          if (Math.hypot(pt.x - p.sx, pt.y - p.sy) <= 34 * this.cam.zoom) {
            this.selectedId = ent.id;
            this.actionTargetId = ent.id;
            this.dragging = true;
            this.renderAll();
            return;
          }
        }
      }
      this.dragging = true;
    });

    canvas.addEventListener("pointermove", (e) => {
      if (!this.dragging) return;
      const pt = getPt(e);
      const dx = pt.x - this.lastPointer.x;
      const dy = pt.y - this.lastPointer.y;
      this.lastPointer = pt;

      if (this.toolMode === "orbit") {
        this.cam.yaw += dx * 0.012;
        this.cam.pitch = Math.max(0.25, Math.min(0.95, this.cam.pitch + dy * 0.008));
        this.draw3D();
        return;
      }

      const sel = this.kernel.store.get(this.selectedId);
      if (sel) {
        sel.x = Math.max(-180, Math.min(180, Math.round(sel.x + dx / this.cam.zoom)));
        sel.y = Math.max(-180, Math.min(180, Math.round(sel.y + dy / (this.cam.zoom * this.cam.pitch))));
        const c = document.getElementById("viewport-coords");
        if (c) c.textContent = "X:" + sel.x + " Y:" + sel.y + " Z:" + Math.round(sel.z);
        this.draw3D();
        this.drawDetails();
      }
    });

    const stopDrag = () => { this.dragging = false; };
    canvas.addEventListener("pointerup", stopDrag);
    canvas.addEventListener("pointercancel", stopDrag);
  }

  updateBadge() {
    const b = document.getElementById("core-status-badge");
    if (b) b.textContent = (this.kernel.running ? "RUNNING" : "STOPPED") + " · " + this.kernel.ticks + " ticks";
  }

  syncTargetSelect() {
    const sel = document.getElementById("sel-action-target");
    if (!sel) return;
    sel.innerHTML = "";
    for (let i = 0; i < this.kernel.store.items.length; i++) {
      const it = this.kernel.store.items[i];
      const opt = document.createElement("option");
      opt.value = it.id;
      opt.textContent = it.id;
      if (it.id === this.actionTargetId) opt.selected = true;
      sel.appendChild(opt);
    }
  }

  draw3D() {
    renderScene3D(document.getElementById("studio-canvas"), this.kernel.store.items, this.selectedId, this.cam);
  }

  drawDetails() {
    renderDetailsPanel(document.getElementById("inspector-details"), this.kernel.store.get(this.selectedId), () => this.draw3D());
  }

  drawNodes() {
    renderNodeList(
      document.getElementById("node-list"),
      this.nodes,
      this.selectedNodeId,
      (id) => { this.selectedNodeId = id; this.drawNodes(); },
      (n) => { this.selectedNodeId = n.id; renderGraphCanvas(document.getElementById("bp-canvas"), this.nodes, this.selectedNodeId); },
      (n) => { this.selectedNodeId = n.id; this.executeAction(n.action, n.id); this.drawNodes(); }
    );
    renderGraphCanvas(document.getElementById("bp-canvas"), this.nodes, this.selectedNodeId);
  }

  drawOutput() {
    renderCoreOutput(document.getElementById("dock-output"), this.outMode, this.kernel, this.actionTargetId, this.nodes);
  }

  renderAll() {
    this.updateBadge();
    this.syncTargetSelect();
    renderOutlinerList(document.getElementById("entity-list"), this.kernel.store.items, this.selectedId, (id) => {
      this.selectedId = id;
      this.actionTargetId = id;
      this.renderAll();
    });
    this.drawDetails();
    this.drawNodes();
    this.draw3D();
    this.drawOutput();
  }
}

window.addEventListener("DOMContentLoaded", () => {
  new StudioApp();
});
