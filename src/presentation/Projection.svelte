<script lang="ts">
  import { onMount, tick } from "svelte";
  import { outputFrame } from "../services/desktop";
  import type { AudienceSnapshot } from "../types/generated/AudienceSnapshot";
  import SlideCanvas from "./SlideCanvas.svelte";
  const badge = window.__BADGE__;
  let frame = $state<AudienceSnapshot>();
  onMount(() => {
    if (badge) return;
    let disposed = false;
    let timer: ReturnType<typeof setTimeout>;
    async function read() {
      try {
        const next = await outputFrame(frame?.revision ?? null);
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
  {:else}<SlideCanvas slide={frame?.slide} blackout={frame?.blackout} />{/if}
</div>
<style>
  div { position: fixed; inset: 0; background: black; }
  strong { display: grid; place-items: center; height: 100%; color: white; background: #14674d; font: 650 2.4rem system-ui; }
</style>
