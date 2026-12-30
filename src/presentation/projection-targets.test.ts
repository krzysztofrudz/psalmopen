import { describe, expect, it } from "vitest";
import type { Screen } from "../types/generated/Screen";
import { projectionTargets } from "./projection-targets";
import { referenceCanvas } from "./slide-layout";

const screens: Screen[] = [
  { key: "operator", name: "Laptop", number: 1, operator: true, role: null, confirmed: false, canvas: null, acknowledgedRevision: null },
  { key: "first", name: "Projector", number: 2, operator: false, role: "live", confirmed: true, canvas: { width: 1200, height: 900 }, acknowledgedRevision: "1" },
  { key: "second", name: "Wide", number: 3, operator: false, role: "live", confirmed: true, canvas: { width: 1600, height: 900 }, acknowledgedRevision: "1" },
  { key: "third", name: "Portrait", number: 4, operator: false, role: "preview", confirmed: false, canvas: { width: 1080, height: 1920 }, acknowledgedRevision: null },
];

describe("operator inspection targets", () => {
  it("uses each physical route's geometry and adds the virtual canvas only while open", () => {
    const live = projectionTargets(screens, "live", true, "Virtual");
    const preview = projectionTargets(screens, "preview", false, "Virtual");
    expect(live.map((target) => target.key)).toEqual(["first", "second", "virtual"]);
    expect(preview.map((target) => target.key)).toEqual(["first", "second", "third"]);
    expect(live.map((target) => target.canvas)).toEqual([screens[1].canvas, screens[2].canvas, referenceCanvas]);
    expect(preview[2].canvas).toEqual({ width: 1080, height: 1920 });
  });

  it("falls back to the virtual or reference canvas without changing screen roles", () => {
    for (const [enabled, key] of [[true, "virtual"], [false, "reference"]] as const) {
      const [target] = projectionTargets([screens[0]], "live", enabled, "Virtual");
      expect(target).toMatchObject({ key, canvas: referenceCanvas });
    }
    expect(screens[0].role).toBeNull();
  });
});
