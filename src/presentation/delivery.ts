import type { OperatorSnapshot } from "../types/generated/OperatorSnapshot";
import type { Screen } from "../types/generated/Screen";

type Receipt = "waiting" | "delivered" | "opening" | "unavailable" | "unknown";

export function physicalReceipt(screen: Screen, revision: string | undefined, unknown: boolean): Receipt {
  if (unknown) return "unknown";
  return screen.confirmed && screen.acknowledgedRevision === revision ? "delivered" : "waiting";
}

export function delivery(
  snapshot: OperatorSnapshot | undefined, screens: Screen[], unknown: boolean, virtualName: string,
) {
  const targets: { name: string; receipt: Receipt }[] = screens
    .filter(screen => screen.role === "live")
    .map(screen => ({ name: screen.name, receipt: physicalReceipt(screen, snapshot?.frameRevision, unknown) }));
  switch (snapshot?.output) {
    case "active":
      targets.push({ name: virtualName, receipt: snapshot.confirmed ? "delivered" : "waiting" });
      break;
    case "opening":
      targets.push({ name: virtualName, receipt: "opening" });
      break;
    case "unavailable":
      targets.push({ name: virtualName, receipt: "unavailable" });
      break;
  }
  const received = targets.filter(target => target.receipt === "delivered").length;
  const active = targets.filter(target => target.receipt !== "unavailable").length;
  let state: "idle" | "blackedOut" | "unknown" | "off" | "unavailable" | "waiting" | "partial" | "onAir";
  if (!snapshot?.playing) state = "idle";
  else if (snapshot.blackout) state = "blackedOut";
  else if (unknown && !received) state = "unknown";
  else if (received && (unknown || received < active)) state = "partial";
  else if (received) state = "onAir";
  else if (active) state = "waiting";
  else state = targets.length ? "unavailable" : "off";
  return { state, targets };
}
