<script lang="ts">
  import { onMount } from "svelte";
  import type { Slide } from "../types/generated/Slide";

  let { slide, blackout = false }: { slide?: Slide; blackout?: boolean } = $props();
  let viewport: HTMLDivElement;
  let scale = $state(0);
  let lyrics = $state<HTMLParagraphElement>();

  $effect(() => {
    const node = lyrics;
    if (!node || !slide?.text) return;
    let low = 24;
    let high = 92;
    while (low < high) {
      const size = Math.ceil((low + high) / 2);
      node.style.fontSize = `${size}px`;
      if (node.offsetHeight <= 1000) low = size;
      else high = size - 1;
    }
    node.style.fontSize = `${low}px`;
  });

  onMount(() => {
    const fit = () => {
      scale = Math.min(viewport.clientWidth / 1920, viewport.clientHeight / 1080);
    };
    const observer = new ResizeObserver(fit);
    observer.observe(viewport);
    fit();
    return () => observer.disconnect();
  });
</script>

<div class="viewport" bind:this={viewport}>
  <div class="canvas" style:transform={`translate(-50%, -50%) scale(${scale})`}>
    {#if slide && !blackout}<p lang="pl" bind:this={lyrics}>{slide.text}</p>{/if}
  </div>
</div>

<style>
  .viewport { position: relative; width: 100%; height: 100%; overflow: hidden; background: #000; }
  .canvas {
    position: absolute;
    top: 50%;
    left: 50%;
    width: 1920px;
    height: 1080px;
    display: grid;
    place-items: center;
    color: #faf6ed;
    background: #000;
  }
  p {
    box-sizing: border-box;
    margin: 0;
    padding: 100px;
    max-width: 100%;
    text-align: center;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font: 600 92px/1.2 system-ui, sans-serif;
  }
</style>
