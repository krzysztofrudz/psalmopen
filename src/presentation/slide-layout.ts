export type CanvasDimensions = { width: number; height: number };
export const referenceCanvas: CanvasDimensions = { width: 1920, height: 1080 };

const lineHeight = 1.25;
export const countingLineHeight = 256;
const fitTolerance = 1e-6;

type Measurement = { lines: number; width: number; height: number };

export function normalizeSlideText(text: string) {
  return text.replace(/\r\n?/g, "\n");
}

export function slideTextWidth(width: number) {
  return Math.floor(width * 0.9 * 64) / 64;
}

export function fitSlide(
  text: string, { width, height }: CanvasDimensions, measure: (font: number, fullBounds?: boolean) => Measurement,
) {
  const standard = Math.min(92 * width / referenceCanvas.width, 92 * height / referenceCanvas.height);
  if (!text) return { font: standard, scale: 1 };

  const availableWidth = 0.9 * width;
  const fits = (size: Measurement) => size.width <= availableWidth + fitTolerance && size.height <= height + fitTolerance;
  const base = measure(standard);
  if (base.lines <= 11 && fits(base)) return { font: standard, scale: 1 };

  const sourceLines = text.split("\n").length - Number(text.endsWith("\n"));
  // Eliminate candidates that are too tall even before soft wrapping.
  const first = Math.min(Math.ceil(4 * standard) - 1, Math.floor(16 * height / (5 * sourceLines)));
  for (let quarterPixels = first; quarterPixels >= 4; quarterPixels--) {
    const font = quarterPixels / 4;
    if (fits(measure(font))) return { font, scale: 1 };
  }

  const font = Math.min(1, standard);
  const size = measure(font, true);
  const limit = standard <= 1 && base.lines > 11 ? 0.999 : 1;
  return { font, scale: Math.min(limit, availableWidth / size.width, height / size.height) };
}

export function measureSlide(probe: HTMLElement, counter: HTMLElement, text: string, canvas: CanvasDimensions) {
  const range = document.createRange();
  for (const element of [probe, counter]) {
    element.textContent = text;
    element.style.width = `${slideTextWidth(canvas.width)}px`;
  }
  range.selectNodeContents(probe);

  return fitSlide(text, canvas, (font, fullBounds) => {
    counter.style.fontSize = `${font}px`;
    const lines = Math.round(counter.getBoundingClientRect().height / countingLineHeight);
    const minimumHeight = lines * lineHeight * font;
    if (!fullBounds && minimumHeight > canvas.height + fitTolerance) {
      return { lines, width: 0, height: minimumHeight };
    }

    probe.style.fontSize = `${font}px`;
    const box = probe.getBoundingClientRect();
    const centerX = (box.left + box.right) / 2;
    const centerY = (box.top + box.bottom) / 2;
    let halfWidth = box.width / 2;
    let halfHeight = box.height / 2;
    for (const rect of range.getClientRects()) {
      if (rect.width === 0) continue;
      halfWidth = Math.max(halfWidth, centerX - rect.left, rect.right - centerX);
      halfHeight = Math.max(halfHeight, centerY - rect.top, rect.bottom - centerY);
    }

    return {
      lines,
      width: 2 * halfWidth,
      height: Math.max(2 * halfHeight, minimumHeight),
    };
  });
}
