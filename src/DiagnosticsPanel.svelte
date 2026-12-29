<script lang="ts">
  import { onMount } from "svelte";
  import { Diagnostics } from "./diagnostics.svelte";
  import type { Messages } from "./presentation/locale";

  let { messages }: { messages: Messages } = $props();
  const desktop = new Diagnostics();
  const status = $derived(
    desktop.error ? messages.failed : desktop.pending ? messages.waiting : desktop.info ? messages.success : messages.ready,
  );
  onMount(() => {
    void desktop.connect();
    return () => desktop.dispose();
  });
</script>

<details>
  <summary>{messages.diagnostics}</summary>
  <dl>
    <dt>{messages.version}</dt><dd>{desktop.info?.version ?? "—"}</dd>
    <dt>{messages.platform}</dt><dd>{desktop.info?.platform ?? "—"}</dd>
    <dt>{messages.architecture}</dt><dd>{desktop.info?.architecture ?? "—"}</dd>
  </dl>
  <button
    disabled={desktop.pending || (!desktop.ready && !desktop.error)}
    onclick={() => desktop.ready ? desktop.request() : desktop.connect()}
  >
    {!desktop.ready && desktop.error ? messages.retry : messages.appInfo}
  </button>
  <p role="status">IPC: {status} · {messages.events}: {desktop.events}</p>
  {#if desktop.error}<p role="alert">{messages.diagnosticError}</p>{/if}
</details>

<style>
  details { max-width: 28rem; }
  summary { cursor: pointer; }
  dl {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0.8rem;
    padding-block: 1.25rem;
    border-block: 1px solid var(--divider);
    margin-bottom: 2rem;
  }
  dt, [role="status"] { color: var(--muted); }
  dd { margin: 0; font-weight: 600; }
  button {
    background: var(--accent);
    color: var(--on-accent);
    border: 0;
    border-radius: 0.4rem;
    padding: 0.65rem 1rem;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  button:disabled { opacity: 0.6; cursor: wait; }
  [role="alert"] { color: var(--error); }
</style>
