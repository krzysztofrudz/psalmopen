import { invoke } from "@tauri-apps/api/core";
import { listen, type Event } from "@tauri-apps/api/event";
import type { AppInfo } from "../types/generated/AppInfo";
import type { AudienceSnapshot } from "../types/generated/AudienceSnapshot";
import type { OperatorBootstrap } from "../types/generated/OperatorBootstrap";
import type { OperatorSnapshot } from "../types/generated/OperatorSnapshot";
import type { PresentationAction } from "../types/generated/PresentationAction";
import type { ProjectionFrame } from "../types/generated/ProjectionFrame";
import type { ImportSummary } from "../types/generated/ImportSummary";
import type { QueuedSong } from "../types/generated/QueuedSong";
import type { SongSearchPage } from "../types/generated/SongSearchPage";
import type { SongMatch } from "../types/generated/SongMatch";
import type { QueueEdit } from "../types/generated/QueueEdit";
import type { Slide } from "../types/generated/Slide";
import type { Screen } from "../types/generated/Screen";
import type { Routing } from "../types/generated/Routing";
import type { PreviewState } from "../types/generated/PreviewState";
import type { PreviewTarget } from "../types/generated/PreviewTarget";

declare global {
  interface Window {
    __PSALMOPEN_AUDIENCE__?: string;
    __BADGE__?: string;
  }
}

export function getAppInfo() {
  return invoke<AppInfo>("get_app_info");
}

export async function onAppInfoRequested(receive: () => void) {
  return subscribe<null>("app-info-requested", receive);
}

async function subscribe<T>(name: string, receive: (event: Event<T>) => void) {
  const unlisten = await listen<T>(name, receive);
  return async () => {
    try {
      await unlisten();
    } catch (error) {
      console.warn("Could not stop listening for desktop events.", error);
    }
  };
}

export const loadOperator = () => invoke<OperatorBootstrap>("operator_bootstrap");
export const editQueue = (edit: QueueEdit) => invoke<OperatorBootstrap>("edit_queue", { edit });
export const songText = (id: string) => invoke<string>("song_text", { id });
export const previewText = (draft: { title: string; body: string; scripture: boolean; splitOnBlankLines: boolean }) =>
  invoke<Slide[]>("preview_text", draft);
export const screens = () => invoke<Screen[]>("screens");
export const route = (command: Exclude<Routing, { kind: "preview" }>) => invoke<null>("route", { command });
export const selectPreview = (target: PreviewTarget) =>
  invoke<PreviewState | null>("route", { command: { kind: "preview", target } satisfies Routing });
export const outputFrame = (shown: string | null) => invoke<ProjectionFrame | null>("output_frame", { shown });
export const readOperator = () => invoke<OperatorSnapshot>("operator_snapshot");
export const onOperatorChanged = (receive: () => void) => subscribe<null>("operator-changed", receive);
export const sendPresentationAction = (action: PresentationAction) =>
  invoke<OperatorSnapshot>("presentation_action", { action });
export const setVirtualOutput = (enabled: boolean) =>
  invoke<OperatorSnapshot>("set_virtual_output", { enabled });
export const focusAudience = () => invoke<void>("focus_audience");
export const searchSongs = (query: string, offset = 0) =>
  invoke<SongSearchPage>("search_songs", { query, offset });
export const importSongbook = (source: string | null) =>
  invoke<ImportSummary>("import_songbook", { source });
export const saveSong = (title: string, lyrics: string, splitOnBlankLines: boolean) =>
  invoke<SongMatch>("save_song", { title, lyrics, splitOnBlankLines });
export const enqueueSong = (id: string) => invoke<QueuedSong>("enqueue_song", { id });

export const readAudience = () =>
  invoke<AudienceSnapshot>("audience_snapshot", { instance: window.__PSALMOPEN_AUDIENCE__ });
export const onAudienceChanged = (receive: (state: AudienceSnapshot) => void) =>
  subscribe<AudienceSnapshot>("audience-changed", ({ payload }) => receive(payload));
export const reportAudienceReady = (revision: string | null) =>
  invoke<boolean>("audience_ready", { instance: window.__PSALMOPEN_AUDIENCE__, revision });
