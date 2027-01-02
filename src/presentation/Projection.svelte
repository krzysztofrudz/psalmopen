<script lang="ts">
  import { onMount, tick } from "svelte";
  import { outputFrame } from "../services/projection";
  import type { ProjectionFrame } from "../types/generated/ProjectionFrame";
  import SlideCanvas from "./SlideCanvas.svelte";
  const badge = window.__BADGE__;
  let frame = $state<ProjectionFrame>();
  onMount(() => {
    if (badge) return;
    let disposed = false;
    let timer: ReturnType<typeof setTimeout>;
    async function read() {
      try {
        const next = await outputFrame(frame?.token ?? null);
        if (next && !disposed) {
          frame = next;
          await tick();
        }
      } catch {
        frame = undefined;
      }
      if (!disposed) timer = setTimeout(read, 80);
    }
    void read();
    return () => { disposed = true; clearTimeout(timer); };
  });
</script>
<div>
  {#if badge}<strong>{badge}</strong>
  {:else}<SlideCanvas slide={frame?.snapshot.slide} blackout={frame?.snapshot.blackout} dimensions={frame?.canvas} />{/if}
</div>
<style>
  div { position: fixed; inset: 0; background: var(--slide-background); }
  strong { display: grid; place-items: center; height: 100%; color: var(--badge-text); background: var(--badge-background); font: 650 2.4rem system-ui; }
</style>
