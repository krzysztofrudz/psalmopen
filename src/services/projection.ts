import { invoke, subscribe } from "./ipc";
import type { AudienceSnapshot } from "../types/generated/AudienceSnapshot";
import type { OperatorSnapshot } from "../types/generated/OperatorSnapshot";
import type { ProjectionFrame } from "../types/generated/ProjectionFrame";

declare global {
  interface Window {
    __PSALMOPEN_AUDIENCE__?: string;
    __BADGE__?: string;
  }
}

export const outputFrame = (shown: string | null) => invoke<ProjectionFrame | null>("output_frame", { shown });
export const setVirtualOutput = (enabled: boolean) =>
  invoke<OperatorSnapshot>("set_virtual_output", { enabled });
export const focusAudience = () => invoke<void>("focus_audience");
export const readAudience = () =>
  invoke<AudienceSnapshot>("audience_snapshot", { instance: window.__PSALMOPEN_AUDIENCE__ });
export const onAudienceChanged = (receive: (state: AudienceSnapshot) => void) =>
  subscribe<AudienceSnapshot>("audience-changed", ({ payload }) => receive(payload));
export const reportAudienceReady = (revision: string | null) =>
  invoke<boolean>("audience_ready", { instance: window.__PSALMOPEN_AUDIENCE__, revision });
