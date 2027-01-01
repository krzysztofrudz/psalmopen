import { invoke } from "@tauri-apps/api/core";
import { listen, type Event } from "@tauri-apps/api/event";
import type { AppInfo } from "../types/generated/AppInfo";
import type { AudienceSnapshot } from "../types/generated/AudienceSnapshot";
import type { OperatorBootstrap } from "../types/generated/OperatorBootstrap";
import type { OperatorSnapshot } from "../types/generated/OperatorSnapshot";
import type { PresentationAction } from "../types/generated/PresentationAction";
import type { ProjectionFrame } from "../types/generated/ProjectionFrame";
import type { ImportSummary } from "../types/generated/ImportSummary";
import type { ImportPreview } from "../types/generated/ImportPreview";
import type { IncomingSong } from "../types/generated/IncomingSong";
import type { SongInspection } from "../types/generated/SongInspection";
import type { QueuedSong } from "../types/generated/QueuedSong";
import type { SongSearchPage } from "../types/generated/SongSearchPage";
import type { SongMatch } from "../types/generated/SongMatch";
import type { QueueEdit } from "../types/generated/QueueEdit";
import type { Slide } from "../types/generated/Slide";
import type { SlidePage } from "../types/generated/SlidePage";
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

export type LoadedPreview = PreviewState & { slides: Slide[] };
export type LoadedOperator = OperatorBootstrap & { deck: Slide[]; preview: LoadedPreview };

function slideStream() {
  let inFlight = Promise.resolve();
  return (read: (offset: number) => Promise<SlidePage | null>, active = () => true) => {
    const stream = inFlight.then(async () => {
      const slides: Slide[] = [];
      let offset = 0;
      while (active()) {
        const page = await read(offset);
        if (!page || !active()) return null;
        slides.push(...page.slides);
        if (page.nextOffset === null) return slides;
        offset = page.nextOffset;
      }
      return null;
    });
    inFlight = stream.then(() => undefined, () => undefined);
    return stream;
  };
}

const queueStream = slideStream();
const previewStream = slideStream();
const draftStream = slideStream();
const bootstrap = () => invoke<OperatorBootstrap>("operator_bootstrap");
const slidePage = (preview: boolean, revision: string, offset: number) =>
  invoke<SlidePage | null>("slide_page", { preview, revision, offset });

async function loadPreview(preview: PreviewState, active?: () => boolean): Promise<LoadedPreview | null> {
  const slides = preview.slideCount
    ? await previewStream(offset => slidePage(true, preview.revision, offset), active)
    : [];
  return slides && { ...preview, slides };
}

async function loadPages(data: OperatorBootstrap): Promise<LoadedOperator> {
  let queue: { revision: string; slides: Slide[] } | undefined;
  let staged: LoadedPreview | undefined;
  for (;;) {
    const [deck, preview] = await Promise.all([
      queue?.revision === data.queueRevision
        ? queue.slides
        : queueStream(offset => slidePage(false, data.queueRevision, offset)),
      staged?.revision === data.preview.revision ? staged : loadPreview(data.preview),
    ]);
    if (deck && preview) return { ...data, deck, preview };
    if (deck) queue = { revision: data.queueRevision, slides: deck };
    if (preview) staged = preview;
    data = await bootstrap();
  }
}

export const loadOperator = async () => loadPages(await bootstrap());
export const editQueue = async (edit: QueueEdit) =>
  loadPages(await invoke<OperatorBootstrap>("edit_queue", { edit }));
export const songText = (id: string) => invoke<string>("song_text", { id });
export const previewText = (
  draft: { title: string; body: string; scripture: boolean; splitOnBlankLines: boolean },
  active?: () => boolean,
) => draftStream(offset => invoke<SlidePage>("preview_text", { ...draft, offset }), active);
export const screens = () => invoke<Screen[]>("screens");
export const route = (command: Exclude<Routing, { kind: "preview" }>) => invoke<null>("route", { command });
export const selectPreview = async (target: PreviewTarget, active?: () => boolean) => {
  const state = await invoke<PreviewState | null>("route", { command: { kind: "preview", target } satisfies Routing });
  return state && loadPreview(state, active);
};
export const outputFrame = (shown: string | null) => invoke<ProjectionFrame | null>("output_frame", { shown });
export const readOperator = () => invoke<OperatorSnapshot>("operator_snapshot");
export const onOperatorChanged = (receive: () => void) => subscribe<null>("operator-changed", receive);
export const sendPresentationAction = (action: PresentationAction) =>
  invoke<OperatorSnapshot | null>("presentation_action", { action });
export const setVirtualOutput = (enabled: boolean) =>
  invoke<OperatorSnapshot>("set_virtual_output", { enabled });
export const focusAudience = () => invoke<void>("focus_audience");
export const searchSongs = (query: string, offset = 0, reviewOnly = false) =>
  invoke<SongSearchPage>("search_songs", { query, offset, reviewOnly });
export const importSongbook = (source: string | null) =>
  invoke<ImportPreview>("import_songbook", { source });
export const pendingSongbook = () => invoke<ImportPreview | null>("pending_songbook");
export const importDetails = (token: string, offset: number) =>
  invoke<ImportPreview>("import_details", { token, offset });
export const inspectImportSong = (token: string, index: number) =>
  invoke<IncomingSong>("inspect_import_song", { token, index });
export const finishSongbook = (token: string, keepReview: boolean | null) =>
  invoke<ImportSummary | null>("finish_songbook", { token, keepReview });
export const inspectSong = (id: string) => invoke<SongInspection>("inspect_song", { id });
export const exportSong = (id: string) => invoke<boolean>("export_song", { id });
export const retryLibrary = () => invoke<void>("retry_library");
export const rebuildLibraryIndex = () => invoke<void>("rebuild_library_index");
export const backupLibrary = () => invoke<boolean>("backup_library");
export const copyReviewSong = (id: string, title: string, order: number[]) =>
  invoke<SongMatch>("copy_review_song", { id, title, order });
export const saveSong = (title: string, lyrics: string, splitOnBlankLines: boolean) =>
  invoke<SongMatch>("save_song", { title, lyrics, splitOnBlankLines });
export const prepareSong = (id: string, revision: string, choice: string) =>
  invoke<SongMatch>("prepare_song", { id, revision, choice });
export const enqueueSong = async (id: string, snapshot?: string) => {
  const queued = await invoke<QueuedSong>("enqueue_song", { id, snapshot });
  return { ...queued, presentation: await loadPages(queued.presentation) };
};

export const readAudience = () =>
  invoke<AudienceSnapshot>("audience_snapshot", { instance: window.__PSALMOPEN_AUDIENCE__ });
export const onAudienceChanged = (receive: (state: AudienceSnapshot) => void) =>
  subscribe<AudienceSnapshot>("audience-changed", ({ payload }) => receive(payload));
export const reportAudienceReady = (revision: string | null) =>
  invoke<boolean>("audience_ready", { instance: window.__PSALMOPEN_AUDIENCE__, revision });
