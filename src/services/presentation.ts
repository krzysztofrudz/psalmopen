import { invoke, subscribe } from "./ipc";
import type { OperatorBootstrap } from "../types/generated/OperatorBootstrap";
import type { OperatorSnapshot } from "../types/generated/OperatorSnapshot";
import type { PresentationAction } from "../types/generated/PresentationAction";
import type { QueuedSong } from "../types/generated/QueuedSong";
import type { QueueEdit } from "../types/generated/QueueEdit";
import type { Slide } from "../types/generated/Slide";
import type { SlidePage } from "../types/generated/SlidePage";
import type { Routing } from "../types/generated/Routing";
import type { PreviewState } from "../types/generated/PreviewState";
import type { PreviewTarget } from "../types/generated/PreviewTarget";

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
  if (slides && slides.length !== preview.slideCount) throw new Error("Incomplete Preview");
  return slides && { ...preview, slides };
}

async function loadPages(data: OperatorBootstrap, active = () => true): Promise<LoadedOperator> {
  let queue: { revision: string; slides: Slide[] } | undefined;
  let staged: LoadedPreview | undefined;
  while (active()) {
    const [deck, preview] = await Promise.all([
      queue?.revision === data.queueRevision
        ? queue.slides
        : queueStream(offset => slidePage(false, data.queueRevision, offset), active),
      staged?.revision === data.preview.revision ? staged : loadPreview(data.preview, active),
    ]);
    if (!active()) break;
    if (deck && preview) return { ...data, deck, preview };
    if (deck) queue = { revision: data.queueRevision, slides: deck };
    if (preview) staged = preview;
    data = await bootstrap();
  }
  throw new Error("Operator read superseded");
}

export const loadOperator = async (active?: () => boolean) => loadPages(await bootstrap(), active);
export const editQueue = async (edit: QueueEdit) =>
  loadPages(await invoke<OperatorBootstrap>("edit_queue", { edit }));
export const previewText = (
  draft: { title: string; body: string; scripture: boolean; splitOnBlankLines: boolean },
  active?: () => boolean,
) => draftStream(offset => invoke<SlidePage>("preview_text", { ...draft, offset }), active);
export const selectPreview = async (target: PreviewTarget, active?: () => boolean) => {
  const state = await invoke<PreviewState | null>("route", { command: { kind: "preview", target } satisfies Routing });
  return state && loadPreview(state, active);
};
export const readOperator = () => invoke<OperatorSnapshot>("operator_snapshot");
export const onOperatorChanged = (receive: () => void) => subscribe<null>("operator-changed", receive);
export const sendPresentationAction = (action: PresentationAction) =>
  invoke<OperatorSnapshot | null>("presentation_action", { action });
export const enqueueSong = async (id: string, snapshot?: string) => {
  const queued = await invoke<QueuedSong>("enqueue_song", { id, snapshot });
  return { ...queued, presentation: await loadPages(queued.presentation) };
};
