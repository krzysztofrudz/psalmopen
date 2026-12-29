const $ = selector => document.querySelector(selector);
const make = (tag, text, props = {}) => {
  const node = Object.assign(document.createElement(tag), props);
  if (text) node.textContent = text;
  return node;
};
const button = (text, click, label = text) => {
  const node = make("button", text, { type: "button", onclick: click });
  node.setAttribute("aria-label", label);
  return node;
};
const clamp = (value, min, max) => Math.min(max, Math.max(min, value));
const mode = new URLSearchParams(location.search);
const audienceMode = mode.get("audience");
const sessionId = audienceMode || crypto.randomUUID();
const channel = new BroadcastChannel(`psalmopen-preview-${sessionId}`);
const paint = (frame, slide) => {
  frame.querySelector("p").textContent = slide?.text || "";
  frame.querySelector("small").textContent = slide?.reference || "";
};

if (audienceMode) {
  document.title = "PsalmOpen — widownia prototypu";
  for (const id of ["toolbar", "workspace", "transport"]) $(`#${id}`).hidden = true;
  $("#audience").hidden = false;
  let lastRevision = -1;
  channel.onmessage = ({ data }) => {
    if (data.kind !== "frame" || data.revision <= lastRevision) return;
    lastRevision = data.revision;
    paint($("#audience .frame"), data.frame);
    requestAnimationFrame(() => channel.postMessage({ kind: "shown", revision: data.revision }));
  };
  channel.postMessage({ kind: "ready" });
} else {
  startOperator();
}

function startOperator() {
  const workspace = $("#workspace");
  const labels = { library: "Biblioteka", queue: "Kolejka spotkania", preview: "Podgląd", live: "Na żywo" };
  const defaults = () => ({
    zoom: 1, order: Object.keys(labels), hidden: [],
    sizes: { library: 6, queue: 6, preview: 6, live: 6 },
    scales: { library: 1, queue: 1, preview: 1, live: 1 },
  });
  const layoutKey = "psalmopen-workspace-prototype-layout-v2";
  let layout = defaults();
  try {
    const saved = JSON.parse(localStorage.getItem(layoutKey));
    if (saved && Object.keys(labels).every(key => saved.order?.includes(key)
      && Number.isFinite(saved.sizes?.[key]) && Number.isFinite(saved.scales?.[key]))
      && Number.isFinite(saved.zoom) && Array.isArray(saved.hidden)) layout = saved;
  } catch { /* Invalid preferences fall back to defaults. */ }
  const save = () => localStorage.setItem(layoutKey, JSON.stringify(layout));
  const panels = {};
  const bodies = {};
  const queue = [];
  let selected;
  let part = 0;
  let live;
  let blackout = false;
  let audience;
  let revision = 0;
  let rendered = -1;
  let screens = [];
  let outputs = [];
  let displaySignature = "";
  let pendingCommands = 0;
  let displayVersion = 0;
  let previewRevision = 0;
  let outputNotice = "";
  let outputCommand = Promise.resolve();
  let dragged;
  let gesture;
  const demo = [
    { title: "Nowy poranek", parts: [{ label: "Zwrotka 1", text: "Otwieramy okna przed świtem." }, { label: "Refren", text: "Dziś jest miejsce na nadzieję." }, { label: "Zwrotka 2", text: "Na stole zostawiamy wolne miejsce." }] },
    { title: "Chwila ciszy", parts: [{ label: "Zwrotka 1", text: "Zostajemy tu jeszcze przez chwilę." }, { label: "Refren", text: "Nie trzeba wypełniać ciszy." }] },
    { title: "Wspólna droga", parts: [{ label: "Zwrotka 1", text: "Idziemy obok siebie." }, { label: "Refren", text: "Niech nikt nie zostaje w tyle." }, { label: "Zwrotka 2", text: "Każdy krok ma swój czas." }] },
    { title: "Światło w oknie", parts: [{ label: "Zwrotka 1", text: "Ktoś zapalił lampę przy drodze." }, { label: "Refren", text: "W tym domu jest jeszcze światło." }] },
  ];

  function reorder(list, from, to) {
    if (from < 0 || from >= list.length || to < 0 || to >= list.length || from === to) return;
    list.splice(to, 0, list.splice(from, 1)[0]);
  }

  function applyLayout(reorderPanels = false) {
    $("#zoom").value = Math.round(layout.zoom * 100);
    $("#zoom-value").value = `${Math.round(layout.zoom * 100)}%`;
    for (const key of layout.order) {
      const panel = panels[key];
      panel.hidden = layout.hidden.includes(key);
      panel.style.setProperty("--width", Math.min(1, layout.sizes[key] * layout.zoom * layout.scales[key] / 12));
      panel.style.setProperty("--font-scale", layout.zoom * layout.scales[key]);
      panel.querySelector("output").value = `${Math.round(layout.scales[key] * 100)}%`;
      if (reorderPanels) workspace.append(panel);
    }
    if (!reorderPanels) return;
    $("#panel-picker").replaceChildren(new Option("Panele", ""), ...layout.hidden.map(key => new Option(`Pokaż: ${labels[key]}`, key)));
  }

  function movePanel(key, step) {
    const from = layout.order.indexOf(key);
    reorder(layout.order, from, from + step);
    applyLayout(true);
    save();
  }

  for (const [key, title] of Object.entries(labels)) {
    const panel = panels[key] = make("section", "", { className: "panel" });
    panel.dataset.panel = key;
    const heading = make("div", "", { className: "panel-heading", draggable: true });
    heading.addEventListener("dragstart", event => beginDrag(event, "panel", key));
    const scale = make("output", "100%");
    const changeScale = amount => {
      layout.scales[key] = clamp(layout.scales[key] + amount, .65, 1.8);
      applyLayout();
      markZoom(key);
      save();
    };
    const controls = make("div", "", { className: "tools" });
    controls.append(button("←", () => movePanel(key, -1), `Przesuń panel w lewo: ${title}`),
      button("→", () => movePanel(key, 1), `Przesuń panel w prawo: ${title}`),
      button("−", () => changeScale(-.1), `Pomniejsz: ${title}`), scale,
      button("+", () => changeScale(.1), `Powiększ: ${title}`),
      button("×", () => { layout.hidden.push(key); applyLayout(true); save(); }, `Ukryj: ${title}`));
    heading.title = "Przeciągnij nagłówek na inny kafelek, aby zmienić kolejność.";
    heading.append(make("h2", `⠿ ${title}`), controls);
    const handle = make("span", "", { className: "resize", title: "Przeciągnij, aby zmienić szerokość" });
    handle.onpointerdown = event => {
      event.preventDefault();
      const start = event.clientX;
      const width = panel.getBoundingClientRect().width;
      const style = getComputedStyle(workspace);
      const available = workspace.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
      const gap = parseFloat(style.columnGap);
      handle.setPointerCapture(event.pointerId);
      handle.onpointermove = move => {
        const proposed = width + move.clientX - start;
        const scale = layout.zoom * layout.scales[key];
        layout.sizes[key] = clamp((proposed + gap) * 12 / ((available + gap) * scale), 2, 12 / scale);
        applyLayout();
      };
      handle.onlostpointercapture = () => { handle.onpointermove = null; save(); };
    };
    bodies[key] = make("div", "", { className: "panel-body" });
    panel.append(heading, bodies[key], handle);
    dropOn(panel, "panel", key, (from, to) => {
      reorder(layout.order, layout.order.indexOf(from), layout.order.indexOf(to));
      applyLayout(true);
      save();
    });
  }
  $("#panel-picker").onchange = event => {
    layout.hidden = layout.hidden.filter(key => key !== event.target.value);
    applyLayout(true); save();
  };
  $("#reset").onclick = () => { layout = defaults(); applyLayout(true); save(); };
  $("#zoom").oninput = event => { layout.zoom = Number(event.target.value) / 100; applyLayout(); markZoom("workspace"); save(); };
  applyLayout(true);

  let zoomedNode;
  let zoomTimer;
  function markZoom(key) {
    const node = key === "workspace" ? workspace : panels[key];
    if (zoomedNode !== node) zoomedNode?.classList.remove("zoom-focus");
    zoomedNode = node;
    node.classList.add("zoom-focus");
    clearTimeout(zoomTimer);
    zoomTimer = setTimeout(() => node.classList.remove("zoom-focus"), 650);
  }

  function zoomTarget(target) {
    if (target.closest("#workspace-zoom")) return "workspace";
    if (target.closest("#workspace")) return target.closest("[data-panel]")?.dataset.panel || "workspace";
  }
  function setZoom(key, factor) {
    if (key === "workspace") layout.zoom = clamp(factor, .7, 1.7);
    else layout.scales[key] = clamp(factor, .65, 1.8);
    applyLayout();
    markZoom(key);
  }
  const getZoom = key => key === "workspace" ? layout.zoom : layout.scales[key];
  document.addEventListener("gesturestart", event => {
    const key = zoomTarget(event.target);
    if (!key) return;
    event.preventDefault();
    gesture = { key, start: getZoom(key) };
    markZoom(key);
  }, { passive: false });
  document.addEventListener("gesturechange", event => {
    if (!gesture || !Number.isFinite(event.scale)) return;
    event.preventDefault();
    setZoom(gesture.key, gesture.start * event.scale);
  }, { passive: false });
  document.addEventListener("gestureend", () => { if (gesture) save(); gesture = undefined; });
  let wheelTarget;
  let wheelTimer;
  document.addEventListener("wheel", event => {
    if (!event.ctrlKey || gesture) return;
    const key = wheelTarget || zoomTarget(event.target);
    if (!key) return;
    event.preventDefault();
    wheelTarget = key;
    setZoom(key, getZoom(key) * Math.exp(-event.deltaY * .012));
    clearTimeout(wheelTimer);
    wheelTimer = setTimeout(() => { wheelTarget = undefined; save(); }, 180);
  }, { passive: false });

  function beginDrag(event, kind, id, source) {
    event.stopPropagation();
    dragged = { kind, id, source };
    event.dataTransfer.effectAllowed = "move";
    event.dataTransfer.setData("text/plain", id);
    document.addEventListener("dragend", () => {
      dragged = undefined;
      for (const node of document.querySelectorAll(".drop-target")) node.classList.remove("drop-target");
    }, { once: true, capture: true });
  }
  function dropOn(node, kind, id, callback) {
    node.ondragover = event => {
      if (dragged?.kind !== kind || dragged.id === id) return;
      event.preventDefault();
      node.classList.add("drop-target");
    };
    node.ondragleave = event => { if (!node.contains(event.relatedTarget)) node.classList.remove("drop-target"); };
    node.ondrop = event => {
      node.classList.remove("drop-target");
      if (dragged?.kind !== kind) return;
      event.preventDefault();
      callback(dragged.id, id);
      dragged = undefined;
    };
  }

  const search = make("input", "", { type: "search", placeholder: "Tytuł albo słowa pieśni", ariaLabel: "Szukaj pieśni" });
  const results = make("ul", "", { className: "entries" });
  const fold = value => value.toLocaleLowerCase("pl").replaceAll("ł", "l").normalize("NFD").replace(/\p{M}/gu, "");
  function searchDemo() {
    const query = fold(search.value.trim());
    results.replaceChildren();
    for (const song of demo.filter(item => fold([item.title, ...item.parts.map(piece => piece.text)].join(" ")).includes(query))) {
      const li = make("li", "", { className: "entry" });
      li.append(make("strong", song.title), button("Do kolejki", () => add(song)));
      results.append(li);
    }
  }
  search.oninput = searchDemo;
  const composer = make("details");
  const form = make("form", "", { className: "panel-body" });
  const kind = make("select", "", { ariaLabel: "Rodzaj treści" });
  kind.append(new Option("Własny tekst", "text"), new Option("Pismo Święte", "scripture"));
  const title = make("input", "", { required: true, placeholder: "Tytuł", ariaLabel: "Tytuł" });
  kind.onchange = () => {
    const label = kind.value === "scripture" ? "Odnośnik, np. J 1,1–5" : "Tytuł";
    title.placeholder = label;
    title.ariaLabel = label;
  };
  const lines = make("textarea", "", { rows: 4, required: true, placeholder: "Pusta linia oddziela części", ariaLabel: "Tekst" });
  form.append(kind, title, lines, make("button", "Dodaj tekst do kolejki", { type: "submit" }));
  form.onsubmit = event => {
    event.preventDefault();
    const parts = lines.value.split(/\n\s*\n/).map(piece => piece.trim()).filter(Boolean);
    if (!parts.length || !title.value.trim()) return;
    add({ title: title.value.trim(), kind: kind.value, parts: parts.map((text, index) => ({
      text, label: `Część ${index + 1}`, reference: kind.value === "scripture" ? title.value.trim() : "",
    })) });
    form.reset();
    kind.onchange();
  };
  composer.append(make("summary", "Własny tekst lub fragment Pisma"), form);
  bodies.library.append(search, results, composer);
  searchDemo();

  const list = make("ol", "", { className: "entries", ariaLabel: "Pozycje kolejki" });
  const queueHint = make("p", "Wczytaj próbę lub dodaj coś z biblioteki.");
  queueHint.setAttribute("role", "status");
  bodies.queue.append(queueHint, list);
  const previewFrame = make("div", "", { className: "frame" });
  const liveFrame = make("div", "", { className: "frame" });
  for (const frame of [previewFrame, liveFrame]) frame.append(make("p"), make("small"));
  const previewLabel = make("p", "Wybierz pozycję z kolejki");
  const partPicker = make("div", "", { className: "tools" });
  const partList = make("ol", "", { className: "entries" });
  bodies.preview.append(previewLabel, previewFrame, partPicker, partList);
  const liveLabel = make("p");
  bodies.live.append(liveLabel, liveFrame);

  function add(...items) {
    const entries = items.map(item => ({
      ...item, id: crypto.randomUUID(),
      sequence: item.parts.map((_, index) => ({ index, id: crypto.randomUUID() })),
    }));
    queue.push(...entries);
    if (!selected) {
      selected = entries[0].id;
      renderPreview();
    }
    renderQueue();
  }
  $("#load-rehearsal").onclick = event => {
    add(demo[0], {
      title: "Słowo na początek", kind: "text",
      parts: [{ label: "Powitanie", text: "Dobrze, że jesteśmy tu razem." }],
    }, {
      title: "Kazn 3,1", kind: "scripture",
      parts: [{
        label: "Czytanie", text: "Każda rzecz ma swój czas, i każde przedsięwzięcie ma swój czas pod niebem.",
        reference: "Kazn 3,1 · Biblia Gdańska",
      }],
    }, demo[2]);
    event.currentTarget.disabled = true;
    event.currentTarget.textContent = "Próba w kolejce";
  };
  function selectedPart() {
    const entry = queue.find(item => item.id === selected);
    return entry && frameFor(entry, entry.sequence[part]);
  }
  function frameFor(entry, piece) {
    return piece && { ...entry.parts[piece.index], title: entry.title, entryId: entry.id, partId: piece.id };
  }
  function adjacentLive(step) {
    if (!live) return undefined;
    const sequence = queue.flatMap(entry => entry.sequence.map(piece => frameFor(entry, piece)));
    const index = sequence.findIndex(frame => frame.partId === live.partId);
    return index < 0 ? undefined : sequence[index + step];
  }
  function moveLive(step) {
    const next = adjacentLive(step);
    if (!next) return;
    live = next;
    renderQueue();
    publish();
  }
  function renderQueue() {
    queueHint.textContent = queue.length ? `Pozycje w kolejce: ${queue.length}` : "Wczytaj próbę lub dodaj coś z biblioteki.";
    list.replaceChildren();
    for (const [index, item] of queue.entries()) {
      const li = make("li", "", { className: `queue-entry${selected === item.id ? " active" : ""}`, draggable: true });
      li.ondragstart = event => beginDrag(event, "entry", item.id);
      dropOn(li, "entry", item.id, (from, to) => {
        reorder(queue, queue.findIndex(entry => entry.id === from), queue.findIndex(entry => entry.id === to));
        renderQueue();
      });
      const select = button(`${index + 1}. ${item.title}`, () => { selected = item.id; part = 0; renderQueue(); renderPreview(); });
      select.setAttribute("aria-pressed", String(selected === item.id));
      const controls = make("div", "", { className: "entry" });
      const move = step => { reorder(queue, index, index + step); renderQueue(); };
      const goLive = button("▶ Na żywo", () => {
        if (selected !== item.id) part = 0;
        selected = item.id;
        renderQueue();
        renderPreview();
        playPreview();
      }, `Pokaż na żywo: ${item.title}`);
      goLive.disabled = !item.sequence.length;
      controls.append(select, goLive, button("↑", () => move(-1), `Przesuń wyżej: ${item.title}`), button("↓", () => move(1), `Przesuń niżej: ${item.title}`));
      li.append(controls);
      li.append(make("small", item.kind === "scripture" ? "Pismo Święte" : item.kind === "text" ? "Własny tekst" : "Pieśń"));
      if (live?.entryId === item.id) {
        li.classList.add("on-air");
        li.append(make("small", `${blackout ? "Wygaszone" : "Na żywo"}: ${live.label}`));
      }
      list.append(li);
    }
    renderTransport();
  }
  function renderPreview() {
    const entry = queue.find(item => item.id === selected);
    const slide = selectedPart();
    previewLabel.textContent = entry ? `${entry.title} · Tylko podgląd` : "Wybierz pozycję z kolejki";
    paint(previewFrame, slide);
    previewRevision++;
    for (const output of outputs) {
      if (output.role === "preview") nativeOutput("frame", output.id, "preview");
    }
    $("#play").disabled = !slide;
    partPicker.replaceChildren();
    partList.replaceChildren();
    if (!entry) return;
    for (const [index, piece] of entry.parts.entries()) {
      partPicker.append(button(`+ ${piece.label}`, () => {
        entry.sequence.push({ index, id: crypto.randomUUID() }); renderQueue(); renderPreview();
      }, `Dodaj do kolejności: ${piece.label}`));
    }
    for (const [index, piece] of entry.sequence.entries()) {
      const li = make("li", "", { className: "queue-entry entry", draggable: true });
      li.ondragstart = event => beginDrag(event, "part", piece.id);
      function move(to) {
        const id = entry.sequence[part]?.id;
        reorder(entry.sequence, index, to);
        part = Math.max(0, entry.sequence.findIndex(piece => piece.id === id));
        renderTransport();
        renderPreview();
      }
      dropOn(li, "part", piece.id, (from, to) => {
        const old = entry.sequence.findIndex(item => item.id === from);
        const current = entry.sequence[part]?.id;
        reorder(entry.sequence, old, entry.sequence.findIndex(item => item.id === to));
        part = Math.max(0, entry.sequence.findIndex(item => item.id === current)); renderTransport(); renderPreview();
      });
      const label = entry.parts[piece.index].label;
      const choose = button(`${index + 1}. ${label}`, () => { part = index; renderPreview(); });
      choose.setAttribute("aria-pressed", String(part === index));
      li.append(choose, button("↑", () => move(index - 1), `Przesuń wyżej: ${label}`),
        button("↓", () => move(index + 1), `Przesuń niżej: ${label}`),
        button("×", () => {
          if (part > index) part--;
          entry.sequence.splice(index, 1); part = clamp(part, 0, Math.max(0, entry.sequence.length - 1)); renderQueue(); renderPreview();
        }, `Pomiń: ${label}`));
      partList.append(li);
    }
  }

  function renderTransport() {
    $("#blackout").setAttribute("aria-pressed", String(blackout));
    $("#live-prev").disabled = !adjacentLive(-1);
    $("#live-next").disabled = !adjacentLive(1);
    liveLabel.textContent = live ? `${live.title} · ${live.label}` : "Zatrzymano";
    paint(liveFrame, blackout ? null : live);
    const state = blackout ? "Wygaszone" : live ? `${live.title} · ${live.label}` : "Zatrzymano";
    const liveNames = outputs.filter(output => output.role === "live").map(output => {
      const name = screens.find(screen => screen.id === output.id)?.name;
      return output.revision === revision ? name : `${name}: oczekiwanie`;
    });
    const testOpen = audience && !audience.closed;
    if (testOpen) liveNames.push(rendered === revision ? "Okno testowe" : "Okno testowe: oczekiwanie");
    $("#close-output").disabled = !outputs.length && !testOpen;
    $("#transport-status").textContent = `${state} · ${liveNames.length
      ? `Projekcja: ${liveNames.join(", ")}` : outputNotice || "Brak projekcji — wybierz ekran w panelu Ekrany"}`;
    $("#display-notice").textContent = outputNotice;
    $("#output-notice").textContent = outputNotice;
  }
  const send = () => channel.postMessage({ kind: "frame", revision, frame: blackout ? null : live });
  function applyDisplayState(state) {
    if (outputs.some(output => !state.screens.some(screen => screen.id === output.id))) {
      outputNotice = "Monitor odłączony. Pozostałe wyjścia działają dalej.";
    }
    screens = state.screens;
    outputs = state.outputs.filter(output => output.owner === sessionId);
    const signature = JSON.stringify([screens, state.outputs.map(({id, role, owner}) => [id, role, owner]).sort()]);
    if (signature !== displaySignature) {
      displaySignature = signature;
      renderDisplays(state.outputs);
    }
    renderTransport();
  }
  function renderDisplays(allOutputs) {
    const targets = $("#output-targets");
    const focused = document.activeElement?.dataset.screen;
    targets.replaceChildren();
    $("#screen-count").textContent = `Wykryte ekrany: ${screens.length}`;
    $("#identify-all").disabled = !screens.length;
    for (const screen of screens) {
      const output = allOutputs.find(item => item.id === screen.id);
      const busy = output && output.owner !== sessionId;
      const row = make("label", "", { className: "display-row" });
      const name = make("span");
      name.append(make("strong", `${screen.number} · ${screen.name}`), make("small",
        busy ? "Zajęty w innym oknie" : screen.builtIn ? "Ekran wbudowany" : "Monitor zewnętrzny"));
      const select = make("select", "", { disabled: Boolean(busy), ariaLabel: `Obraz na ${screen.name}` });
      select.dataset.screen = screen.id;
      select.append(new Option("Bez projekcji", "off"), new Option("Na żywo", "live"), new Option("Podgląd", "preview"));
      select.value = output?.role || "off";
      select.onchange = () => {
        const role = select.value;
        select.disabled = true;
        void nativeOutput(role === "off" ? "close" : "open", screen.id, role).then(() => {
          select.value = outputs.find(item => item.id === screen.id)?.role || "off";
          select.disabled = false;
        });
      };
      row.append(name, select);
      const card = make("div", "", { className: `output-target${output ? " assigned" : ""}` });
      card.append(row);
      card.append(button("Pokaż numer", () => nativeOutput("identify", screen.id), `Pokaż numer na ${screen.name}`));
      if (output && !busy) {
        const handle = make("span", `⠿ Przenieś ${labels[output.role].toLowerCase()}`, { className: "output-source", draggable: true });
        handle.ondragstart = event => beginDrag(event, "output", output.role, screen.id);
        card.append(handle);
        card.append(button("Odłącz", () => nativeOutput("close", screen.id), `Odłącz ${screen.name}`));
      }
      if (!busy) {
        card.ondragover = event => {
          if (!["live", "preview"].includes(dragged?.id) || !["panel", "output"].includes(dragged.kind)) return;
          if (dragged.source === screen.id) return;
          event.preventDefault();
          event.dataTransfer.dropEffect = "move";
          card.classList.add("drop-target");
        };
        card.ondragleave = event => {
          if (!card.contains(event.relatedTarget)) card.classList.remove("drop-target");
        };
        card.ondrop = event => {
          card.classList.remove("drop-target");
          if (!["live", "preview"].includes(dragged?.id) || !["panel", "output"].includes(dragged.kind)) return;
          if (dragged.source === screen.id) return;
          event.preventDefault();
          void nativeOutput("open", screen.id, dragged.id, dragged.source);
          dragged = undefined;
        };
      }
      targets.append(card);
      if (focused === String(screen.id)) select.focus();
    }
    if (!screens.length) targets.append(make("p", "Nie wykryto ekranów. Okno testowe znajdziesz w opcjach ekranów."));
  }
  async function refreshDisplays() {
    if (pendingCommands) return;
    const version = displayVersion;
    try {
      const response = await fetch("/api/displays");
      const state = response.ok ? await response.json() : null;
      if (state && version === displayVersion) applyDisplayState(state);
    } catch { /* The browser-only prototype retains its test window. */ }
  }
  function nativeOutput(action, display, role, source) {
    displayVersion++;
    pendingCommands++;
    outputCommand = outputCommand.then(async () => {
      const payload = JSON.stringify({
        action, display, role, source, session: sessionId,
        revision: role === "preview" ? previewRevision : revision,
        frame: role === "preview" ? selectedPart() : blackout ? null : live,
      });
      try {
        const response = await fetch("/api/output", {
          method: "POST", headers: { "Content-Type": "application/json" }, body: payload,
        });
        if (!response.ok) throw Error();
        const state = await response.json();
        if (action !== "frame" || state.error) {
          const monitor = screens.find(screen => screen.id === display);
          const destination = monitor ? `${monitor.number} · ${monitor.name}` : "wszystkich ekranach";
          outputNotice = state.error || (action === "identify" ? `Numer wyświetlony na: ${destination} (5 s)` : "");
        }
        if (state.screens) applyDisplayState(state);
      } catch {
        outputNotice = "Nie udało się połączyć z wyjściem";
      } finally {
        pendingCommands--;
      }
      renderTransport();
    });
    return outputCommand;
  }
  function publish() {
    revision++;
    send();
    for (const output of outputs) {
      if (output.role === "live") nativeOutput("frame", output.id, "live");
    }
    renderTransport();
  }
  function playPreview() { live = selectedPart(); renderQueue(); publish(); }
  $("#play").onclick = playPreview;
  $("#live-prev").onclick = () => moveLive(-1);
  $("#live-next").onclick = () => moveLive(1);
  $("#stop").onclick = () => { live = undefined; renderQueue(); publish(); };
  $("#blackout").onclick = () => { blackout = !blackout; renderQueue(); publish(); };
  $("#show-displays").onclick = () => $("#display-dialog").showModal();
  $("#identify-all").onclick = () => nativeOutput("identify");
  $("#open-audience").onclick = () => {
    if (!audience || audience.closed) {
      rendered = -1;
      audience = window.open(`?audience=${sessionId}`, `psalmopen-${sessionId}`, "popup,width=800,height=450");
      outputNotice = audience ? "" : "Przeglądarka zablokowała okno testowe";
    } else {
      audience.focus();
    }
    renderTransport();
  };
  $("#close-output").onclick = () => {
    audience?.close();
    if (outputs.length) nativeOutput("close");
    else { outputNotice = "Wyjście odłączone"; renderTransport(); }
  };
  window.addEventListener("keydown", event => {
    if (event.key === "Escape" && outputs.length && !event.defaultPrevented) {
      nativeOutput("close");
    }
  });
  channel.onmessage = ({ data }) => {
    if (data.kind === "ready") send();
    if (data.kind === "shown" && data.revision === revision) { rendered = data.revision; renderTransport(); }
  };
  window.addEventListener("focus", renderTransport);
  window.addEventListener("pagehide", () => {
    audience?.close();
    if (outputs.length || pendingCommands) {
      void fetch("/api/output", {
        method: "POST", headers: { "Content-Type": "application/json" }, keepalive: true,
        body: JSON.stringify({ action: "close", session: sessionId }),
      });
    }
  });
  for (const key of ["live", "preview"]) {
    const source = make("span", `⠿ ${labels[key]}`, { className: "output-source", draggable: true });
    source.ondragstart = event => beginDrag(event, "output", key);
    $("#output-sources").append(source);
  }
  renderDisplays([]);
  void refreshDisplays();
  setInterval(() => { void refreshDisplays(); }, 1200);
  renderQueue(); renderPreview(); renderTransport();
}
