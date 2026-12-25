<script lang="ts">
  import { onMount } from "svelte";
  import { Diagnostics } from "./diagnostics.svelte";

  const desktop = new Diagnostics();
  const status = $derived(
    desktop.error ? "Failed" : desktop.pending ? "Waiting" : desktop.info ? "Success" : "Ready",
  );
  onMount(() => {
    void desktop.connect();
    return () => desktop.dispose();
  });
</script>

<main>
  <h1>{desktop.info?.name ?? "PsalmOpen"}</h1>
  <dl>
    <dt>Version</dt><dd>{desktop.info?.version ?? "—"}</dd>
    <dt>Operating system</dt><dd>{desktop.info?.platform ?? "—"}</dd>
    <dt>CPU architecture</dt><dd>{desktop.info?.architecture ?? "—"}</dd>
  </dl>
  <button
    disabled={desktop.pending || (!desktop.ready && !desktop.error)}
    onclick={() => desktop.ready ? desktop.request() : desktop.connect()}
  >
    {!desktop.ready && desktop.error ? "Retry connection" : "Get application information"}
  </button>
  <p role="status">IPC: {status} · Events received: {desktop.events}</p>
  {#if desktop.error}<p role="alert">{desktop.error}</p>{/if}
</main>

<style>
  :global(body) {
    background: #101923;
    color: #faf6ed;
    font: 1rem/1.5 system-ui, sans-serif;
    margin: 0;
  }
  main { max-width: 28rem; margin: auto; padding: 2rem; }
  dl {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0.8rem;
    padding-block: 1.25rem;
    border-block: 1px solid #354354;
    margin-bottom: 2rem;
  }
  dt, [role="status"] { color: #bac9d8; }
  dd { margin: 0; font-weight: 600; }
  button {
    background: #83dfc8;
    color: #101923;
    border: 0;
    border-radius: 0.4rem;
    padding: 0.65rem 1rem;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  button:disabled { opacity: 0.6; cursor: wait; }
  [role="alert"] { color: #ffb5a8; }
</style>
