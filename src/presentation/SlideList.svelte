<script lang="ts">
  import type { Slide } from "../types/generated/Slide";

  let { slides, selected, live, title, previewLabel, liveLabel, select }: {
    slides: Slide[];
    selected?: number;
    live?: number;
    title: string;
    previewLabel: string;
    liveLabel: string;
    select: (id: number) => void;
  } = $props();
</script>

<nav aria-labelledby="slide-list-heading">
  <h2 id="slide-list-heading">{title} ({slides.length})</h2>
  <ol lang="pl">
    {#each slides as slide, index (slide.id)}
      <li><button type="button" aria-pressed={slide.id === selected} onclick={() => select(slide.id)}>
        <span>{index + 1}.</span> {slide.title}
        {#if slide.id === selected}<small>{previewLabel}</small>{/if}
        {#if slide.id === live}<small class="current">{liveLabel}</small>{/if}
      </button></li>
    {/each}
  </ol>
</nav>

<style>
  h2 { margin: 0 0 .65rem; font-size: 1rem; }
  ol { margin: 0; padding: 0; list-style: none; overflow: auto; max-height: 16rem; }
  li + li { margin-top: .35rem; }
  button { width: 100%; text-align: left; }
  [aria-pressed="true"] { border-color: #83dfc8; }
  span { color: #bac9d8; }
  small { display: inline-block; margin-inline-start: .35rem; color: #83dfc8; }
  .current { color: #ffd48b; }
</style>
