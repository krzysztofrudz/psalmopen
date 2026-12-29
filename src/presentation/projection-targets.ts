import type { Screen } from "../types/generated/Screen";
import { referenceCanvas, type CanvasDimensions } from "./slide-layout";

type ProjectionTarget = { key: string; name: string; canvas: CanvasDimensions };

export function projectionTargets(
  screens: Screen[], panel: "preview" | "live", includeVirtual: boolean, virtualName: string,
): ProjectionTarget[] {
  const targets: ProjectionTarget[] = [];
  for (const screen of screens) {
    if (!screen.operator && screen.canvas && (screen.role === "live" || screen.role === panel)) {
      targets.push({ key: screen.key, name: `${screen.number} · ${screen.name}`, canvas: screen.canvas });
    }
  }
  if (includeVirtual) targets.push({ key: "virtual", name: virtualName, canvas: referenceCanvas });
  if (targets.length === 0) targets.push({ key: "reference", name: "", canvas: referenceCanvas });
  return targets;
}
