<script lang="ts">
  import type { Messages } from "./locale";
  import type { PresentationAction } from "../types/generated/PresentationAction";

  let { text, hint, available, canMask, canPrevious, canNext, blackout, action }: {
    text: Messages;
    hint?: string;
    available: boolean;
    canMask: boolean;
    canPrevious: boolean;
    canNext: boolean;
    blackout: boolean;
    action: (action: PresentationAction) => void;
  } = $props();
</script>

<div class="controls">
  <button type="button" disabled={!available || !canPrevious} onclick={() => action({ kind: "previous" })}>{text.previous}</button>
  <button type="button" disabled={!available || !canNext} onclick={() => action({ kind: "next" })}>{text.next}</button>
  <button type="button" disabled={!canMask} onclick={() => action({ kind: "setBlackout", enabled: !blackout })}>
    {blackout ? text.restore : text.blackout}
  </button>
</div>
<small>{hint ?? text.shortcuts}</small>

<style>
  .controls { display: flex; flex-wrap: wrap; gap: .45rem; }
  small { display: block; margin-top: .4rem; color: var(--muted); }
</style>
