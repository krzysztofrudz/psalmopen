<script lang="ts">
  import { onMount, tick } from "svelte";
  import { onAudienceChanged, readAudience, reportAudienceReady } from "../services/projection";
  import type { AudienceSnapshot } from "../types/generated/AudienceSnapshot";
  import SlideCanvas from "./SlideCanvas.svelte";
  import { isNewer } from "./revisions";

  let snapshot = $state<AudienceSnapshot>();

  onMount(() => {
    let disposed = false;
    let unsubscribe: (() => Promise<void>) | undefined;

    function apply(next: AudienceSnapshot) {
      if (!disposed && isNewer(next, snapshot)) snapshot = next;
    }

    async function connect() {
      try {
        const stop = await onAudienceChanged(next => {
          if (disposed || !isNewer(next, snapshot)) return;
          apply(next);
          void tick().then(() => {
            if (!disposed) return reportAudienceReady(next.revision);
          }).catch(error => console.warn("Frame acknowledgement failed", error));
        });
        if (disposed) return stop();
        unsubscribe = stop;
        while (!disposed) {
          apply(await readAudience());
          await tick();
          if (disposed || !snapshot || await reportAudienceReady(snapshot.revision)) return;
          await new Promise(resolve => setTimeout(resolve, 25));
        }
      } catch (error) {
        if (disposed) return;
        snapshot = undefined;
        console.warn("Could not initialize audience output.", error);
        await reportAudienceReady(null).catch(() => {});
      }
    }

    void connect();
    return () => {
      disposed = true;
      void unsubscribe?.();
    };
  });
</script>

<div class="audience">
  <SlideCanvas slide={snapshot?.slide} blackout={snapshot?.blackout} />
</div>

<style>
  .audience { position: fixed; inset: 0; }
</style>
