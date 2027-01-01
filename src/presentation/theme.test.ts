import { expect, test } from "vitest";
import { readFileSync } from "node:fs";

const css = readFileSync(new URL("./theme.css", import.meta.url), "utf8");

function luminance(hex: string) {
  const [r, g, b] = [1, 3, 5].map(i => {
    const channel = parseInt(hex.slice(i, i + 2), 16) / 255;
    return channel <= .04045 ? channel / 12.92 : ((channel + .055) / 1.055) ** 2.4;
  });
  return .2126 * r + .7152 * g + .0722 * b;
}

test.each(["light", "dark"])("%s operator text and active states have sufficient contrast", mode => {
  const palette = css.split(`[data-theme="${mode}"]`)[1].split("}")[0];
  const tokens = new Map(Array.from(palette.matchAll(/--([\w-]+):\s*([^;]+);/g), m => [m[1], m[2]]));
  function color(name: string) {
    const value = tokens.get(name)!;
    const alias = value.match(/^var\(--([\w-]+)\)$/);
    return luminance(alias ? tokens.get(alias[1])! : value);
  }
  function contrast(foreground: string, background: string, minimum = 4.5) {
    const a = color(foreground), b = color(background);
    const ratio = (Math.max(a, b) + .05) / (Math.min(a, b) + .05);
    expect(ratio, `${foreground} on ${background}`).toBeGreaterThanOrEqual(minimum);
  }
  for (const surface of ["workspace", "toolbar", "panel", "field", "control"]) {
    contrast("text", surface);
    contrast("muted", surface);
    contrast("accent", surface);
  }
  contrast("accent", "selected");
  contrast("live", "panel");
  contrast("error", "panel");
  contrast("on-accent", "accent");
  contrast("accent", "control-hover", 3);
  contrast("accent", "toolbar", 3);
  contrast("text", "control-hover", 3);
  contrast("tooltip-text", "tooltip");
  contrast("text", "danger-hover");
  contrast("highlight", "workspace", 3);
});
