export function renderOutlinerList(container, entities, selectedId, onPick) {
  if (!container) return;
  container.innerHTML = "";

  for (let i = 0; i < entities.length; i++) {
    const ent = entities[i];
    const row = document.createElement("div");
    row.className = "list-item" + (ent.id === selectedId ? " selected" : "");
    row.innerHTML =
      "<span>" + ent.id + '</span><span class="muted">' + ent.kind + "</span>";
    row.addEventListener("click", () => onPick(ent.id));
    container.appendChild(row);
  }
}

export function renderDetailsPanel(container, ent, onChange) {
  if (!container) return;
  if (!ent) {
    container.innerHTML =
      '<p class="muted">Selecciona una entidad en el Outliner o Viewport.</p>';
    return;
  }

  container.innerHTML =
    '<div class="component-card"><div class="component-title">Transform (' +
    ent.id +
    ")</div>" +
    '<div class="prop-row"><label>X / Y / Z</label><div class="inline-actions">' +
    '<input id="in-x" class="prop-input" style="width:46px" type="number" value="' +
    ent.x +
    '">' +
    '<input id="in-y" class="prop-input" style="width:46px" type="number" value="' +
    ent.y +
    '">' +
    '<input id="in-z" class="prop-input" style="width:46px" type="number" value="' +
    Math.round(ent.z) +
    '">' +
    "</div></div>" +
    '<div class="prop-row"><label>Ancho / Prof / Alto</label><div class="inline-actions">' +
    '<input id="in-w" class="prop-input" style="width:46px" type="number" value="' +
    ent.w +
    '">' +
    '<input id="in-d" class="prop-input" style="width:46px" type="number" value="' +
    ent.d +
    '">' +
    '<input id="in-h" class="prop-input" style="width:46px" type="number" value="' +
    ent.h +
    '">' +
    "</div></div></div>" +
    '<div class="component-card"><div class="component-title">Material & Control</div>' +
    '<div class="prop-row"><label>Color</label><input id="in-c" class="prop-input" type="color" value="' +
    ent.color +
    '"></div>' +
    '<div class="prop-row"><label>Controlable</label><input id="in-ctrl" type="checkbox" ' +
    (ent.ctrl ? "checked" : "") +
    "></div></div>";

  const bindNum = (id, fn) => {
    const el = document.getElementById(id);
    if (el) el.addEventListener("input", (e) => fn(Number(e.target.value) || 0));
  };

  bindNum("in-x", (v) => { ent.x = v; onChange(); });
  bindNum("in-y", (v) => { ent.y = v; onChange(); });
  bindNum("in-z", (v) => { ent.z = Math.max(0, v); onChange(); });
  bindNum("in-w", (v) => { ent.w = Math.max(12, v); onChange(); });
  bindNum("in-d", (v) => { ent.d = Math.max(12, v); onChange(); });
  bindNum("in-h", (v) => { ent.h = Math.max(10, v); onChange(); });

  const colorEl = document.getElementById("in-c");
  if (colorEl) {
    colorEl.addEventListener("input", (e) => {
      ent.color = e.target.value;
      onChange();
    });
  }

  const ctrlEl = document.getElementById("in-ctrl");
  if (ctrlEl) {
    ctrlEl.addEventListener("change", (e) => {
      ent.ctrl = e.target.checked;
      onChange();
    });
  }
}

export function renderCoreOutput(outEl, mode, kernel, targetId, nodes) {
  if (!outEl) return;
  if (mode === "json") {
    outEl.textContent = JSON.stringify(
      {
        kernelTime: Number(kernel.time.toFixed(2)),
        ticks: kernel.ticks,
        target: targetId,
        entities: kernel.store.items,
        nodes,
      },
      null,
      2
    );
  } else {
    outEl.textContent =
      "=== ENGINEKERNEL ===\n" +
      "Estado   : " + (kernel.running ? "RUNNING" : "STOPPED") + "\n" +
      "Ticks    : " + kernel.ticks + " | Tiempo: " + kernel.time.toFixed(2) + "s\n" +
      "Objetivo : " + (targetId || "ninguno") + "\n" +
      "Entidades: " + kernel.store.items.length + " | Nodos: " + nodes.length;
  }
}
