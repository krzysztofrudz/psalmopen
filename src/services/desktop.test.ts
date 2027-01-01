import { beforeEach, expect, test, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { finishSongbook, importDetails, importSongbook, inspectImportSong, loadOperator, pendingSongbook, previewText,
  sendPresentationAction } from "./desktop";
import type { ImportPreview } from "../types/generated/ImportPreview";
import type { ImportSummary } from "../types/generated/ImportSummary";
import type { IncomingSong } from "../types/generated/IncomingSong";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
const command = vi.mocked(invoke);
const slide = (id: number) => ({ id, entry: id, omitted: false, name: "Fixture", title: "Fixture", text: "Text" });

beforeEach(() => { command.mockReset(); });

test("sends clicked and selected Preview publication as distinct targets", async () => {
  command.mockResolvedValue(null);
  await sendPresentationAction({ kind: "libraryPart", snapshot: "7", index: 3 });
  await sendPresentationAction({ kind: "publishPreview", revision: "9" });
  expect(command.mock.calls).toEqual([
    ["presentation_action", { action: { kind: "libraryPart", snapshot: "7", index: 3 } }],
    ["presentation_action", { action: { kind: "publishPreview", revision: "9" } }],
  ]);
});

test("stages a mixed import and sends cancellation without accepting review rows", async () => {
  const pending = { token: "1", ready: 1, review: 1, invalid: 0 };
  command.mockResolvedValueOnce(pending).mockResolvedValueOnce(null);
  expect(await importSongbook("Fixture")).toEqual(pending);
  expect(await finishSongbook(pending.token, null)).toBeNull();
  expect(command.mock.calls).toEqual([
    ["import_songbook", { source: "Fixture" }],
    ["finish_songbook", { token: "1", keepReview: null }],
  ]);
});

test("can recover and cancel a staged import after losing the original token", async () => {
  const pending = { token: "7", ready: 1, review: 1, invalid: 0 };
  command.mockResolvedValueOnce(pending).mockResolvedValueOnce(null);
  const restored = await pendingSongbook();
  expect(restored).toEqual(pending);
  await finishSongbook(restored!.token, null);
  expect(command.mock.calls).toEqual([
    ["pending_songbook"],
    ["finish_songbook", { token: "7", keepReview: null }],
  ]);
});

test("keeps the staged item index separate from the original field location", async () => {
  const review = { state: "order_review", reason: "orderToken", field: "Songs[14].Sequence" };
  const page: ImportPreview = {
    token: "7", ready: 12, review: 1, invalid: 2, unmapped: 3,
    details: ["Songs[3].Capo"],
    items: [{ index: 12, sourceIndex: 14, title: "Fixture", review, identityConflict: false }],
    previousOffset: 0, nextOffset: null,
  };
  const inspection: IncomingSong = {
    parts: ["Synthetic definition"], review, existingId: null, existingReview: false, identityConflict: false,
  };
  command.mockResolvedValueOnce(page).mockResolvedValueOnce(inspection);
  const result = await importDetails("7", 12);
  expect(result).toEqual(page);
  expect(await inspectImportSong(result.token, result.items[0].index)).toEqual(inspection);
  expect(command.mock.calls).toEqual([
    ["import_details", { token: "7", offset: 12 }],
    ["inspect_import_song", { token: "7", index: 12 }],
  ]);
});

test.each([false, true])("confirms playable songs with keepReview=%s and returns separate counts", async keepReview => {
  const summary: ImportSummary = {
    imported: 2, duplicates: 0, invalid: 1, unmapped: 3, orderRejected: 1, orderIssue: null,
    retainedForReview: Number(keepReview), skippedReview: Number(!keepReview), identityConflicts: 0,
  };
  command.mockResolvedValue(summary);
  expect(await finishSongbook("7", keepReview)).toEqual(summary);
  expect(command).toHaveBeenCalledExactlyOnceWith("finish_songbook", { token: "7", keepReview });
});

test("restarts queue pagination on a revision mismatch without mixing slides", async () => {
  const metadata = (revision: string) => ({
    queueRevision: revision,
    state: { revision },
    preview: { revision: "0", target: null, slideCount: 0 },
    remainingCapacity: 0,
  });
  command
    .mockResolvedValueOnce(metadata("1"))
    .mockResolvedValueOnce({ slides: [slide(1)], nextOffset: 1 })
    .mockResolvedValueOnce(null)
    .mockResolvedValueOnce(metadata("2"))
    .mockResolvedValueOnce({ slides: [slide(2)], nextOffset: null });

  expect((await loadOperator()).deck).toEqual([slide(2)]);
  expect(command.mock.calls).toEqual([
    ["operator_bootstrap"],
    ["slide_page", { preview: false, revision: "1", offset: 0 }],
    ["slide_page", { preview: false, revision: "1", offset: 1 }],
    ["operator_bootstrap"],
    ["slide_page", { preview: false, revision: "2", offset: 0 }],
  ]);
});

test("does not fetch another page for a superseded draft", async () => {
  let active = true;
  command.mockImplementationOnce(async () => {
    active = false;
    return { slides: [slide(1)], nextOffset: 1 };
  });
  const draft = { title: "Fixture", body: "Lyric", scripture: false, splitOnBlankLines: true };
  await expect(previewText(draft, () => active)).resolves.toBeNull();
  expect(command).toHaveBeenCalledExactlyOnceWith("preview_text", { ...draft, offset: 0 });
});

test("restarts only Preview after its revision changes while loading the queue", async () => {
  const metadata = (revision: string) => ({
    queueRevision: "1",
    state: { revision },
    preview: { revision, target: { kind: "library", songId: "1", index: 0 }, slideCount: 1 },
    remainingCapacity: 0,
  });
  let bootstraps = 0;
  command.mockImplementation(async (name, args) => {
    if (name === "operator_bootstrap") return metadata(String(++bootstraps));
    if (!args || typeof args !== "object" || !("preview" in args)) throw new Error(name);
    if (args.preview && "revision" in args && args.revision === "1") return null;
    return { slides: [slide(args.preview ? 2 : 1)], nextOffset: null };
  });
  const result = await loadOperator();
  expect(result.deck).toEqual([slide(1)]);
  expect(result.preview.slides).toEqual([slide(2)]);
  expect(command.mock.calls.filter(([name, args]) =>
    name === "slide_page" && args && typeof args === "object" && "preview" in args && !args.preview,
  )).toHaveLength(1);
});
