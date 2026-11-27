export function renderNodeList(container, nodes, selectedId, onSelect, onChange, onRun) {
  if (!container) return;
  container.innerHTML = "";

  for (let i = 0; i < nodes.length; i++) {
    const n = nodes[i];
    const row = document.createElement("div");
    row.className = "list-item" + (n.id === selectedId ? " selected" : "");
    row.innerHTML =
      "<span><strong>" + n.label + "</strong></span>" +
      '<span class="inline-actions">' +
      '<select class="prop-input sel-trig" style="width:88px;padding:2px 4px;font-size:11px">' +
      '<option value="trigger"' + (n.trigger === "trigger" ? " selected" : "") + ">Trigger</option>" +
      '<option value="interact"' + (n.trigger === "interact" ? " selected" : "") + ">Key E</option>" +
      "</select>" +
      '<select class="prop-input sel-act" style="width:82px;padding:2px 4px;font-size:11px">' +
      '<option value="color"' + (n.action === "color" ? " selected" : "") + ">Color</option>" +
      '<option value="jump"' + (n.action === "jump" ? " selected" : "") + ">Salto Z</option>" +
      '<option value="spawn"' + (n.action === "spawn" ? " selected" : "") + ">Spawn</option>" +
      "</select>" +
      '<button type="button" class="btn btn-mini btn-play btn-run-one">▶</button>' +
      "</span>";

    row.addEventListener("click", (e) => {
      if (e.target.tagName === "SELECT" || e.target.tagName === "BUTTON") return;
      onSelect(n.id);
    });

    row.querySelector(".sel-trig")?.addEventListener("change", (e) => {
      n.trigger = e.target.value;
      onChange(n);
    });

    row.querySelector(".sel-act")?.addEventListener("change", (e) => {
      n.action = e.target.value;
      onChange(n);
    });

    row.querySelector(".btn-run-one")?.addEventListener("click", () => {
      onRun(n);
    });

    container.appendChild(row);
  }
}

export function renderGraphCanvas(canvas, nodes, selectedId) {
  const ctx = canvas?.getContext("2d");
  if (!canvas || !ctx) return;

  ctx.fillStyle = "#11151c";
  ctx.fillRect(0, 0, canvas.width, canvas.height);

  ctx.strokeStyle = "#1c222e";
  for (let x = 0; x < canvas.width; x += 20) {
    ctx.beginPath();
    ctx.moveTo(x, 0);
    ctx.lineTo(x, canvas.height);
    ctx.stroke();
  }
  for (let y = 0; y < canvas.height; y += 20) {
    ctx.beginPath();
    ctx.moveTo(0, y);
    ctx.lineTo(canvas.width, y);
    ctx.stroke();
  }

  const list = nodes.slice(0, 3);
  for (let i = 0; i < list.length; i++) {
    const n = list[i];
    const nx = 24 + i * 190;
    const ny = 24;
    const active = n.id === selectedId;

    ctx.fillStyle = "#1e293b";
    ctx.fillRect(nx, ny, 165, 84);
    ctx.strokeStyle = active ? "#f59e0b" : "#334155";
    ctx.lineWidth = active ? 2 : 1;
    ctx.strokeRect(nx, ny, 165, 84);

    ctx.fillStyle = active ? "#b45309" : "#0284c7";
    ctx.fillRect(nx, ny, 165, 22);

    ctx.fillStyle = "#fff";
    ctx.font = "bold 11px sans-serif";
    ctx.fillText(n.label, nx + 8, ny + 15);

    ctx.font = "10px monospace";
    ctx.fillText("When: " + n.trigger, nx + 8, ny + 44);
    ctx.fillText("Do  : " + n.action, nx + 8, ny + 64);

    if (i < list.length - 1) {
      ctx.strokeStyle = "#38bdf8";
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.moveTo(nx + 165, ny + 42);
      ctx.lineTo(nx + 190, ny + 42);
      ctx.stroke();
    }
  }
}
