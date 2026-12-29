type Panel = { key: string; hidden: boolean };

export function neighbor(panels: Panel[], index: number, step: -1 | 1) {
  for (let i = index + step; panels[i]; i += step) {
    if (!panels[i].hidden) return i;
  }
  return -1;
}

export function reveal(panels: Panel[], key?: string) {
  for (const panel of panels) {
    if (key === undefined || panel.key === key) panel.hidden = false;
  }
}
