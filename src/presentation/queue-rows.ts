import type { Slide } from "../types/generated/Slide";

export type QueuePosition = { id: number; entry: number; whole: boolean };

export function acceptsDrop(from: QueuePosition, to: QueuePosition | undefined): to is QueuePosition {
  return !!to && from.whole === to.whole && (from.whole
    ? from.entry !== to.entry
    : from.entry === to.entry && from.id !== to.id);
}

export function queueGroups(deck: Slide[], selected?: number, live?: number) {
  const groups: Slide[][] = [];
  for (const slide of deck) {
    if (groups.at(-1)?.[0].entry !== slide.entry) groups.push([]);
    groups.at(-1)!.push(slide);
  }
  return groups.map(group => {
    const first = group[0];
    const chosen = group.find(slide => slide.id === selected);
    const current = group.find(slide => slide.id === live);
    const firstIncluded = group.find(slide => !slide.omitted);
    return {group, first, chosen, current, firstIncluded, preview: chosen ?? firstIncluded ?? first};
  });
}
