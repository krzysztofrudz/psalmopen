<script lang="ts">
  import { onMount } from "svelte";
  import { importSongbook, songText, searchSongs } from "../services/desktop";
  import type { QueueEdit } from "../types/generated/QueueEdit";
  import type { PresentationAction } from "../types/generated/PresentationAction";
  import TextEditor from "./TextEditor.svelte";
  import type { ImportSummary } from "../types/generated/ImportSummary";
  import type { SongMatch } from "../types/generated/SongMatch";
  import type { Messages } from "./locale";

  let { text, available, queue, edit, action }: {
    text: Messages;
    available: boolean;
    queue: (song: SongMatch) => void;
    edit: (edit: QueueEdit) => void;
    action: (action: PresentationAction) => void;
  } = $props();

  let picker: HTMLInputElement;
  let query = $state("");
  let songs = $state<SongMatch[]>([]);
  let hasMore = $state(false);
  let searching = $state(false);
  let importing = $state(false);
  let summary = $state<ImportSummary>();
  let searchFailed = $state(false);
  let importProblem = $state<"importError" | "fileTooLarge">();
  let request = 0;
  let timer: ReturnType<typeof setTimeout>;
  let disposed = false;
  let draft = $state<{title: string; body: string}>();
  let editing = $state(false);
  let dirty = $state(false);
  let replace = $state<SongMatch | null>();
  let opening = 0;

  async function open(song: SongMatch | null, confirmed = false) {
    if (dirty && !confirmed) { replace = song; return; }
    replace = undefined;
    const token = ++opening;
    try {
      const body = song ? await songText(song.id) : "";
      if (disposed || token !== opening) return;
      draft = {title: song?.title ?? "", body};
      dirty = false;
      editing = true;
    } catch {
      if (!disposed && token === opening) searchFailed = true;
    }
  }

  async function load(append = false) {
    clearTimeout(timer);
    const revision = ++request;
    searching = true;
    searchFailed = false;
    try {
      const page = await searchSongs(query, append ? songs.length : 0);
      if (disposed || revision !== request) return;
      songs = append ? [...songs, ...page.songs] : page.songs;
      hasMore = page.hasMore;
    } catch (error) {
      if (disposed || revision !== request) return;
      searchFailed = true;
      console.warn("Could not search the song library.", error);
    } finally {
      if (!disposed && revision === request) searching = false;
    }
  }

  function changeQuery(event: Event) {
    query = (event.currentTarget as HTMLInputElement).value;
    request++;
    searching = true;
    clearTimeout(timer);
    timer = setTimeout(() => { void load(); }, 120);
  }

  async function importBook(file?: File) {
    if (importing) return;
    importProblem = undefined;
    summary = undefined;
    if (file && file.size > 8 * 1024 * 1024) {
      importProblem = "fileTooLarge";
      return;
    }
    importing = true;
    try {
      const source = file ? new TextDecoder("utf-8", { fatal: true }).decode(await file.arrayBuffer()) : null;
      const result = await importSongbook(source);
      if (disposed) return;
      summary = result;
      query = "";
      await load();
    } catch (error) {
      if (disposed) return;
      importProblem = "importError";
      console.warn("Could not import the songbook.", error);
    } finally {
      if (!disposed) importing = false;
    }
  }

  function selectBook(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (file) void importBook(file);
  }

  onMount(() => {
    void load();
    return () => {
      disposed = true;
      clearTimeout(timer);
    };
  });
</script>

<section aria-label={text.library}>
  <div class="tools">
    {#if editing}
      <button onclick={()=>{editing=false;replace=undefined;}}>← {text.library}</button>
    {:else if draft}
      <button onclick={()=>{opening++;editing=true;replace=undefined;}}>{text.editText} {dirty?"•":""}</button>
    {/if}
    <button class="new" onclick={()=>open(null)}>+ {text.newText}</button>
  </div>
  {#if replace !== undefined}
    <div role="alert">
      {text.discard}
      <button onclick={()=>replace !== undefined && open(replace,true)}>{text.discardYes}</button>
      <button onclick={()=>replace=undefined}>{text.cancel}</button>
    </div>
  {/if}
  {#if draft}
    <div hidden={!editing}>
      {#key draft}
        <TextEditor {text} {available} {action} {edit} initial={draft} bind:dirty refresh={()=>load()}/>
      {/key}
    </div>
  {/if}
  <div hidden={editing}>
  <input type="search" aria-label={text.searchSongs} placeholder={text.searchSongs}
    value={query} maxlength="128" oninput={changeQuery} />
  <div class="tools">
    <input hidden type="file" accept=".json,application/json" bind:this={picker} onchange={selectBook} />
    <button type="button" disabled={importing} onclick={() => picker.click()}>{text.importBook}</button>
    <button type="button" disabled={importing} onclick={() => importBook()}>{text.loadSample}</button>
  </div>
  {#if importProblem}<p role="alert">{text[importProblem]}</p>{/if}
  {#if importing}<p role="status">{text.importing}</p>{/if}
  {#if summary}
    <p role="status">
      {text.imported}: {summary.imported} · {text.duplicates}: {summary.duplicates}
      {#if summary.invalid} · {text.invalid}: {summary.invalid}{/if}
      {#if summary.orderFallbacks}<br />{text.orderFallbacks}: {summary.orderFallbacks}{/if}
    </p>
  {/if}
  {#if searchFailed}
    <p role="alert">{text.searchError}</p>
    <button type="button" onclick={() => load()}>{text.retry}</button>
  {:else if !songs.length}
    <p role="status">{searching ? text.searching : text.noSongs}</p>
  {:else}
    <ul aria-busy={searching} aria-label={text.library}>
      {#each songs as song (song.id)}
        <li>
          <button type="button" class="identity" disabled={searching} onclick={()=>open(song)}>
            <strong>{song.title}</strong>
            <small>{song.number ? `${song.number} · ` : ""}{song.book}{song.author ? ` · ${song.author}` : ""}</small>
          </button>
          <button type="button" aria-label={`${text.queueSong}: ${song.title}`}
            disabled={!available || searching} onclick={() => queue(song)}>{text.queueSong}</button>
        </li>
      {/each}
      {#if hasMore}<li><button type="button" disabled={searching} onclick={() => load(true)}>{text.more}</button></li>{/if}
    </ul>
  {/if}
  </div>
</section>

<style>
  section { min-width: 0; border-bottom: 1px solid var(--divider); margin-bottom: .85rem; padding-bottom: .85rem; }
  input:not([type="file"]) {
    box-sizing: border-box; width: 100%; padding: .5rem; border: 1px solid var(--field-border); border-radius: .35rem;
    background: var(--field); color: var(--text); font: inherit;
  }
  .tools { display: flex; flex-wrap: wrap; gap: .35em; margin: .45em 0; }
  .tools button, li button { font-size: .9em; }
  .tools .new { color: var(--accent); }
  ul { margin: .55rem 0 0; padding: 0; max-height: 13rem; overflow: auto; list-style-type: none; }
  li { padding: .45rem 0; display: flex; justify-content: space-between; align-items: center; gap: .55rem; }
  li + li { border-top: 1px solid var(--divider); }
  li button { flex-shrink: 0; }
  li .identity { flex: 1; min-width: 0; overflow-wrap: anywhere; text-align:left; background:transparent; border-color:transparent; }
  li .identity:hover { background:var(--control); }
  small { display: block; color: var(--muted); }
  p { margin: .5rem 0 0; font-size: .84rem; }
  [role="alert"] { color: var(--error); }
</style>
