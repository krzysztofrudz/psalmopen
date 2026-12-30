<script lang="ts">
  import { onMount, tick } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import DiagnosticsPanel from "../DiagnosticsPanel.svelte";
  import { enqueueSong, editQueue, focusAudience, loadOperator, onOperatorChanged, readOperator, selectPreview,
    sendPresentationAction, setVirtualOutput } from "../services/desktop";
  import type { OperatorBootstrap } from "../types/generated/OperatorBootstrap";
  import type { OperatorSnapshot } from "../types/generated/OperatorSnapshot";
  import type { PresentationAction } from "../types/generated/PresentationAction";
  import type { QueueEdit } from "../types/generated/QueueEdit";
  import type { Slide } from "../types/generated/Slide";
  import type { Screen } from "../types/generated/Screen";
  import type { PreviewState } from "../types/generated/PreviewState";
  import type { PreviewTarget } from "../types/generated/PreviewTarget";
  import { messages, partLabel, type AppLanguage, type Messages } from "./locale";
  import { isNewer } from "./revisions";
  import ScreenMap from "./ScreenMap.svelte";
  import Workspace from "./Workspace.svelte";
  import MeetingQueue from "./MeetingQueue.svelte";
  import SongLibrary from "./SongLibrary.svelte";
  import ProjectionMonitor from "./ProjectionMonitor.svelte";
  import PresentationControls from "./PresentationControls.svelte";
  import SlideList from "./SlideList.svelte";
  import IconButton from "./IconButton.svelte";
  import { delivery } from "./delivery";

  let language = $state<AppLanguage>(localStorage.getItem("language")==="en"?"en":"pl");
  const themeKey = "psalmopen.theme";
  const savedTheme = localStorage.getItem(themeKey);
  let theme = $state<"light" | "dark" | "system">(
    savedTheme === "light" || savedTheme === "system" ? savedTheme : "dark"
  );
  const systemLight = new MediaQuery("(prefers-color-scheme: light)");
  const palette = $derived(theme === "system" ? (systemLight.current ? "light" : "dark") : theme);
  $effect(() => { localStorage.setItem(themeKey, theme); });
  let text = $derived(messages[language]);
  let deck = $state<Slide[]>([]);
  let snapshot = $state<OperatorSnapshot>();
  let targets = $state<Screen[]>([]);
  let screensUnknown = $state(true);
  let staged = $state<PreviewState>();
  let remaining = $state(0);
  let previewLoading = $state(false);
  let previewProblem = $state<keyof Messages>();
  let previewRequest = 0;
  let deckRevision: {revision: string} | undefined;
  let pending = $state(false);
  let libraryPlaying = $state(false);
  let maskPending = $state(false);
  let stopPending = $state(false);
  let recovering = $state(false);
  let recoveryNeeded = $state(false);
  let ready = $state(false);
  let problem = $state<keyof Messages>();
  let queued = $state<Slide>();
  let disposed = false;
  let unsubscribe: (()=>Promise<void>) | undefined;
  let previewHeading = $state<HTMLHeadingElement>();
  const previewTarget = $derived(staged?.target);
  const selected = $derived(previewTarget?.kind === "queue" ? previewTarget.slideId : undefined);
  const stored = $derived(previewTarget?.kind === "library" ? previewTarget : undefined);
  const preview = $derived(stored ? staged?.slides[stored.index] : deck.find(slide=>slide.id===selected));
  const live = $derived(snapshot?.playing ? snapshot.liveSlide : undefined);
  const origin = $derived(snapshot?.playing ? snapshot.liveOrigin : undefined);
  const liveQueueId = $derived(origin?.kind === "queue" ? origin.slideId : undefined);
  const liveSong = $derived(origin?.kind === "library" ? origin : undefined);
  const available = $derived(ready && !pending && !stopPending && !maskPending && !recovering && !recoveryNeeded);
  const pendingReason = $derived(available ? undefined : ready ? text.pending : text.connecting);
  const canStop = $derived(!stopPending && (available && !!live || libraryPlaying || maskPending && !!live));
  const canMask = $derived(!maskPending && (available || libraryPlaying));
  const previewReason = $derived(previewLoading ? text.previewLoading
    : !preview ? text.noPreview : preview.omitted ? text.previewSkipped : pendingReason);
  const output = $derived(snapshot?.output ?? "stopped");
  const virtual = $derived(output==="active" || output==="opening");
  const deliveryState = $derived(delivery(snapshot, targets, screensUnknown, text.virtual));
  const currentLabel = $derived(deliveryState.state === "onAir" ? text.onAir : text.current);
  const queueTitle = (slide: Slide) => {
    const entries = [...new Set(deck.map(item=>item.entry))];
    const part = deck.filter(item=>item.entry===slide.entry).findIndex(item=>item.id===slide.id);
    return partLabel(text, `${text.entry} ${entries.indexOf(slide.entry)+1} · ${slide.name}`, part);
  };
  const previewTitle = $derived(preview ? stored ? partLabel(text, preview.name, stored.index) : queueTitle(preview) : "—");
  const liveTitle = $derived.by(()=>{
    if (!live || !origin) return text.idle;
    switch (origin.kind) {
      case "queue": return deck.some(slide=>slide.id===origin.slideId) ? queueTitle(live) : live.title;
      case "library": return partLabel(text, `${text.library} · ${live.name}`, origin.index);
      case "draft": return partLabel(text, `${text.draft} · ${live.name}`, origin.index);
      case "removed": return `${text.removed} · ${live.title}`;
    }
  });
  const status = $derived([
    ...(live ? [liveTitle] : []),
    text[deliveryState.state],
    ...(snapshot?.blackout && !live ? [text.blackedOut] : []),
    ...deliveryState.targets.map(target=>`${target.name}: ${
      target.receipt === "delivered" && !live ? text.idle
        : target.receipt === "delivered" && snapshot?.blackout ? text.blackedOut : text[target.receipt]}`),
  ].join(" · "));
  $effect(()=>{document.documentElement.lang=language; localStorage.setItem("language", language);});
  function apply(next:OperatorSnapshot) {
    if(!disposed && isNewer(next,snapshot)) snapshot=next;
  }
  function applyPreview(next:PreviewState) {
    if (!disposed && isNewer(next,staged)) staged=next;
  }
  function update(data:OperatorBootstrap) {
    if(disposed)return;
    if (isNewer(data.state, deckRevision)) {
      deck=data.deck;
      deckRevision=data.state;
      remaining=data.remainingCapacity;
      if (queued && !deck.some(s=>s.id===queued?.id)) queued=undefined;
    }
    apply(data.state);
    applyPreview(data.preview);
  }
  function knownError(error: unknown): keyof Messages | undefined {
    switch (error) {
      case "Cannot read stored song": return "songReadError";
      case "Invalid stored song": return "invalidStoredSong";
      case "Unknown slide": case "Unknown entry": case "Unknown library slide": case "Unknown part":
      case "Part omitted": case "Different entries": return "badTarget";
      case "Invalid text": case "Too many slides": return "previewError";
      case "Queue full": case "Slide limit reached": return "queueCapacity";
      default: return undefined;
    }
  }
  async function recover() {
    if (recovering || disposed) return;
    recovering = true;
    try {
      if (!unsubscribe) {
        const release = await onOperatorChanged(()=>{
          void readOperator().then(apply).catch(()=>{if(!disposed)problem="connectionError";});
        });
        if (disposed) { await release(); return; }
        unsubscribe = release;
      }
      update(await loadOperator());
      recoveryNeeded = false;
      ready = true;
    } catch {
      if (!disposed) {
        recoveryNeeded = true;
        problem = "connectionError";
      }
    } finally { recovering = false; }
  }
  async function failure(error: unknown) {
    if (disposed) return;
    const known = knownError(error);
    problem = known ?? "actionError";
    if (!known) {
      recoveryNeeded = true;
      await recover();
    }
  }
  async function run(task:()=>Promise<void>, library = false) {
    if(!available || disposed) return false;
    pending=true;
    libraryPlaying=library;
    problem=undefined;
    try { await task(); return !disposed; }
    catch(error) { await failure(error); return false; }
    finally {pending=false;libraryPlaying=false;}
  }
  onMount(()=>{
    void recover();
    return ()=>{disposed=true; void unsubscribe?.();};
  });
  async function emergency(value: Extract<PresentationAction, {kind:"stop"|"setBlackout"}>) {
    const stop = value.kind === "stop";
    if (disposed || (stop ? !canStop : !canMask)) return;
    if (stop) stopPending = true;
    else maskPending = true;
    problem = undefined;
    try { apply(await sendPresentationAction(value)); }
    catch (error) { await failure(error); }
    finally {
      if (stop) stopPending = false;
      else maskPending = false;
    }
  }
  function action(value:PresentationAction) {
    if (value.kind === "stop" || value.kind === "setBlackout") void emergency(value);
    else void run(async()=>apply(await sendPresentationAction(value)), value.kind === "library");
  }
  function play(slideId:number) {action({kind:"publish",slideId});}
  function publishPreview() {
    if (previewReason || !previewTarget) return;
    action(previewTarget.kind === "queue"
      ? {kind:"publish", slideId:previewTarget.slideId}
      : {kind:"library", songId:previewTarget.songId, index:previewTarget.index});
  }
  async function openPreview(target:PreviewTarget, reveal:()=>Promise<void>) {
    if (!ready || disposed) return;
    const request = ++previewRequest;
    const active = document.activeElement;
    previewLoading = true;
    previewProblem = undefined;
    try {
      const state = await selectPreview(target);
      if (state) applyPreview(state);
      if (!state || request !== previewRequest || state.revision !== staged?.revision || disposed) return;
      await reveal();
      await tick();
      if (!disposed && request === previewRequest && active && !active.isConnected && document.activeElement === document.body) {
        previewHeading?.focus();
      }
    } catch (error) {
      if (!disposed && request === previewRequest) {
        previewProblem = knownError(error) ?? "actionError";
        if (!knownError(error)) await recover();
      }
    } finally {
      if (request === previewRequest && !disposed) previewLoading = false;
    }
  }
  function edit(value:QueueEdit) {
    return run(async()=>{
      const result=await editQueue(value);
      if (!disposed && (value.kind==="text"||value.kind==="rehearsal")) queued=result.deck[deck.length];
      update(result);
    });
  }
  function handleShortcut(event:KeyboardEvent) {
    if(event.defaultPrevented||event.repeat||event.isComposing||event.altKey||event.ctrlKey||event.metaKey||event.shiftKey)return;
    const target=event.target;
    if(target instanceof Element && (target.closest("input,textarea,select,[data-panel=library]")
      || target instanceof HTMLElement && target.isContentEditable)) return;
    if(event.key==="Enter" && !previewReason && !(target instanceof Element && target.closest("button,a,summary"))) publishPreview();
    else if(event.key==="ArrowLeft" && available && snapshot?.canPrevious)action({kind:"previous"});
    else if(event.key==="ArrowRight" && available && snapshot?.canNext)action({kind:"next"});
    else if(event.key.toLowerCase()==="b" && canMask)action({kind:"setBlackout",enabled:!snapshot?.blackout});
    else return;
    event.preventDefault();
  }
</script>
{#snippet previewButton()}
  <IconButton icon="play" label={text.publish} target={previewTitle} reason={previewReason} activate={publishPreview}/>
{/snippet}
<svelte:window onkeydown={handleShortcut} onkeydowncapture={event=>{
  if(event.repeat && (event.key==="Enter" || event.key===" ") &&
    event.target instanceof Element && event.target.closest("button")) event.preventDefault();
}}/>
<main data-theme={palette}>
  <header>
    <div class="bar">
      <strong>PsalmOpen</strong>
      <button disabled={!available} onclick={()=>edit({kind:"rehearsal"})}>{text.rehearsal}</button>
      <button disabled={!available} onclick={()=>run(async()=>apply(await setVirtualOutput(!virtual)))}>
        {text.virtual} · {virtual?text.detach:text.start}
      </button>
      {#if output==="active"}<button onclick={()=>run(focusAudience)}>{text.showAudience}</button>{/if}
      <label>{text.theme}
        <select bind:value={theme}>
          <option value="light">{text.light}</option>
          <option value="dark">{text.dark}</option>
          <option value="system">{text.system}</option>
        </select>
      </label>
      <select aria-label={text.language} bind:value={language}><option value="pl">Polski</option><option value="en">English</option></select>
      <DiagnosticsPanel messages={text}/>
    </div>
    <ScreenMap {text} frame={snapshot?.frameRevision} previewFrame={staged?.revision} blackedOut={snapshot?.blackout ?? false}
      playing={!!live} bind:targets bind:unknown={screensUnknown}/>
    {#if problem || previewProblem}
      <div role="alert">
        {text[problem ?? previewProblem ?? "actionError"]}
        {#if recoveryNeeded}<button disabled={recovering} onclick={()=>{problem=undefined;void recover();}}>{text.retry}</button>{/if}
      </div>
    {/if}
  </header>
  <Workspace {text}>
    {#snippet children(key, showPanel)}
      {const inspect = (target: PreviewTarget)=>void openPreview(target, ()=>showPanel("preview"))}
      {const inspectQueue = (id: number)=>inspect({kind:"queue", slideId:id})}
      {#if key==="library"}
        {#if queued}
          {const added = $derived(queued)}
          <div class="action-row">
            <p role="status">{text.queued}: {added.name} · {text.queuedOnly}</p>
            <IconButton icon="eye" label={text.previewQueued} target={added.name} activate={()=>inspectQueue(added.id)}/>
          </div>
        {/if}
        <SongLibrary {text} {available} {remaining} {edit} {action} preview={inspect}
          selectedSong={stored?.songId} currentSong={liveSong?.songId} currentPart={liveSong?.index}
          {currentLabel} queue={song=>void run(async()=>{
          const result=await enqueueSong(song.id);
          update(result.presentation);
          if (!disposed) queued=deck.find(s=>s.id===result.firstSlideId);
        })}/>
      {:else if key==="queue"}
        <MeetingQueue {deck} {text} {selected} live={liveQueueId} {currentLabel} {available} {remaining}
          {edit} {play} openPreview={inspectQueue}/>
      {:else if key==="preview"}
        <div class="bar">
          <h2 tabindex="-1" bind:this={previewHeading}>{text.previewOnly} · {previewTitle}</h2>
          {@render previewButton()}
        </div>
        {#if previewLoading || !preview || preview.omitted}
          <p role="status">{previewLoading ? text.previewLoading : preview?.omitted ? text.previewSkipped : text.noPreview}</p>
        {/if}
        <ProjectionMonitor screens={targets} panel="preview" {virtual} screenLabel={text.screens}
          virtualLabel={text.virtual} slide={preview}/>
        {#if stored && staged}
          {const song = $derived(stored)}
          <SlideList slides={staged.slides} {text} selected={song.index}
            live={liveSong?.songId === song.songId ? liveSong.index : undefined} liveLabel={currentLabel}
            playReason={pendingReason}
            select={index=>inspect({kind:"library",songId:song.songId,index})}
            play={index=>action({kind:"library",songId:song.songId,index})}/>
        {/if}
      {:else}
        <p>{status}</p>
        <ProjectionMonitor screens={targets} panel="live" {virtual} screenLabel={text.screens}
          virtualLabel={text.virtual} slide={live} blackout={snapshot?.blackout}/>
      {/if}
    {/snippet}
  </Workspace>
  <footer>
    <div class="bar">
      {@render previewButton()}
      <button disabled={!canStop} onclick={()=>action({kind:"stop"})}>■ {text.stop}</button>
      <PresentationControls {text} {available} {canMask} {action} blackout={snapshot?.blackout??false}
        canPrevious={snapshot?.canPrevious??false} canNext={snapshot?.canNext??false}/>
    </div>
    <p role="status">{status}</p>
  </footer>
</main>
<style>
  :global(body){margin:0}
  main{display:flex;flex-direction:column;height:100dvh;background:var(--workspace);color:var(--text);font: .94rem/1.35 system-ui,sans-serif}
  header,footer{padding:.55rem .85rem;display:grid;gap:.45rem;background:var(--toolbar)}
  label{white-space:nowrap}
  header{max-height:34vh;overflow:auto}
  .bar{display:flex;align-items:center;gap:max(4px,.4rem);flex-wrap:wrap;font-size:.86rem}
  .bar strong{font-size:1.15rem;margin-right:auto}
  main :global(button),main :global(select){font:inherit;color:inherit;background:var(--control);border:1px solid var(--control-border);border-radius:.4rem;padding:.3em .55em}
  main :global(button[aria-pressed=true]){background:var(--selected);color:var(--accent);border-color:var(--accent)}
  main[data-theme=light] :global(input){accent-color:var(--accent)}
  main[data-theme=light] :global(::placeholder){color:var(--muted);opacity:1}
  main :global(button:enabled){cursor:pointer}
  main :global(button:disabled){opacity:.5}
  main :global(:focus-visible){outline:2px solid var(--accent)}
  h2{flex:1 1 7em;min-width:0;margin:0;font:inherit;overflow-wrap:anywhere}
  p{margin:.25em 0;color:var(--muted);overflow-wrap:anywhere}
  [role=alert]{color:var(--error)}
</style>
