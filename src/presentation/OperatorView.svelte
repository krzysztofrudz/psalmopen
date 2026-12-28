<script lang="ts">
  import { onMount } from "svelte";
  import DiagnosticsPanel from "../DiagnosticsPanel.svelte";
  import { enqueueSong, editQueue, focusAudience, loadOperator, onOperatorChanged, readOperator, sendPresentationAction, setVirtualOutput } from "../services/desktop";
  import type { OperatorBootstrap } from "../types/generated/OperatorBootstrap";
  import type { OperatorSnapshot } from "../types/generated/OperatorSnapshot";
  import type { PresentationAction } from "../types/generated/PresentationAction";
  import type { QueueEdit } from "../types/generated/QueueEdit";
  import type { Slide } from "../types/generated/Slide";
  import type { Screen } from "../types/generated/Screen";
  import { messages, type AppLanguage } from "./locale";
  import { isNewer } from "./revisions";
  import ScreenMap from "./ScreenMap.svelte";
  import Workspace from "./Workspace.svelte";
  import MeetingQueue from "./MeetingQueue.svelte";
  import SongLibrary from "./SongLibrary.svelte";
  import SlideCanvas from "./SlideCanvas.svelte";
  import PresentationControls from "./PresentationControls.svelte";

  let language = $state<AppLanguage>(localStorage.getItem("language")==="en"?"en":"pl");
  let text = $derived(messages[language]);
  let deck = $state<Slide[]>([]);
  let snapshot = $state<OperatorSnapshot>();
  let targets = $state<Screen[]>([]);
  let selected = $state<number>();
  let pending = $state(false);
  let problem = $state(false);
  let queued = $state<Slide>();
  let disposed = false;
  const preview = $derived(deck.find(s=>s.id===selected));
  const live = $derived(snapshot?.playing ? snapshot.liveSlide : undefined);
  const available = $derived(!!snapshot && !pending);
  const output = $derived(snapshot?.output ?? "stopped");
  const virtual = $derived(output==="active" || output==="opening");
  const physical = $derived(targets.filter(s=>s.role==="live"));
  const status = $derived([
    ...physical.map(s=>`${s.name} · ${s.confirmed?text.delivered:text.waiting}`),
    ...(virtual?[`${text.virtual} · ${snapshot?.confirmed?text.delivered:text.waiting}`]:[]),
  ].join(" / ") || text.off);
  $effect(()=>{document.documentElement.lang=language; localStorage.setItem("language", language);});
  function apply(next:OperatorSnapshot) {
    if(!disposed && isNewer(next,snapshot)) snapshot=next;
  }
  function update(data:OperatorBootstrap) {
    if(disposed)return;
    deck=data.deck;
    apply(data.state);
    if (!deck.some(s=>s.id===selected)) selected=deck[0]?.id;
    if (queued && !deck.some(s=>s.id===queued?.id)) queued=undefined;
  }
  async function run(task:()=>Promise<void>) {
    if(pending||disposed)return;
    pending=true;
    problem=false;
    try { await task(); }
    catch(error) {
      console.warn("Desktop action failed",error);
      problem=true;
    } finally {pending=false;}
  }
  onMount(()=>{
    let unsubscribe:(()=>Promise<void>)|undefined;
    void run(async()=>{
      const release=await onOperatorChanged(()=>{
        void readOperator().then(apply).catch(()=>{if(!disposed)problem=true;});
      });
      if(disposed)return release();
      unsubscribe=release;
      update(await loadOperator());
    });
    return ()=>{disposed=true; void unsubscribe?.();};
  });
  function action(value:PresentationAction) {
    if(available) void run(async()=>apply(await sendPresentationAction(value)));
  }
  function play(slideId:number) {action({kind:"publish",slideId});}
  function edit(value:QueueEdit) {
    void run(async()=>{
      const result=await editQueue(value);
      if(value.kind==="text"||value.kind==="rehearsal") queued=result.deck[deck.length];
      update(result);
    });
  }
  function handleShortcut(event:KeyboardEvent) {
    if(!available||event.defaultPrevented||event.repeat||event.isComposing||event.altKey||event.ctrlKey||event.metaKey||event.shiftKey)return;
    const target=event.target;
    if(target instanceof HTMLElement && (target.isContentEditable||target.closest("input,textarea,select,[data-panel=library]")))return;
    if(event.key==="Enter" && preview && !preview.omitted) {
      if(target instanceof HTMLElement && target.closest("button,a,summary"))return;
      play(preview.id);
    } else if(event.key==="ArrowLeft")action({kind:"previous"});
    else if(event.key==="ArrowRight")action({kind:"next"});
    else if(event.key.toLowerCase()==="b")action({kind:"setBlackout",enabled:!snapshot?.blackout});
    else return;
    event.preventDefault();
  }
</script>
<svelte:window onkeydown={handleShortcut}/>
<main>
  <header>
    <div class="bar">
      <strong>PsalmOpen</strong>
      <button disabled={!available} onclick={()=>edit({kind:"rehearsal"})}>{text.rehearsal}</button>
      <button disabled={!available} onclick={()=>run(async()=>apply(await setVirtualOutput(!virtual)))}>
        {text.virtual} · {virtual?text.detach:text.start}
      </button>
      {#if output==="active"}<button onclick={()=>run(focusAudience)}>{text.showAudience}</button>{/if}
      <select aria-label={text.language} bind:value={language}><option value="pl">Polski</option><option value="en">English</option></select>
      <DiagnosticsPanel messages={text}/>
    </div>
    <ScreenMap {text} {selected} bind:targets/>
    {#if problem}<div role="alert">{text.actionError} <button onclick={()=>location.reload()}>{text.retry}</button></div>{/if}
  </header>
  <Workspace {text}>
    {#snippet children(key)}
      {#if key==="library"}
        {#if queued}
          <p role="status">{text.queued}: {queued.name} <button onclick={()=>selected=queued?.id}>{text.preview}</button></p>
        {/if}
        <SongLibrary {text} {available} {edit} {action} queue={song=>run(async()=>{
          const result=await enqueueSong(song.id);
          update(result.presentation);
          queued=deck.find(s=>s.id===result.firstSlideId);
        })}/>
      {:else if key==="queue"}
        <MeetingQueue {deck} {text} {selected} live={live?.id} {available} {edit} {play} select={id=>selected=id}/>
      {:else if key==="preview"}
        <p>{text.previewOnly} · {preview?.title??"—"}</p>
        <div class="frame"><SlideCanvas slide={preview}/></div>
      {:else}
        <p>{live?.title??text.idle} · {snapshot?.blackout?text.blackedOut:status}</p>
        <div class="frame"><SlideCanvas slide={live} blackout={snapshot?.blackout}/></div>
      {/if}
    {/snippet}
  </Workspace>
  <footer>
    <div class="bar">
      <button class="primary" disabled={!available||!preview||preview.omitted} onclick={()=>preview&&play(preview.id)}>▶ {text.queuePreview}</button>
      <button disabled={!available||!live} onclick={()=>action({kind:"stop"})}>■ Stop</button>
      <PresentationControls {text} {available} {action} blackout={snapshot?.blackout??false}
        canPrevious={snapshot?.canPrevious??false} canNext={snapshot?.canNext??false}/>
    </div>
    <p role="status">{snapshot?.blackout?`${text.blackedOut} · `:""}{live?.title??text.idle} · {status}</p>
  </footer>
</main>
<style>
  :global(body){margin:0;background:#101923}
  main{display:flex;flex-direction:column;height:100dvh;color:#faf6ed;font: .94rem/1.35 system-ui,sans-serif;color-scheme:dark}
  header,footer{padding:.55rem .85rem;display:grid;gap:.45rem;background:#14202c}
  header{max-height:34vh;overflow:auto}
  .bar{display:flex;align-items:center;gap:.4rem;flex-wrap:wrap;font-size:.86rem}
  .bar strong{font-size:1.15rem;margin-right:auto}
  main :global(button),main :global(select){font:inherit;color:inherit;background:#223141;border:1px solid #485d70;border-radius:.4rem;padding:.3em .55em}
  main :global(button:enabled){cursor:pointer}
  main :global(button:disabled){opacity:.5}
  main :global(:focus-visible){outline:2px solid #83dfc8}
  main .primary{background:#83dfc8;color:#101923;font-weight:650}
  .frame{aspect-ratio:16/9}
  p{margin:.25em 0;color:#bac9d8;overflow-wrap:anywhere}
  [role=alert]{color:#ffb5a8}
</style>
