export function tooltipPosition(
  anchor: Pick<DOMRect, "left" | "right" | "top" | "bottom">,
  width: number, height: number, viewportWidth: number, viewportHeight: number,
) {
  const inset = 8;
  const left = (anchor.left + anchor.right - width) / 2;
  const top = anchor.top - height >= inset ? anchor.top - height : anchor.bottom;
  return {
    x: Math.max(inset, Math.min(viewportWidth - width - inset, left)),
    y: Math.max(inset, Math.min(viewportHeight - height - inset, top)),
  };
}
