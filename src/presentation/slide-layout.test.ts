import { describe, expect, it } from "vitest";
import { fitSlide, normalizeSlideText, referenceCanvas } from "./slide-layout";

const rows = (count: number) => Array(count).fill("A").join("\n");
const measureRows = (lines: number) => (font: number) => ({ lines, width: font, height: lines * font * 1.25 });

describe("adaptive slide text", () => {
  it.each([[1, 92], [9, 92], [10, 86.25], [11, 78.5], [12, 72], [24, 36]])(
    "fits %i authored rows at %f px on the reference canvas", (count, font) => {
      expect(fitSlide(rows(count), referenceCanvas, measureRows(count))).toEqual({ font, scale: 1 });
    },
  );

  it("uses the standard for eleven fitting lines and shrinks for twelve even with spare height", () => {
    const canvas = { width: 1200, height: 900 };
    expect(fitSlide(rows(11), canvas, measureRows(11)).font).toBe(57.5);
    expect(fitSlide(rows(12), canvas, measureRows(12)).font).toBe(57.25);
  });

  it("counts additional wraps at standard and remeasures each candidate", () => {
    const canvas = { width: 1200, height: 900 };
    const measure = (font: number) => measureRows(font === 57.5 ? 12 : 10)(font);
    expect(fitSlide(rows(10), canvas, measure).font).toBe(57.25);
  });

  it("rejects horizontal and vertical overflow", () => {
    const measure = (font: number) => ({ lines: 4, width: 20 * font, height: 14 * font });
    expect(fitSlide(rows(4), referenceCanvas, measure).font).toBe(77);
    const wide = (font: number) => ({ lines: 1, width: 28 * font, height: font });
    expect(fitSlide("A", referenceCanvas, wide).font).toBe(61.5);
  });

  it("scales dense text uniformly and starts a new slide at standard again", () => {
    expect(fitSlide(rows(1000), referenceCanvas, measureRows(1000))).toEqual({ font: 1, scale: 1080 / 1250 });
    expect(fitSlide("", referenceCanvas, () => { throw Error("Unexpected measurement"); }).font).toBe(92);
    expect(fitSlide("A", referenceCanvas, measureRows(1)).font).toBe(92);
  });

  it("normalizes line endings without trimming whitespace or Polish characters", () => {
    expect(normalizeSlideText("  Łódź\r\n\r\nA\rB\n ")).toBe("  Łódź\n\nA\nB\n ");
  });
});
