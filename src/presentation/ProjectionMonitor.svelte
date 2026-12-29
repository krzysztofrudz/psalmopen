<script lang="ts">
  import type { Screen } from "../types/generated/Screen";
  import type { Slide } from "../types/generated/Slide";
  import SlideCanvas from "./SlideCanvas.svelte";
  import { projectionTargets } from "./projection-targets";

  let { screens, panel, virtual, screenLabel, virtualLabel, slide, blackout = false }: {
    screens: Screen[];
    panel: "preview" | "live";
    virtual: boolean;
    screenLabel: string;
    virtualLabel: string;
    slide?: Slide;
    blackout?: boolean;
  } = $props();

  let selected = $state("");
  const targets = $derived(projectionTargets(screens, panel, virtual, virtualLabel));
  const target = $derived(targets.find(({ key }) => key === selected) ?? targets[0]);
  $effect(() => {
    if (selected !== target.key) selected = target.key;
  });
</script>

{#if targets.length > 1}
  <label>
    {screenLabel}
    <select bind:value={selected}>
      {#each targets as option (option.key)}
        <option value={option.key}>{option.name}</option>
      {/each}
    </select>
  </label>
{/if}
<div class="frame"><SlideCanvas {slide} {blackout} dimensions={target.canvas}/></div>

<style>
  .frame { aspect-ratio: 16/9; }
  label { display: flex; flex-wrap: wrap; align-items: center; gap: .4rem; margin-block: .4rem; }
  select { min-width: 0; max-width: 100%; }
</style>
