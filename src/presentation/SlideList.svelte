<script lang="ts">
  import type { Slide } from "../types/generated/Slide";
  import { partLabel, type Messages } from "./locale";
  import IconButton from "./IconButton.svelte";
  const reasonId = $props.id();

  let { slides, selected, live, text, liveLabel, select, selectReason, play, playReason }: {
    slides: Slide[];
    selected?: number;
    live?: number;
    text: Messages;
    liveLabel: string;
    select: (index: number) => void;
    selectReason?: string;
    play?: (index: number) => void;
    playReason?: string;
  } = $props();
</script>

<nav aria-labelledby="slide-list-heading">
  <h2 id="slide-list-heading">{text.songParts} ({slides.length})</h2>
  {#if selectReason}<span hidden id={reasonId}>{selectReason}</span>{/if}
  <ol>
    {#each slides as slide, index (slide.id)}
      {const name = $derived(partLabel(text, slide.name, index))}
      <li class="cue-row" aria-current={index === live ? "true" : undefined}>
        <div class="action-row">
          <button type="button" class="row-title" aria-pressed={index === selected}
            disabled={!!selectReason} aria-describedby={selectReason ? reasonId : undefined}
            title={selectReason} onclick={() => select(index)}>
            <span>{index + 1}.</span> {slide.text.split("\n")[0].slice(0,40)}
            {#if index === selected}<small class="row-preview">{text.preview}</small>{/if}
          </button>
          <div class="row-actions">
            <IconButton icon="eye" label={text.showPreview} target={name} reason={selectReason} activate={()=>select(index)}/>
            {#if play}
              <IconButton icon="play" label={text.playSlide} target={name} reason={playReason} activate={()=>play?.(index)}/>
            {/if}
          </div>
        </div>
        {#if index === live}<small class="row-current">{liveLabel}</small>{/if}
      </li>
    {/each}
  </ol>
</nav>

<style>
  h2 { margin: 0 0 .65rem; font-size: 1rem; }
  ol { margin: 0; padding: 0; list-style: none; overflow: auto; max-height: 16rem; }
  li + li { margin-top: .35rem; }
  span { color: var(--muted); }
</style>
