<script lang="ts">
  import { onMount } from "svelte";
  import type { Slide } from "../types/generated/Slide";
  import { countingLineHeight, measureSlide, normalizeSlideText, referenceCanvas, slideTextWidth, type CanvasDimensions } from "./slide-layout";

  let { slide, blackout = false, dimensions = referenceCanvas }: {
    slide?: Slide;
    blackout?: boolean;
    dimensions?: CanvasDimensions;
  } = $props();
  let viewport: HTMLDivElement;
  let probe = $state<HTMLParagraphElement>();
  let counter = $state<HTMLParagraphElement>();
  let viewportWidth = $state(0);
  let viewportHeight = $state(0);
  let fontRevision = $state(0);

  const scale = $derived(Math.min(viewportWidth / dimensions.width, viewportHeight / dimensions.height));
  const layout = $derived.by(() => {
    // Track font changes as well as slide identity; the probes are never visible.
    void fontRevision;
    if (blackout || !slide || !probe || !counter) return undefined;
    const text = normalizeSlideText(slide.text);
    return { text, ...measureSlide(probe, counter, text, dimensions) };
  });

  onMount(() => {
    const fit = () => {
      viewportWidth = viewport.clientWidth;
      viewportHeight = viewport.clientHeight;
    };
    const observer = new ResizeObserver(fit);
    observer.observe(viewport);
    fit();

    let disposed = false;
    const updateFonts = () => { if (!disposed) fontRevision++; };
    void document.fonts.ready.then(updateFonts);
    document.fonts.addEventListener("loadingdone", updateFonts);
    document.fonts.addEventListener("loadingerror", updateFonts);
    return () => {
      disposed = true;
      observer.disconnect();
      document.fonts.removeEventListener("loadingdone", updateFonts);
      document.fonts.removeEventListener("loadingerror", updateFonts);
    };
  });
</script>

<div class="viewport" bind:this={viewport}>
  <div class="measurement" aria-hidden="true">
    <p lang="pl" bind:this={probe}></p>
    <p lang="pl" bind:this={counter} style:line-height={`${countingLineHeight}px`}></p>
  </div>
  <div class="canvas" style:width={`${dimensions.width}px`} style:height={`${dimensions.height}px`}
    style:transform={`translate(-50%, -50%) scale(${scale})`}>
    {#if layout}
      <p class="lyrics" lang="pl" style:width={`${slideTextWidth(dimensions.width)}px`}
        style:font-size={`${layout.font}px`}
        style:transform={`translate(-50%, -50%) scale(${layout.scale})`}>{layout.text}</p>
    {/if}
  </div>
</div>

<style>
  .viewport { position: relative; width: 100%; height: 100%; overflow: hidden; background: var(--slide-background); color-scheme: dark; }
  .canvas {
    position: absolute;
    top: 50%;
    left: 50%;
    color: var(--slide-text);
    background: var(--slide-background);
  }
  .measurement {
    position: absolute;
    inset: 0 auto auto 0;
    width: 0;
    height: 0;
    overflow: hidden;
    visibility: hidden;
    pointer-events: none;
  }
  .lyrics { position: absolute; top: 50%; left: 50%; }
  p {
    box-sizing: border-box;
    margin: 0;
    text-align: center;
    white-space: break-spaces;
    overflow-wrap: anywhere;
    hyphens: none;
    tab-size: 8;
    direction: ltr;
    text-rendering: geometricPrecision;
    font: 600 92px/1.25 system-ui, sans-serif;
  }
</style>
