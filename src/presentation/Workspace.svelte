<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import type { Messages } from "./locale";
  import { neighbor, reveal } from "./panels";
  import { tooltipPosition } from "./tooltip";
  const keys = ["library","queue","preview","live"] as const;
  type Key = typeof keys[number];
  let {text, children}: {text: Messages; children: Snippet<[Key, (key: Key) => Promise<void>]>} = $props();
  const storage = "psalmopen.layout.v1";
  const defaults = () => ({scale:1, panels:keys.map(key => ({key,scale:1,width:.5,hidden:false}))});
  const clamp = (n:number, min=.65, max=1.8) => Math.min(max,Math.max(min,n));
  function load() {
    try {
      const state:ReturnType<typeof defaults> = JSON.parse(localStorage.getItem(storage) ?? "null");
      if (state && Number.isFinite(state.scale) && state.panels.length === keys.length
        && keys.every(key => state.panels.some(p => p.key === key && typeof p.hidden === "boolean"
          && Number.isFinite(p.scale) && Number.isFinite(p.width)))) return state;
    } catch { /* Use the default layout. */ }
    return defaults();
  }
  let layout = $state(load());
  const hidden = $derived(layout.panels.filter(p=>p.hidden));
  const hintSelector = "[data-action-hint], [data-panel] header button, [data-panel] header strong, [data-panel] .resize";
  let tip = $state<{label:string; x:number; y:number}>();
  let tooltip = $state<HTMLDivElement>();
  let anchor: HTMLElement | null = null;
  let hovered: HTMLElement | null = null;
  let focused: HTMLElement | null = null;
  let hintRequest = 0;
  let focusFrame = 0;
  function hintAnchor(target: EventTarget | null) {
    return target instanceof Element ? target.closest<HTMLElement>(hintSelector) : null;
  }
  function insideTip(target: EventTarget | null) {
    return target instanceof Node && tooltip?.contains(target);
  }
  async function showHint(node: HTMLElement | null) {
    const request = ++hintRequest;
    anchor = node;
    const label = node?.getAttribute("aria-label") ?? node?.dataset.hint;
    if (!node?.isConnected || node.closest("[hidden]") || !label) {
      tip = undefined;
      anchor = null;
      return;
    }
    if (tip?.label !== label) tip = {label, x:tip?.x ?? -9999, y:tip?.y ?? 0};
    await tick();
    if (request !== hintRequest || !tooltip || !tip) return;
    const {width, height} = tooltip.getBoundingClientRect();
    const {x, y} = tooltipPosition(node.getBoundingClientRect(), width, height, innerWidth, innerHeight);
    tip.x = x;
    tip.y = y;
  }
  function dismiss() {
    cancelAnimationFrame(focusFrame);
    focusFrame = 0;
    hovered = focused = anchor = null;
    hintRequest++;
    tip = undefined;
  }
  function hover(event: PointerEvent) {
    if (insideTip(event.target)) return;
    const node = hintAnchor(event.target);
    if (node !== hovered && node) {
      hovered = node;
      void showHint(node);
    }
  }
  function leave(event: PointerEvent) {
    if (insideTip(event.relatedTarget) || (hovered && hintAnchor(event.relatedTarget) === hovered)) return;
    if (hovered) {
      hovered = null;
      void showHint(focused);
    }
  }
  function focusHint(event: FocusEvent) {
    focused = hintAnchor(event.target);
    cancelAnimationFrame(focusFrame);
    // Let the browser scroll a newly focused control into view before placing its hint.
    focusFrame = requestAnimationFrame(() => {
      focusFrame = 0;
      void showHint(focused ?? hovered);
    });
  }
  function blurHint() {
    cancelAnimationFrame(focusFrame);
    focusFrame = 0;
    focused = null;
    void showHint(hovered);
  }
  function hintClick(event: MouseEvent) {
    if (event.target instanceof Element && event.target.closest("[data-icon=grip]")) {
      const node = hintAnchor(event.target);
      if (node?.matches(":focus")) focused = node;
      void showHint(node);
    } else if (!insideTip(event.target)) {
      dismiss();
    }
  }
  async function show(key?:Key) {
    const first = key ?? layout.panels[0].key;
    const restoring = hidden.some(panel=>!key || panel.key===key);
    if (restoring) {
      reveal(layout.panels,key);
      save();
    }
    await tick();
    const node=workspace.querySelector<HTMLElement>(`[data-panel="${first}"]`);
    if (restoring) node?.focus({preventScroll:true});
    node?.scrollIntoView({block:"start", inline:"nearest"});
  }
  let workspace: HTMLDivElement;
  let highlighted = $state("");
  let moving = $state<Key>();
  let clear: ReturnType<typeof setTimeout>;
  function save() {
    try { localStorage.setItem(storage, JSON.stringify(layout)); }
    catch { console.warn("Layout could not be saved"); }
  }
  $effect(() => {
    JSON.stringify(layout);
    const timer = setTimeout(save,180);
    return () => clearTimeout(timer);
  });
  function move(key:Key, to:number) {
    const from = layout.panels.findIndex(p => p.key === key);
    if (to < 0 || to >= layout.panels.length || from < 0) return;
    layout.panels.splice(to,0,...layout.panels.splice(from,1));
  }
  function zoom(key:Key|undefined, value:number) {
    const item = layout.panels.find(p => p.key === key) ?? layout;
    item.scale = clamp(value);
    highlighted = key ?? "workspace";
    clearTimeout(clear);
    clear = setTimeout(() => highlighted="",650);
  }
  function resize(e:PointerEvent,key:Key) {
    const node=e.currentTarget as HTMLElement;
    const p=layout.panels.find(item=>item.key===key)!;
    const width=node.parentElement!.getBoundingClientRect().width;
    node.setPointerCapture(e.pointerId);
    node.onpointermove = move => {
      p.width = clamp((width+move.clientX-e.clientX+10)/((workspace.clientWidth-10)*p.scale*layout.scale),.2,2.4);
    };
    node.onlostpointercapture=()=>{node.onpointermove=null;};
  }
  onMount(() => {
    let active: {key?:Key; value:number; node:HTMLElement; y:number; fraction:number} | undefined;
    let wheelTimer:ReturnType<typeof setTimeout>;
    let frame=0;
    function start(event:Event) {
      const target = event.target;
      if (!(target instanceof HTMLElement) || !target.closest(".workspace,.zoom")) return;
      event.preventDefault();
      const node = target.closest<HTMLElement>("[data-panel]") ?? workspace;
      const key = node.dataset.panel as Key|undefined;
      const y = (event as MouseEvent).clientY || node.getBoundingClientRect().top;
      active={key,node,value:(layout.panels.find(p=>p.key===key)??layout).scale,y,
        fraction:(y-node.getBoundingClientRect().top+node.scrollTop)/Math.max(1,node.scrollHeight)};
    }
    function change(event:Event) {
      if (!active) return;
      event.preventDefault();
      const scale=(event as Event & {scale?:number}).scale ?? 1;
      const {key,node,value,y,fraction}=active;
      cancelAnimationFrame(frame);
      frame=requestAnimationFrame(()=>{
        zoom(key,value*scale);
        void tick().then(()=>{workspace.scrollTop+=node.getBoundingClientRect().top+fraction*node.scrollHeight-node.scrollTop-y;});
      });
    }
    function end() { active=undefined; }
    function wheel(event:WheelEvent) {
      if (!event.ctrlKey) return;
      if (!active) start(event);
      if (!active) return;
      active.value=clamp(active.value*Math.exp(-event.deltaY*.012));
      change(event);
      clearTimeout(wheelTimer);
      wheelTimer=setTimeout(end,180);
    }
    document.addEventListener("gesturestart",start,{passive:false});
    document.addEventListener("gesturechange",change,{passive:false});
    document.addEventListener("gestureend",end);
    document.addEventListener("wheel",wheel,{passive:false});
    const outsideScroll = (event: Event) => {
      if (!insideTip(event.target) && !(focusFrame && focused)) dismiss();
    };
    document.addEventListener("scroll", outsideScroll, true);
    // The anchor can be relabeled or removed by a different panel while hovered.
    const observer = new MutationObserver(() => {
      if (!anchor) return;
      if (!anchor.isConnected || anchor.closest("[hidden]")) dismiss();
      else if ((anchor.getAttribute("aria-label") ?? anchor.dataset.hint) !== tip?.label) void showHint(anchor);
    });
    observer.observe(workspace.closest("main") ?? workspace, {
      subtree: true, childList: true, attributes: true, attributeFilter: ["aria-label", "data-hint", "hidden"],
    });
    window.addEventListener("pagehide",save);
    return ()=>{
      clearTimeout(wheelTimer); clearTimeout(clear); cancelAnimationFrame(frame);
      document.removeEventListener("gesturestart",start);
      document.removeEventListener("gesturechange",change);
      document.removeEventListener("gestureend",end);
      document.removeEventListener("wheel",wheel);
      document.removeEventListener("scroll", outsideScroll, true);
      observer.disconnect();
      dismiss();
      window.removeEventListener("pagehide",save);
    };
  });
</script>
<svelte:window onpointerover={hover} onpointerout={leave} onfocusin={focusHint} onfocusout={blurHint}
  onclickcapture={hintClick} ondragstartcapture={dismiss} onkeydown={event=>{if(event.key==="Escape")dismiss();}}
  onresize={dismiss}/>
{#if tip}
  <div bind:this={tooltip} role="tooltip" style:left={`${tip.x}px`} style:top={`${tip.y}px`}>{tip.label}</div>
{/if}
<div class="zoom">
  <label>{text.workspace} <input type="range" min="65" max="180" value={layout.scale*100} oninput={e=>zoom(undefined,+e.currentTarget.value/100)} /> {Math.round(layout.scale*100)}%</label>
  <button onclick={()=>layout=defaults()}>{text.reset}</button>
  {#if hidden.length}
    <strong>{text.panels}:</strong>
    {#each hidden as panel (panel.key)}
      <button class="restore" aria-label={`${text.showPanel}: ${text[panel.key]}`}
        onclick={()=>show(panel.key)}>+ {text[panel.key]}</button>
    {/each}
    {#if hidden.length>1}<button class="all" onclick={()=>show()}>{text.showAll}</button>{/if}
  {/if}
</div>
<div bind:this={workspace} class={["workspace",{glow:highlighted==="workspace"}]}>
  {#each layout.panels as panel,i (panel.key)}
    <section role="group" tabindex="-1" aria-label={text[panel.key]} data-panel={panel.key} hidden={panel.hidden}
      class={{glow:highlighted===panel.key}}
      style:font-size={`${layout.scale*panel.scale}rem`}
      style:flex-basis={`max(min(100%, 16rem), calc((100% + 10px) * ${Math.min(1,panel.width*layout.scale*panel.scale)} - 10px))`}
      ondragover={e=>{if(moving)e.preventDefault();}}
      ondrop={e=>{if(moving){e.preventDefault();move(moving,i);moving=undefined;}}}>
      <header role="group" draggable="true" ondragstart={event=>{moving=panel.key;event.dataTransfer?.setData("text/plain",panel.key);}} ondragend={()=>moving=undefined}>
        <strong data-hint={text.dragPanel}>⠿ {text[panel.key]}</strong>
        <div class="controls">
          <button aria-label={text.panelBack} disabled={neighbor(layout.panels,i,-1)<0} onclick={()=>move(panel.key,neighbor(layout.panels,i,-1))}>←</button>
          <button aria-label={text.panelForward} disabled={neighbor(layout.panels,i,1)<0} onclick={()=>move(panel.key,neighbor(layout.panels,i,1))}>→</button>
          <button aria-label={text.shrink} onclick={()=>zoom(panel.key,panel.scale-.1)}>−</button>
          <button class="percent" aria-label={`${Math.round(panel.scale*100)}% · ${text.restorePanel}`} onclick={()=>zoom(panel.key,1)}>{Math.round(panel.scale*100)}%</button>
          <button aria-label={text.enlarge} onclick={()=>zoom(panel.key,panel.scale+.1)}>+</button>
          <button class="hide" aria-label={text.hide} onclick={()=>{dismiss();panel.hidden=true;save();}}>×</button>
        </div>
      </header>
      {@render children(panel.key, show)}
      <button class="resize" aria-label={text.resize} onpointerdown={e=>resize(e,panel.key)}
        onkeydown={e=>{if(["ArrowLeft","ArrowRight"].includes(e.key)){e.stopPropagation();panel.width=clamp(panel.width+(e.key==="ArrowLeft"?-.03:.03),.2,2.4);}}}>◢</button>
    </section>
  {/each}
</div>
<style>
  .workspace { flex:1; min-height:0; display:flex; flex-wrap:wrap; align-items:flex-start; align-content:flex-start; overflow:auto; overflow-anchor:none; padding:10px; gap:10px; }
  section { position:relative; box-sizing:border-box; min-width:0; background:var(--panel); padding:.75em .75em 1.5em; border:1px solid var(--panel-border); border-radius:.6rem; overflow-wrap:anywhere; }
  .glow { outline:2px solid var(--highlight); outline-offset:-2px; }
  header,.zoom { display:flex; gap:.3em; align-items:center; flex-wrap:wrap; }
  .zoom { padding-inline:.8rem; font-size:.85rem; }
  .zoom strong { margin-left:.5rem; }
  .zoom .restore { color:var(--accent); border-color:var(--accent-border); }
  .zoom .all { background:var(--accent); color:var(--on-accent); font-weight:650; }
  header { cursor:grab; user-select:none; margin-bottom:.7em; }
  header strong { margin-right:auto; }
  .controls { display:flex; gap:3px; flex-wrap:wrap; margin-left:auto; }
  .controls button { min-width:32px; min-height:32px; font-size:clamp(18px,1.15em,24px); padding:0; line-height:1; }
  .controls .percent { font-size:.85rem; min-width:48px; }
  .controls button:enabled:hover,.zoom .restore:hover { background:var(--control-hover); }
  .controls .hide:enabled:hover { background:var(--danger-hover); }
  section { padding-bottom:max(32px,1.5em); }
  section .resize { position:absolute; bottom:0; right:0; width:32px; height:32px; font-size:18px; padding:0; background:transparent; color:var(--accent); cursor:ew-resize; border:none; touch-action:none; }
  [role=tooltip] { position:fixed; z-index:100; box-sizing:border-box; width:max-content; max-width:min(320px,100vw - 16px); max-height:calc(100vh - 16px); overflow:auto; overflow-wrap:anywhere; background:var(--tooltip); color:var(--tooltip-text); padding:6px 10px; border-radius:6px; font-size:14px; box-shadow:0 2px 10px var(--tooltip-shadow); }
</style>
