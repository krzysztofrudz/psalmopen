<script lang="ts">
  import { tick } from "svelte";
  import type { Slide } from "../types/generated/Slide";
  import type { QueueEdit } from "../types/generated/QueueEdit";
  import { partLabel, type Messages } from "./locale";
  import IconButton from "./IconButton.svelte";
  import { queueGroups, acceptsDrop, type QueuePosition } from "./queue-rows";

  let {deck, text, selected, live, currentLabel, available, remaining, openPreview, play, edit}: {
    deck: Slide[];
    text: Messages;
    selected?: number;
    live?: number;
    currentLabel: string;
    available: boolean;
    remaining: number;
    openPreview: (id: number) => void;
    play: (id: number) => void;
    edit: (edit: QueueEdit) => Promise<boolean>;
  } = $props();

  const groups = $derived(queueGroups(deck, selected, live));
  const pending = $derived(available ? undefined : text.pending);
  let root: HTMLDivElement;
  let drag = $state<QueuePosition>();
  let over = $state<string>();
  let dragged = false;
  const key = (position: QueuePosition) => position.whole ? `entry-${position.entry}` : `slide-${position.id}`;
  const entryPosition = (first: Slide): QueuePosition => ({id:first.id, entry:first.entry, whole:true});
  const slidePosition = (part: Slide): QueuePosition => ({id:part.id, entry:part.entry, whole:false});

  async function reorder(from: QueuePosition, to: QueuePosition | undefined, control: string, active: Element | null) {
    if (!available || !acceptsDrop(from, to)) return;
    if (!await edit({kind:"move", id:from.id, target:to.id, whole:from.whole})) return;
    await tick();
    if (document.activeElement === active || document.activeElement === document.body) {
      root.querySelector<HTMLElement>(`[data-cue="${key(from)}"] > .action-row [data-icon="${control}"]`)?.focus();
    }
  }
  function grab(event: DragEvent, position: QueuePosition) {
    event.stopPropagation();
    if (!available) { event.preventDefault(); return; }
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = "move";
      event.dataTransfer.setData("text/plain", String(position.id));
    }
    drag = position;
    dragged = true;
  }
  function clearDrag() { drag = undefined; over = undefined; }
  function hover(event: DragEvent, position: QueuePosition) {
    if (!drag) return;
    event.stopPropagation();
    if (!available || !acceptsDrop(drag, position)) { over = undefined; return; }
    event.preventDefault();
    over = key(position);
  }
  function drop(event: DragEvent, position: QueuePosition) {
    if (!drag) return;
    event.stopPropagation();
    if (acceptsDrop(drag, position)) {
      event.preventDefault();
      void reorder(drag, position, "grip", document.activeElement);
    }
    clearDrag();
  }
  async function remove(entry: number, index: number, row: HTMLElement | null) {
    const active = document.activeElement;
    const restoreFocus = row?.contains(active);
    if (!await edit({kind:"remove", entry})) return;
    await tick();
    if (restoreFocus && document.activeElement === document.body) {
      const next = groups[Math.min(index, groups.length - 1)];
      const target = next
        ? root.querySelector<HTMLElement>(`[data-cue="entry-${next.first.entry}"] > .action-row .row-title`)
        : root.querySelector<HTMLElement>("[data-empty-queue]");
      target?.focus();
    }
  }
  function guardClick(event: MouseEvent) {
    if (dragged && event.detail !== 0) {
      event.preventDefault();
      event.stopPropagation();
      dragged = false;
    }
  }
</script>

{#snippet grip(position: QueuePosition, earlier: QueuePosition | undefined, later: QueuePosition | undefined, name: string)}
  <IconButton icon="grip" label={text.reorder} target={name} reason={pending ?? (!earlier && !later ? text.noMove : undefined)}
    dragStart={event=>grab(event,position)} dragEnd={clearDrag}
    move={direction=>void reorder(position, direction < 0 ? earlier : later, "grip", document.activeElement)}/>
{/snippet}

{#snippet arrows(position: QueuePosition, earlier: QueuePosition | undefined, later: QueuePosition | undefined, name: string)}
  <IconButton icon="up" label={text.earlier} target={name} reason={pending ?? (!earlier ? text.moveBoundary : undefined)}
    activate={event=>void reorder(position, earlier, "up", event.currentTarget as HTMLElement)}/>
  <IconButton icon="down" label={text.later} target={name} reason={pending ?? (!later ? text.moveBoundary : undefined)}
    activate={event=>void reorder(position, later, "down", event.currentTarget as HTMLElement)}/>
{/snippet}

<svelte:window onkeydown={event=>{if(event.key==="Escape")clearDrag();}}
  ondragend={clearDrag}/>
<div bind:this={root} onclickcapture={guardClick} onpointerdowncapture={()=>{dragged=false;}}>
  {#if !groups.length}<p data-empty-queue tabindex="-1">{text.emptyQueue}</p>{/if}
  <ol>
    {#each groups as {group, first, current, chosen, preview, firstIncluded}, i (first.entry)}
      {const position = $derived(entryPosition(first))}
      {const earlier = $derived(i > 0 ? entryPosition(groups[i-1].first) : undefined)}
      {const later = $derived(i + 1 < groups.length ? entryPosition(groups[i+1].first) : undefined)}
      {const name = $derived(`${text.entry} ${i+1} · ${first.name}`)}
      <li class={["cue-row", {target:over === key(position)}]} aria-current={current ? "true" : undefined}
        data-cue={key(position)} ondragover={event=>hover(event,position)} ondrop={event=>drop(event,position)}
        ondragleave={event=>{if (!event.currentTarget.contains(event.relatedTarget as Node | null) && over === key(position)) over=undefined;}}>
        <div class="action-row">
          {@render grip(position,earlier,later,name)}
          <button type="button" class="row-title" aria-pressed={!!chosen}
            onclick={()=>openPreview(preview.id)}>{i+1}. {first.name}
            {#if chosen}<small class="row-preview">{text.preview}</small>{/if}
          </button>
          <div class="row-actions">
            <IconButton icon="eye" label={text.showPreview} target={name} activate={()=>openPreview(preview.id)}/>
            <IconButton icon="play" label={text.playEntry} target={name}
              reason={pending ?? (!firstIncluded ? text.noIncluded : undefined)}
              activate={()=>{if(firstIncluded)play(firstIncluded.id);}}/>
            {@render arrows(position,earlier,later,name)}
            <IconButton icon="trash" label={text.removeEntry} target={name} reason={pending}
              activate={(event)=>void remove(first.entry,i,(event.currentTarget as HTMLElement).closest<HTMLElement>("[data-cue]"))}/>
          </div>
        </div>
        {#if current}<small class="row-current">{currentLabel} · {text.part} {group.indexOf(current)+1}</small>{/if}
        {#if chosen}
          <ol>
            {#each group as part, j (part.id)}
              {const position = $derived(slidePosition(part))}
              {const earlier = $derived(j > 0 ? slidePosition(group[j-1]) : undefined)}
              {const later = $derived(j + 1 < group.length ? slidePosition(group[j+1]) : undefined)}
              {const targetName = $derived(partLabel(text,name,j))}
              <li class={["cue-row", {target:over === key(position)}]} aria-current={part.id === live ? "true" : undefined}
                data-cue={key(position)}
                ondragover={event=>hover(event,position)}
                ondrop={event=>drop(event,position)}
                ondragleave={event=>{if (!event.currentTarget.contains(event.relatedTarget as Node | null) && over === key(position)) over=undefined;}}>
                <div class="action-row">
                  {@render grip(position,earlier,later,targetName)}
                  <button type="button" class="row-title" aria-pressed={part.id === selected} onclick={()=>openPreview(part.id)}>
                    {j+1}. {part.text.split("\n")[0].slice(0,40)}
                    {#if part.omitted}<small>{text.skipped}</small>{/if}
                    {#if part.id === selected}<small class="row-preview">{text.preview}</small>{/if}
                  </button>
                  <div class="row-actions">
                    <IconButton icon="eye" label={text.showPreview} target={targetName} activate={()=>openPreview(part.id)}/>
                    <IconButton icon="play" label={text.playSlide} target={targetName}
                      reason={pending ?? (part.omitted ? text.previewSkipped : undefined)} activate={()=>play(part.id)}/>
                    {@render arrows(position,earlier,later,targetName)}
                    <IconButton icon="repeat" label={text.repeat} target={targetName}
                      reason={pending ?? (!remaining ? text.queueFull : undefined)} activate={()=>void edit({kind:"repeat",id:part.id})}/>
                    <IconButton icon={part.omitted ? "include" : "skip"} label={part.omitted ? text.include : text.omit}
                      target={targetName} reason={pending} activate={()=>void edit({kind:"omit",id:part.id})}/>
                  </div>
                </div>
                {#if part.id === live}<small class="row-current">{currentLabel}</small>{/if}
              </li>
            {/each}
          </ol>
        {/if}
      </li>
    {/each}
  </ol>
</div>

<style>
  ol { padding:0; margin:0; list-style:none; }
  ol ol { padding-inline-start:.5em; }
  li { margin-block:.3em; }
  .target { outline:2px solid var(--accent); outline-offset:-2px; }
  small { overflow-wrap:anywhere; }
</style>
