<script lang="ts">
  import { onMount } from "svelte";
  import { backupLibrary, copyReviewSong, exportSong, finishSongbook, importDetails, importSongbook,
    inspectImportSong, inspectSong, pendingSongbook, prepareSong, rebuildLibraryIndex, retryLibrary, songText, searchSongs } from "../services/desktop";
  import type { QueueEdit } from "../types/generated/QueueEdit";
  import type { PresentationAction } from "../types/generated/PresentationAction";
  import type { LiveOrigin } from "../types/generated/LiveOrigin";
  import TextEditor from "./TextEditor.svelte";
  import type { ImportSummary } from "../types/generated/ImportSummary";
  import type { ImportPreview } from "../types/generated/ImportPreview";
  import type { IncomingSong } from "../types/generated/IncomingSong";
  import type { LibraryRecovery } from "../types/generated/LibraryRecovery";
  import type { SongInspection } from "../types/generated/SongInspection";
  import type { SongMatch } from "../types/generated/SongMatch";
  import type { SongReview } from "../types/generated/SongReview";
  import type { Messages } from "./locale";
  import type { PreviewTarget } from "../types/generated/PreviewTarget";
  import type { PreviewBinding } from "../types/generated/PreviewBinding";
  import IconButton from "./IconButton.svelte";
  import { draftTitleTooLong } from "./draftTitle";
  import { currentLibraryPart } from "./playbackIdentity";
  import { arrangementLabels } from "./arrangementLabels";

  let { text, available, remaining, queue, edit, action, preview, selectedSong, liveSong, currentLabel, binding }: {
    text: Messages;
    available: boolean;
    remaining: number;
    queue: (id: string, snapshot?: string) => void;
    binding?: PreviewBinding | null;
    edit: (edit: QueueEdit) => Promise<boolean>;
    action: (action: PresentationAction) => void;
    preview: (target: PreviewTarget) => void;
    selectedSong?: string;
    liveSong?: Extract<LiveOrigin, {kind: "library"}>;
    currentLabel: string;
  } = $props();

  let picker: HTMLInputElement;
  let query = $state("");
  let songs = $state<SongMatch[]>([]);
  let hasMore = $state(false);
  let searching = $state(false);
  let importing = $state(false);
  let summary = $state<ImportSummary>();
  let staged = $state<ImportPreview>();
  let incoming = $state<IncomingSong & {existing?: string}>();
  let importCancelled = $state(false);
  let recovery = $state<LibraryRecovery | null>(null);
  let reviewOnly = $state(false);
  let inspection = $state<{song: SongMatch; contents: SongInspection}>();
  let copyTitle = $state("");
  let copyOrder = $state("");
  let reviewBusy = $state(false);
  let reviewProblem = $state<"operationError" | "invalidCopyOrder" | "titleLimit">();
  let searchFailed = $state(false);
  let editFailed = $state(false);
  let importProblem = $state<"importError" | "fileTooLarge">();
  let request = 0;
  let timer: ReturnType<typeof setTimeout>;
  let disposed = false;
  let draft = $state<{title: string; body: string}>();
  let editing = $state(false);
  let dirty = $state(false);
  let replace = $state<SongMatch | null>();
  let opening = 0;
  let preparing = $state<SongMatch>();
  let arrangement = $state("");
  const preparationLabels = $derived(arrangementLabels(preparing?.preparation?.choices ?? []));

  function prepare(song: SongMatch) {
    preparing = song;
    arrangement = "";
    reviewProblem = undefined;
  }

  function saveArrangement() {
    const song = preparing;
    if (!song?.preparation || !arrangement) return;
    void recoveryAction(async () => {
      await prepareSong(song.id, song.preparation!.revision, arrangement);
      if (disposed) return;
      preparing = undefined;
      await load();
    });
  }

  async function open(song: SongMatch | null, confirmed = false) {
    editFailed = false;
    const token = ++opening;
    if (dirty && !confirmed) { replace = song; return; }
    replace = undefined;
    try {
      const body = song ? await songText(song.id) : "";
      if (disposed || token !== opening) return;
      draft = {title: song?.title ?? "", body};
      dirty = false;
      editing = true;
    } catch {
      if (!disposed && token === opening) editFailed = true;
    }
  }

  async function load(append = false) {
    clearTimeout(timer);
    const revision = ++request;
    searching = true;
    searchFailed = false;
    try {
      const page = await searchSongs(query, append ? songs.length : 0, reviewOnly);
      if (disposed || revision !== request) return;
      songs = append ? [...songs, ...page.songs] : page.songs;
      hasMore = page.hasMore;
      recovery = page.recovery;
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
    if (importing || staged || recovery) return;
    importProblem = undefined;
    summary = undefined;
    importCancelled = false;
    if (file && file.size > 8 * 1024 * 1024) {
      importProblem = "fileTooLarge";
      return;
    }
    importing = true;
    try {
      const source = file ? new TextDecoder("utf-8", { fatal: true }).decode(await file.arrayBuffer()) : null;
      const result = await importSongbook(source);
      if (!disposed) staged = result;
    } catch (error) {
      if (disposed) return;
      if (!await restoreStage().catch(() => false) && !disposed) {
        importProblem = "importError";
        console.warn("Could not import the songbook.", error);
      }
    } finally {
      if (!disposed) importing = false;
    }
  }

  async function restoreStage() {
    const pending = await pendingSongbook();
    if (!pending || disposed) return false;
    if (!staged) staged = pending;
    return true;
  }

  async function finish(keepReview: boolean | null) {
    if (!staged || importing) return;
    const token = staged.token;
    importing = true;
    importProblem = undefined;
    try {
      const result = await finishSongbook(token, keepReview);
      if (disposed) return;
      staged = undefined;
      incoming = undefined;
      if (result) {
        summary = result;
        query = "";
        await load();
      } else importCancelled = true;
    } catch (error) {
      if (!disposed) {
        if (error === "Import is no longer staged") {
          staged = undefined;
          incoming = undefined;
          await restoreStage().catch(() => false);
        } else importProblem = "importError";
      }
    } finally { importing = false; }
  }

  async function stagePage(offset: number) {
    if (!staged || importing) return;
    importing = true;
    importProblem = undefined;
    try {
      const page = await importDetails(staged.token, offset);
      if (disposed) return;
      staged = page;
      incoming = undefined;
    }
    catch { if (!disposed) importProblem = "importError"; }
    finally { importing = false; }
  }

  async function inspectIncoming(index: number) {
    if (!staged || importing) return;
    importing = true;
    importProblem = undefined;
    try {
      const item = await inspectImportSong(staged.token, index);
      if (disposed) return;
      incoming = item;
      if (item.existingId) {
        const existing = item.existingReview
          ? (await inspectSong(item.existingId)).parts.join("\n\n")
          : await songText(item.existingId);
        if (!disposed) incoming = {...item, existing};
      }
    } catch { if (!disposed) importProblem = "importError"; }
    finally { importing = false; }
  }

  function reviewMessage(reason?: string): string {
    switch (reason) {
      case "invalidTitle": return text.invalidTitle;
      case "invalidLyrics": return text.invalidLyrics;
      case "invalidMetadata": return text.invalidMetadata;
      case "orderLimit": return text.orderLimit;
      case "orderUnresolved": return text.orderUnresolved;
      case "orderUnsupported": return text.orderUnsupported;
      case "orderInvalid": return text.orderInvalid;
      case "orderBlank": return text.orderBlank;
      case "orderMarker": return text.orderMarker;
      case "orderToken": return text.orderToken;
      case "orderConflict": return text.orderConflict;
      case "recoveryReadOnly": return text.recoveryReadOnly;
      default: return text.needsReview;
    }
  }

  async function recoveryAction(task: () => Promise<unknown>) {
    if (reviewBusy || disposed) return;
    reviewBusy = true;
    reviewProblem = undefined;
    try { await task(); }
    catch (error) {
      reviewProblem = error === "invalid-copy-order" ? "invalidCopyOrder"
        : error === "invalid-song-title" ? "titleLimit" : "operationError";
    }
    finally { reviewBusy = false; }
  }

  function inspectReview(song: SongMatch) {
    void recoveryAction(async () => {
      const contents = await inspectSong(song.id);
      if (disposed) return;
      inspection = {song, contents};
      copyTitle = song.titleExcerpt ? "" : song.title;
      copyOrder = "";
    });
  }

  function saveReviewedCopy() {
    const id = inspection?.song.id;
    if (!id || recovery || draftTitleTooLong(copyTitle)) return;
    if (copyOrder.length > 4096) { reviewProblem = "invalidCopyOrder"; return; }
    const tokens = copyOrder.split(",").map(token => token.trim());
    if (tokens.length > 512 || tokens.some(token => !/^[1-9]\d{0,3}$/.test(token))) {
      reviewProblem = "invalidCopyOrder";
      return;
    }
    void recoveryAction(async () => {
      await copyReviewSong(id, copyTitle, tokens.map(Number));
      inspection = undefined;
      reviewOnly = false;
      query = "";
      await load();
    });
  }

  function selectBook(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (file) void importBook(file);
  }

  onMount(() => {
    void load();
    void restoreStage().catch(() => undefined);
    return () => {
      disposed = true;
      clearTimeout(timer);
    };
  });
</script>

{#snippet reviewDiagnostic(review: SongReview)}
  {reviewMessage(review.reason)}{#if review.field} · {text.sourceField}: <code>{review.field}</code>{/if}
{/snippet}

<section aria-label={text.library}>
  <div class="tools">
    {#if editing}
      <button onclick={()=>{editing=false;replace=undefined;opening++;}}>← {text.library}</button>
    {:else if draft}
      <button onclick={()=>{opening++;editing=true;replace=undefined;}}>{text.editText} {dirty?"•":""}</button>
    {/if}
    <button class="new" onclick={()=>open(null)}>{text.newText}</button>
  </div>
  {#if recovery}
    <div role="alert">
      <strong>{recovery.readable ? text.recoveryReadOnly : text.recoveryUnavailable}</strong>
      <p>{recovery.path}: {recovery.detail}</p>
      <button disabled={reviewBusy} onclick={() => recoveryAction(async () => { await retryLibrary(); await load(); })}>{text.retry}</button>
      {#if recovery.readable}<button disabled={reviewBusy} onclick={() => recoveryAction(backupLibrary)}>{text.backupLibrary}</button>{/if}
    </div>
  {/if}
  {#if reviewProblem}<p role="alert">{text[reviewProblem]}</p>{/if}
  {#if preparing?.preparation}
    <div class="tools">
      <label>{text.arrangementRequired} · {preparing.title}
        <select bind:value={arrangement} disabled={reviewBusy}>
          <option value="">{text.chooseArrangement}</option>
          {#each preparing.preparation.choices as choice, index (choice.id)}
            <option value={choice.id}>{preparationLabels[index]}</option>
          {/each}
        </select>
      </label>
      <button disabled={!arrangement || reviewBusy || !!recovery} onclick={saveArrangement}>{text.save}</button>
      <button disabled={reviewBusy} onclick={() => { preparing = undefined; }}>{text.cancel}</button>
    </div>
  {/if}
  {#if replace !== undefined}
    <div role="alert">
      {text.discard}
      <button onclick={()=>replace !== undefined && open(replace,true)}>{text.discardYes}</button>
      <button onclick={()=>{opening++;replace=undefined;}}>{text.cancel}</button>
    </div>
  {/if}
  {#if editFailed}<p role="alert">{text.songReadError}</p>{/if}
  {#if draft}
    <div hidden={!editing}>
      {#key draft}
        <TextEditor {text} {available} {remaining} {action} {edit} initial={draft} bind:dirty refresh={()=>load()} saveAllowed={!recovery}/>
      {/key}
    </div>
  {/if}
  <div hidden={editing}>
  <input type="search" aria-label={text.searchSongs} placeholder={text.searchSongs}
    value={query} maxlength="128" oninput={changeQuery} />
  <div class="tools">
    <input hidden type="file" accept=".json,application/json" bind:this={picker} onchange={selectBook} />
    <button type="button" disabled={importing || !!staged || !!recovery} onclick={() => picker.click()}>{text.importBook}</button>
    <button type="button" disabled={importing || !!staged || !!recovery} onclick={() => importBook()}>{text.loadSample}</button>
    <label><input type="checkbox" bind:checked={reviewOnly} onchange={() => load()}/>{text.reviewOnly}</label>
    <button disabled={reviewBusy || !!recovery} onclick={() => recoveryAction(async () => { await rebuildLibraryIndex(); await load(); })}>{text.rebuildIndex}</button>
  </div>
  {#if importProblem}<p role="alert">{text[importProblem]}</p>{/if}
  {#if importing}<p role="status">{text.importing}</p>
  {:else if importCancelled}<p role="status">{text.importCancelled}</p>{/if}
  {#if staged}
    <section aria-label={text.importBook}>
      <dl class="import-counts">
        <div><dt>{text.readyToImport}</dt><dd>{staged.ready}</dd></div>
        <div><dt>{text.reviewRecords}</dt><dd>{staged.review}</dd></div>
        <div><dt>{text.invalid}</dt><dd>{staged.invalid}</dd></div>
        <div><dt>{text.unmappedFields}</dt><dd>{staged.unmapped}</dd></div>
      </dl>
      {#if staged.details.length}
        <details>
          <summary>{text.unmappedExamples}</summary>
          <ul>{#each staged.details as field}<li><code>{field}</code></li>{/each}</ul>
        </details>
      {/if}
      <ul>
        {#each staged.items as item (item.index)}
          <li>{item.title} · <code>Songs[{item.sourceIndex}]</code>
            {#if item.review}<small>{@render reviewDiagnostic(item.review)}</small>{/if}
            {#if item.identityConflict}<small>{text.legacyIdentityConflict}</small>{/if}
            <button disabled={importing} onclick={() => inspectIncoming(item.index)}>{text.inspectIncoming}</button>
          </li>
        {/each}
      </ul>
      {#if staged.previousOffset !== null}
        <button disabled={importing} onclick={() => stagePage(staged?.previousOffset ?? 0)}>{text.earlier}</button>
      {/if}
      {#if staged.nextOffset !== null}
        <button disabled={importing} onclick={() => stagePage(staged?.nextOffset ?? 0)}>{text.more}</button>
      {/if}
      {#if incoming}
        {#if incoming.identityConflict}<p role="status">{text.legacyIdentityConflict}</p>{/if}
        <details open>
          <summary>{text.incoming}</summary>
          {#if incoming.review}<p>{@render reviewDiagnostic(incoming.review)}</p>{/if}
          <pre>{incoming.parts.join("\n\n")}</pre>
        </details>
        {#if incoming.existing !== undefined}
          <details open><summary>{text.existing}</summary><pre>{incoming.existing}</pre></details>
        {/if}
      {/if}
      {#if staged.review}<p>{text.reviewBlocksPlayback}</p>{/if}
      <div class="tools">
        <button disabled={importing} onclick={() => finish(null)}>{text.cancel}</button>
        {#if staged.ready}<button disabled={importing || !!recovery} onclick={() => finish(false)}>{text.importReady}</button>{/if}
        {#if staged.review}<button disabled={importing || !!recovery} onclick={() => finish(true)}>{text.acceptImport}</button>{/if}
      </div>
    </section>
  {/if}
  {#if summary}
    <div role="status">
      <dl class="import-counts">
        <div><dt>{text.imported}</dt><dd>{summary.imported}</dd></div>
        <div><dt>{text.duplicates}</dt><dd>{summary.duplicates}</dd></div>
        <div><dt>{text.invalid}</dt><dd>{summary.invalid}</dd></div>
        <div><dt>{text.retainedReview}</dt><dd>{summary.retainedForReview}</dd></div>
        <div><dt>{text.skippedReview}</dt><dd>{summary.skippedReview}</dd></div>
        <div><dt>{text.unmappedFields}</dt><dd>{summary.unmapped}</dd></div>
      </dl>
      {#if summary.identityConflicts}<p>{text.legacyIdentityConflict} ({summary.identityConflicts})</p>{/if}
    </div>
  {/if}
  {#if inspection}
    <section aria-label={text.inspectReview}>
      <h3>{inspection.song.title}</h3>
      <p>{@render reviewDiagnostic(inspection.contents.review)}</p>
      <ol>
        {#each inspection.contents.parts as part}
          <li><pre>{part}</pre></li>
        {/each}
      </ol>
      <div class="tools">
        <button disabled={reviewBusy} onclick={() => recoveryAction(() => exportSong(inspection!.song.id))}>{text.exportOriginal}</button>
        <button onclick={() => { inspection = undefined; }}>{text.cancel}</button>
      </div>
      {#if !recovery && inspection.contents.parts.length}
        <label>{text.songTitle} <input bind:value={copyTitle}></label>
        <label>{text.partsOrder} <input bind:value={copyOrder} placeholder="1, 2, 1"></label>
        {#if draftTitleTooLong(copyTitle)}<p role="alert">{text.titleLimit}</p>{/if}
        <button disabled={reviewBusy || !copyTitle.trim() || draftTitleTooLong(copyTitle) || !copyOrder.trim()} onclick={saveReviewedCopy}>{text.createPersonalCopy}</button>
      {/if}
    </section>
  {/if}
  {#if searchFailed}
    <p role="alert">{text.searchError}</p>
    <button type="button" onclick={() => load()}>{text.retry}</button>
  {:else if !songs.length}
    <p role="status">{searching ? text.searching : text.noSongs}</p>
  {:else}
    <ul aria-busy={searching} aria-label={text.library}>
      {#each songs as song (song.id)}
        {const name = $derived(`${song.title} · ${song.book}${song.number ? ` · ${song.number}` : ""}`)}
        {const held = $derived(song.review?.state === "order_review" && !recovery)}
        {const accepted = $derived(held && binding?.identity.songId === song.id ? binding.snapshot : undefined)}
        {const inspect = () => held ? preview({kind:"review", songId:song.id, index:0}) : song.review ? inspectReview(song)
          : song.preparation ? prepare(song) : preview({kind:"library", songId:song.id, index:0})}
        {const reason = $derived(searching ? text.searching : !available ? text.pending : undefined)}
        {const currentPart = $derived(currentLibraryPart(song.playback, liveSong))}
        <li class="cue-row" aria-current={currentPart !== undefined ? "true" : undefined}>
          <div class="action-row">
            <button type="button" class="row-title" disabled={searching} aria-pressed={song.id === selectedSong} onclick={inspect}>
              <strong>{song.title}{song.titleExcerpt ? ` (${text.excerpt})` : ""}</strong>
              <small>{song.number ? `${song.number} · ` : ""}{song.book}{song.author ? ` · ${song.author}` : ""}</small>
              {#if held}<small class="row-preview">{accepted ? text.preview : text.confirmOrder}</small>
              {:else if song.review}<small class="row-preview">{text.legacyReview} · {reviewMessage(song.review.reason)}</small>
              {:else if song.preparation}<small class="row-preview">{text.arrangementRequired}</small>
              {:else if song.id === selectedSong}<small class="row-preview">{text.preview}</small>{/if}
            </button>
            <div class="row-actions">
              <IconButton icon="eye" label={held ? text.showPreview : song.review ? text.inspectReview : song.preparation ? text.chooseArrangement : text.showPreview} target={name} reason={searching ? text.searching : undefined} activate={inspect}/>
              {#if held}
                {#if accepted}
                  <IconButton icon="plus" label={text.add} target={name} reason={reason ?? (!remaining ? text.queueFull : undefined)} activate={() => queue(song.id, accepted)}/>
                {/if}
                <button disabled={reviewBusy || searching} onclick={()=>inspectReview(song)}>{text.reviewDetails}</button>
              {/if}
              {#if song.playback}
                <IconButton icon="plus" label={text.add} target={name} reason={reason ?? (!remaining ? text.queueFull : undefined)} activate={() => queue(song.id)}/>
                <IconButton icon="play" label={text.playSong} target={name} {reason} activate={() => action({kind:"library", songId:song.id, index:0})}/>
                <IconButton icon="pencil" label={text.editCopy} target={name} reason={searching ? text.searching : undefined} activate={() => open(song)}/>
              {/if}
            </div>
          </div>
          {#if currentPart !== undefined}<small class="row-current">{currentLabel} · {text.part} {currentPart + 1}</small>{/if}
        </li>
      {/each}
      {#if hasMore}<li><button type="button" disabled={searching} onclick={() => load(true)}>{text.more}</button></li>{/if}
    </ul>
  {/if}
  </div>
</section>

<style>
  section { min-width: 0; border-bottom: 1px solid var(--divider); margin-bottom: .85rem; padding-bottom: .85rem; }
  input:not([type="file"]):not([type="checkbox"]) {
    box-sizing: border-box; width: 100%; padding: .5rem; border: 1px solid var(--field-border); border-radius: .35rem;
    background: var(--field); color: var(--text); font: inherit;
  }
  .tools { display: flex; flex-wrap: wrap; gap: .35em; margin: .45em 0; }
  .tools button, li button { font-size: .9em; }
  .tools .new { color: var(--accent); }
  .import-counts { margin: .5rem 0; font-size: .84rem; }
  .import-counts div { display: flex; justify-content: space-between; gap: .75rem; }
  .import-counts dd { margin: 0; font-variant-numeric: tabular-nums; }
  ul { margin: .55rem 0 0; padding: 0; max-height: 13rem; overflow: auto; list-style-type: none; }
  li + li { border-top: 1px solid var(--divider); }
  small { display: block; color: var(--muted); }
  code { overflow-wrap: anywhere; }
  pre { margin: .4rem 0; max-height: 12rem; white-space: pre-wrap; overflow-wrap: anywhere; overflow: auto; }
  p { margin: .5rem 0 0; font-size: .84rem; }
  [role="alert"] { color: var(--error); }
</style>
