<script lang="ts">
  import { onMount } from "svelte";
  import { screens, route } from "../services/displays";
  import { screenRefresh } from "./screenRefresh";
  import type { Screen } from "../types/generated/Screen";
  import type { Role } from "../types/generated/Role";
  import type { Routing } from "../types/generated/Routing";
  import type { Messages } from "./locale";
  import { physicalReceipt } from "./delivery";
  let { text, frame, previewFrame, blackedOut, playing, targets = $bindable(), unknown = $bindable() }: {
    text: Messages; frame?: string; previewFrame?: string;
    blackedOut: boolean; playing: boolean; targets: Screen[]; unknown: boolean;
  } = $props();
  let error = $state(false);
  let lost = $state(false);
  let disposed = false;
  const discovery = screenRefresh();
  let assigning = $state(false);
  let drag = $state<{role: Role; source: string | null}>();
  let over = $state("");
  async function refresh() {
    if (assigning) return;
    const current = discovery.begin();
    try {
      const next = await screens();
      if (disposed || !current()) return;
      if (targets.some(old => old.role && !next.some(s => s.key === old.key))) lost = true;
      targets = next;
      unknown = false;
    } catch {
      if (!disposed && current()) unknown = true;
    }
  }
  async function send(command: Exclude<Routing, { kind: "preview" }>) {
    if (assigning) return;
    const changesRoute = command.kind !== "identify";
    if (changesRoute) {
      assigning = true;
      discovery.invalidate();
      unknown = true;
      targets = targets.map(screen =>
        screen.key === command.key || (command.kind === "assign" && screen.key === command.source)
          ? { ...screen, confirmed: false, acknowledgedRevision: null } : screen);
    }
    try {
      await route(command);
      if (disposed) return;
      if (command.kind === "assign") lost = false;
      error = false;
    } catch { if (!disposed) error = true; }
    finally {
      if (changesRoute) {
        assigning = false;
        if (!disposed) await refresh();
      }
    }
  }
  onMount(() => {
    void refresh();
    const timer = setInterval(refresh, 550);
    return () => { disposed = true; clearInterval(timer); };
  });
  function start(event: DragEvent, role: Role, source: string | null) {
    drag = {role, source};
    event.dataTransfer?.setData("text/plain", role);
  }
  function finish() { drag = undefined; over = ""; }
  function dropZone(node: HTMLElement, key: string) {
    function hover(event: DragEvent) {
      if (!drag || drag.source === key || targets.find(s => s.key === key)?.operator) return;
      event.preventDefault();
      over = key;
    }
    function drop(event: DragEvent) {
      if (drag && over === key) {
        event.preventDefault();
        void send({kind:"assign", key, ...drag});
      }
      finish();
    }
    node.addEventListener("dragover",hover);
    node.addEventListener("drop",drop);
    return () => { node.removeEventListener("dragover",hover); node.removeEventListener("drop",drop); };
  }
</script>
<div class="map">
  <strong>{text.screens} · {targets.length}</strong>
  <button onclick={() => send({kind:"identify",key:null})}>{text.identify}</button>
  {#each ["live","preview"] as role}
    <span role="group" draggable="true" ondragstart={event => start(event,role as Role,null)} ondragend={finish}>⠿ {text[role as Role]}</span>
  {/each}
  {#each targets as screen (screen.key)}
    <div class={["card", {over:over === screen.key}]} {@attach node => dropZone(node,screen.key)}>
      <button onclick={() => send({kind:"identify",key:screen.key})} title={text.identify}>{screen.number} · {screen.name}</button>
      {#if screen.operator}
        <small>{text.operator}</small>
      {:else}
        <select aria-label={screen.name} disabled={assigning} value={screen.role ?? ""} onchange={event => {
          const role = event.currentTarget.value;
          void send(role ? {kind:"assign",key:screen.key,role:role as Role,source:null} : {kind:"detach",key:screen.key});
        }}>
          <option value="">{text.off}</option><option value="live">{text.live}</option><option value="preview">{text.preview}</option>
        </select>
        {#if screen.role}
          <span role="group" draggable="true" ondragstart={event => start(event,screen.role!,screen.key)} ondragend={finish}>⠿ {text.move}</span>
          <small>{screen.role === "live"
            ? !playing ? text.idle : blackedOut ? text.blackedOut : text[physicalReceipt(screen, frame, unknown)]
            : text[physicalReceipt(screen, previewFrame, unknown)]}</small>
          <button onclick={() => send({kind:"detach",key:screen.key})}>{text.detach}</button>
        {/if}
      {/if}
    </div>
  {/each}
  {#if error || lost}<strong role="alert">{error ? text.actionError : text.lost}</strong>{/if}
</div>
<style>
  .map,.card { display:flex; flex-wrap:wrap; align-items:center; gap:.45rem; }
  .map { font-size:.82rem; }
  .card,span { padding:.28rem .45rem; border:1px solid var(--display-border); border-radius:.45rem; }
  .over { outline:2px solid var(--highlight); }
  span { cursor:grab; color:var(--accent); user-select:none; }
</style>
