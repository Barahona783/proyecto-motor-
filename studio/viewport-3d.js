import { projectToScreen } from "../core-runtime.js";

export function drawGrid3D(ctx, width, height, cam) {
  const sky = ctx.createLinearGradient(0, 0, 0, height);
  sky.addColorStop(0, "#1e293b");
  sky.addColorStop(0.55, "#0f172a");
  sky.addColorStop(1, "#090d16");
  ctx.fillStyle = sky;
  ctx.fillRect(0, 0, width, height);

  const g0 = projectToScreen(-200, -200, 0, cam);
  const g1 = projectToScreen(200, -200, 0, cam);
  const g2 = projectToScreen(200, 200, 0, cam);
  const g3 = projectToScreen(-200, 200, 0, cam);

  ctx.fillStyle = "#181d27";
  ctx.beginPath();
  ctx.moveTo(g0.sx, g0.sy);
  ctx.lineTo(g1.sx, g1.sy);
  ctx.lineTo(g2.sx, g2.sy);
  ctx.lineTo(g3.sx, g3.sy);
  ctx.closePath();
  ctx.fill();

  ctx.strokeStyle = "#2b3344";
  ctx.lineWidth = 1;
  for (let k = -200; k <= 200; k += 40) {
    const a1 = projectToScreen(k, -200, 0, cam);
    const a2 = projectToScreen(k, 200, 0, cam);
    ctx.beginPath();
    ctx.moveTo(a1.sx, a1.sy);
    ctx.lineTo(a2.sx, a2.sy);
    ctx.stroke();

    const b1 = projectToScreen(-200, k, 0, cam);
    const b2 = projectToScreen(200, k, 0, cam);
    ctx.beginPath();
    ctx.moveTo(b1.sx, b1.sy);
    ctx.lineTo(b2.sx, b2.sy);
    ctx.stroke();
  }
}

export function drawEntity3D(ctx, ent, selected, cam) {
  const hw = ent.w / 2;
  const hd = ent.d / 2;
  const z0 = ent.z;
  const z1 = ent.z + ent.h;
  const z1Front = ent.kind === "ramp" ? ent.z + 8 : z1;

  const g0 = projectToScreen(ent.x - hw, ent.y - hd, 0, cam);
  const g1 = projectToScreen(ent.x + hw, ent.y - hd, 0, cam);
  const g2 = projectToScreen(ent.x + hw, ent.y + hd, 0, cam);
  const g3 = projectToScreen(ent.x - hw, ent.y + hd, 0, cam);

  const p1 = projectToScreen(ent.x + hw, ent.y - hd, z0, cam);
  const p2 = projectToScreen(ent.x + hw, ent.y + hd, z0, cam);
  const p3 = projectToScreen(ent.x - hw, ent.y + hd, z0, cam);

  const t0 = projectToScreen(ent.x - hw, ent.y - hd, z1, cam);
  const t1 = projectToScreen(ent.x + hw, ent.y - hd, z1, cam);
  const t2 = projectToScreen(ent.x + hw, ent.y + hd, z1Front, cam);
  const t3 = projectToScreen(ent.x - hw, ent.y + hd, z1Front, cam);

  ctx.fillStyle = "rgba(0,0,0,0.4)";
  ctx.beginPath();
  ctx.moveTo(g0.sx, g0.sy);
  ctx.lineTo(g1.sx, g1.sy);
  ctx.lineTo(g2.sx, g2.sy);
  ctx.lineTo(g3.sx, g3.sy);
  ctx.closePath();
  ctx.fill();

  ctx.fillStyle = "rgba(30,41,59,0.92)";
  ctx.beginPath();
  ctx.moveTo(p3.sx, p3.sy);
  ctx.lineTo(p2.sx, p2.sy);
  ctx.lineTo(t2.sx, t2.sy);
  ctx.lineTo(t3.sx, t3.sy);
  ctx.closePath();
  ctx.fill();

  ctx.fillStyle = "rgba(51,65,85,0.96)";
  ctx.beginPath();
  ctx.moveTo(p2.sx, p2.sy);
  ctx.lineTo(p1.sx, p1.sy);
  ctx.lineTo(t1.sx, t1.sy);
  ctx.lineTo(t2.sx, t2.sy);
  ctx.closePath();
  ctx.fill();

  ctx.fillStyle = ent.color;
  ctx.beginPath();
  ctx.moveTo(t0.sx, t0.sy);
  ctx.lineTo(t1.sx, t1.sy);
  ctx.lineTo(t2.sx, t2.sy);
  ctx.lineTo(t3.sx, t3.sy);
  ctx.closePath();
  ctx.fill();

  if (selected) {
    ctx.strokeStyle = "#f59e0b";
    ctx.lineWidth = 2;
    ctx.stroke();

    const c = projectToScreen(ent.x, ent.y, z0 + ent.h * 0.5, cam);
    const gx = projectToScreen(ent.x + 40, ent.y, z0 + ent.h * 0.5, cam);
    const gy = projectToScreen(ent.x, ent.y + 40, z0 + ent.h * 0.5, cam);
    const gz = projectToScreen(ent.x, ent.y, z0 + ent.h * 0.5 + 40, cam);

    ctx.lineWidth = 2.5;
    ctx.strokeStyle = "#ef4444";
    ctx.beginPath();
    ctx.moveTo(c.sx, c.sy);
    ctx.lineTo(gx.sx, gx.sy);
    ctx.stroke();

    ctx.strokeStyle = "#22c55e";
    ctx.beginPath();
    ctx.moveTo(c.sx, c.sy);
    ctx.lineTo(gy.sx, gy.sy);
    ctx.stroke();

    ctx.strokeStyle = "#3b82f6";
    ctx.beginPath();
    ctx.moveTo(c.sx, c.sy);
    ctx.lineTo(gz.sx, gz.sy);
    ctx.stroke();
  }
}

export function renderScene3D(canvas, entities, selectedId, cam) {
  const ctx = canvas?.getContext("2d");
  if (!canvas || !ctx) return;
  drawGrid3D(ctx, canvas.width, canvas.height, cam);
  const sorted = entities.slice().sort((a, b) => {
    const da = projectToScreen(a.x, a.y, a.z, cam).depth;
    const db = projectToScreen(b.x, b.y, b.z, cam).depth;
    return da - db;
  });
  for (let i = 0; i < sorted.length; i++) {
    const ent = sorted[i];
    drawEntity3D(ctx, ent, ent.id === selectedId, cam);
  }
}
