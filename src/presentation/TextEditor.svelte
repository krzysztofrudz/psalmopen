<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { saveSong } from "../services/library";
  import { previewText } from "../services/presentation";
  import type { Slide } from "../types/generated/Slide";
  import type { QueueEdit } from "../types/generated/QueueEdit";
  import type { PresentationAction } from "../types/generated/PresentationAction";
  import type { Messages } from "./locale";
  import SlideCanvas from "./SlideCanvas.svelte";
  import IconButton from "./IconButton.svelte";
  import { partLabel } from "./locale";
  import { draftTitleTooLong } from "./draftTitle";

  let { text, initial, dirty = $bindable(), available, remaining, edit, action, refresh, saveAllowed = true }: {
    text: Messages;
    initial: { title: string; body: string };
    dirty: boolean;
    available: boolean;
    remaining: number;
    edit: (edit: QueueEdit) => Promise<boolean>;
    action: (action: PresentationAction) => void;
    refresh: () => Promise<void>;
    saveAllowed?: boolean;
  } = $props();

  let title = $state(untrack(() => initial.title));
  let body = $state(untrack(() => initial.body));
  let scripture = $state(false);
  let splitOnBlankLines = $state(false);
  let full = $state(false);
  let slides = $state<Slide[]>([]);
  let index = $state(0);
  let saving = $state(false);
  let saved = $state("");
  let error = $state<"duplicateSong" | "saveSongError" | "previewError" | "titleLimit">();
  let editor: HTMLTextAreaElement;
  let disposed = false;
  const draft = $derived({title, body, scripture, splitOnBlankLines});
  const invalidTitle = $derived(draftTitleTooLong(title));
  const reason = $derived(invalidTitle ? text.titleLimit
    : !available || saving ? text.pending : !slides[index] ? text.draftNotReady : undefined);
  const draftName = $derived(`${text.draft} · ${slides[index]?.name || title.trim() || text.untitled}`);

  onMount(() => {
    editor.focus();
    return () => { disposed = true; };
  });

  $effect(() => {
    const value = draft;
    let active = true;
    slides = [];
    error = undefined;
    saved = "";
    if (invalidTitle || !value.body.trim()) return;
    const timer = setTimeout(async () => {
      try {
        const next = await previewText(value, () => active);
        if (next && active) {
          slides = next;
          index = Math.min(index, next.length - 1);
        }
      } catch (reason) {
        if (active) error = reason === "invalid-song-title" ? "titleLimit" : "previewError";
      }
    }, value.body === initial.body ? 0 : 80);
    return () => { active = false; clearTimeout(timer); };
  });

  async function save() {
    if (!saveAllowed || saving || invalidTitle || !body.trim()) return;
    saving = true;
    error = undefined;
    try {
      const song = await saveSong(title, body, splitOnBlankLines);
      if (disposed) return;
      dirty = false;
      saved = song.title;
      await refresh();
    } catch (reason) {
      if (!disposed) error = reason === "invalid-song-title" ? "titleLimit"
        : reason === "duplicate-song" ? "duplicateSong" : "saveSongError";
    } finally {
      if (!disposed) saving = false;
    }
  }
</script>

<div class="editor">
  <div class="row">
    <input type="text" disabled={saving} bind:value={title} aria-invalid={invalidTitle}
      placeholder={`${scripture ? text.reference : text.songTitle} (${text.optional})`}
      aria-label={scripture ? text.reference : text.songTitle} oninput={()=>dirty=true}/>
    <label><input type="checkbox" disabled={saving} bind:checked={scripture} onchange={()=>dirty=true}/> {text.scripture}</label>
  </div>
  <div class="row">
    <button aria-pressed={!full} onclick={()=>full=false}>{text.editText}</button>
    <button aria-pressed={full} onclick={()=>full=true}>{text.fullText}</button>
    <label><input type="checkbox" disabled={saving} bind:checked={splitOnBlankLines} onchange={()=>dirty=true}/> {text.splitOnBlankLines}</label>
    {#if !splitOnBlankLines}<small>{text.verseHint}</small>{/if}
  </div>
  <textarea hidden={full} rows="10" bind:this={editor} bind:value={body} disabled={saving}
    oninput={()=>dirty=true} aria-label={text.lyrics} placeholder={text.lyrics}></textarea>
  {#if full}<div class="full">{body}</div>{/if}
  <div class="row row-actions">
    <button disabled={!saveAllowed || saving || invalidTitle || !body.trim()} onclick={save}>{text.save}</button>
    <IconButton icon="plus" label={text.add} target={draftName}
      reason={reason ?? (remaining < slides.length ? text.queueCapacity : undefined)}
      activate={()=>void edit({kind:"text", ...draft})}/>
    <IconButton icon="play" label={text.publishDraft} target={partLabel(text, draftName, index)} {reason}
      activate={()=>action({kind:"draft", ...draft, index})}/>
  </div>
  {#if saved}<small role="status">{text.savedSong}: {saved}</small>{/if}
  {#if invalidTitle}<small role="alert">{text.titleLimit}</small>
  {:else if error}<small role="alert">{text[error]}</small>{/if}
  {#if slides.length}
    <div class="row">
      <button disabled={!index} aria-label={text.earlier} onclick={()=>index--}>←</button>
      <label>{text.slide}
        <select bind:value={index}>
          {#each slides as slide,i (slide.id)}
            <option value={i}>{i+1} / {slides.length}</option>
          {/each}
        </select>
      </label>
      <button disabled={index+1>=slides.length} aria-label={text.later} onclick={()=>index++}>→</button>
      <small>{text.previewOnly}</small>
    </div>
    <div class="frame"><SlideCanvas slide={slides[index]}/></div>
  {/if}
</div>
<style>
  .editor { display:grid; grid-template-columns:minmax(0,1fr); gap:.55em; }
  .row { display:flex; flex-wrap:wrap; align-items:center; gap:.4em; font-size:.9em; }
  .row-actions { gap:max(4px,.4em); }
  input[type=text],textarea,.full {
    box-sizing:border-box; width:100%; min-width:0; color:inherit; font:inherit;
    background:var(--field); border:1px solid var(--field-border); border-radius:.4em; padding:.6em;
  }
  input[type=text] { flex:1 1 11em; }
  textarea { resize:vertical; line-height:1.55; }
  .full { white-space:pre-wrap; overflow-wrap:anywhere; }
  .frame { aspect-ratio:16/9; }
  small { color:var(--muted); }
  [role=alert] { color:var(--error); }
</style>
