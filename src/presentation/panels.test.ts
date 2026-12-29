import { expect, test } from "vitest";
import { neighbor, reveal } from "./panels";

test("reopen one or all panels from a saved empty workspace without resetting preferences", () => {
  const saved = ["live", "library", "preview", "queue"].map((key, index) =>
    ({ key, hidden: true, width: .3 + index / 10, scale: 1.25 }));
  const panels = structuredClone(saved);
  reveal(panels, "queue");
  expect(panels.filter(p => !p.hidden).map(p => p.key)).toEqual(["queue"]);
  expect(neighbor(panels, 3, -1)).toBe(-1);
  reveal(panels, "live");
  expect(neighbor(panels, 0, 1)).toBe(3);
  expect(neighbor(panels, 3, -1)).toBe(0);
  reveal(panels);
  expect(panels).toEqual(saved.map(p => ({ ...p, hidden: false })));
});
