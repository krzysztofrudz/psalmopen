<script lang="ts">
  import { actionLabel } from "./locale";

  let {
    icon, label, target, reason, activate, dragStart, dragEnd, move,
  }: {
    icon: "eye" | "plus" | "play" | "pencil" | "trash" | "grip" | "up" | "down" | "repeat" | "skip" | "include";
    label: string;
    target?: string;
    reason?: string;
    activate?: (event: MouseEvent) => void;
    dragStart?: (event: DragEvent) => void;
    dragEnd?: () => void;
    move?: (direction: -1 | 1) => void;
  } = $props();

  function click(event: MouseEvent) {
    event.stopPropagation();
    if (reason) event.preventDefault();
    else activate?.(event);
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === "Enter" || event.key === " ") {
      if (event.repeat || event.isComposing || reason) event.preventDefault();
      event.stopPropagation();
    }
    if (move && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
      event.preventDefault();
      event.stopPropagation();
      if (!reason && !event.repeat && !event.isComposing && !event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey) {
        move(event.key === "ArrowUp" ? -1 : 1);
      }
    }
  }
</script>

<button type="button" class={["icon-button", icon]} data-action-hint data-icon={icon}
  aria-label={actionLabel(label, target, reason)} aria-disabled={!!reason}
  draggable={!!dragStart && !reason} onclick={click} onkeydown={keydown}
  ondragstart={(event) => {
    if (reason || !dragStart) event.preventDefault();
    else dragStart(event);
  }} ondragend={dragEnd}>
  <svg aria-hidden="true" focusable="false" viewBox="0 0 24 24" fill="none"
    stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
    {#if icon === "eye"}
      <path d="M2 12s3.6-6 10-6 10 6 10 6-3.6 6-10 6-10-6-10-6Z"/><circle cx="12" cy="12" r="2.5"/>
    {:else if icon === "plus"}
      <path d="M5 12h14M12 5v14"/>
    {:else if icon === "play"}
      <path fill="currentColor" d="M8 5l11 7-11 7z"/>
    {:else if icon === "pencil"}
      <path d="m4 16-1 5 5-1L21 7l-4-4L4 16Zm10-10 4 4"/>
    {:else if icon === "trash"}
      <path d="M3 6h18M9 6V3h6v3m4 0-1 15H6L5 6m5 4v7m4-7v7"/>
    {:else if icon === "grip"}
      {#each [6, 12, 18] as y (y)}
        <circle cx="9" cy={y} r="1" fill="currentColor"/><circle cx="15" cy={y} r="1" fill="currentColor"/>
      {/each}
    {:else if icon === "up" || icon === "down"}
      <path d={icon === "up" ? "M12 20V4m-6 6 6-6 6 6" : "M12 4v16m-6-6 6 6 6-6"}/>
    {:else if icon === "repeat"}
      <path d="M17 3l4 4-4 4m4-4H8a4 4 0 0 0-4 4m3 10-4-4 4-4m-4 4h13a4 4 0 0 0 4-4"/>
    {:else if icon === "skip"}
      <circle cx="12" cy="12" r="9"/><path d="m6 6 12 12"/>
    {:else}
      <path d="m5 12 4 4L19 6"/>
    {/if}
  </svg>
</button>

<style>
  button.icon-button {
    display: inline-grid;
    flex: none;
    place-items: center;
    box-sizing: border-box;
    width: clamp(32px, 2.25em, 48px);
    height: clamp(32px, 2.25em, 48px);
    padding: 0;
  }
  svg { width: clamp(18px, 1.25em, 26px); height: clamp(18px, 1.25em, 26px); pointer-events: none; }
  button.play { background: var(--accent); color: var(--on-accent); border-color: var(--accent); }
  button.grip { cursor: grab; }
  button:not([aria-disabled="true"]):hover { background: var(--control-hover); }
  button.play:not([aria-disabled="true"]):hover { background: var(--accent); box-shadow: inset 0 0 0 2px var(--on-accent); }
  button.trash:not([aria-disabled="true"]):hover { background: var(--danger-hover); }
  button:not([aria-disabled="true"]):active { box-shadow: inset 0 0 0 2px currentColor; transform: translateY(1px); }
  button.play:not([aria-disabled="true"]):active { box-shadow: inset 0 0 0 3px var(--on-accent); }
  button.grip:not([aria-disabled="true"]):active { cursor: grabbing; }
  button[aria-disabled="true"] {
    background: var(--panel);
    color: var(--muted);
    border-color: var(--control-border);
    border-style: dashed;
    cursor: default;
  }
  button:focus { outline: 2px solid var(--accent); outline-offset: 2px; }
</style>
