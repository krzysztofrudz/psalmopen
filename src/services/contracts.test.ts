import { beforeEach, expect, test, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getAppInfo, onAppInfoRequested } from "./application";
import {
  searchSongs, prepareSong, inspectSong, copyReviewSong, retryLibrary, rebuildLibraryIndex, exportSong,
  backupLibrary, saveSong, songText, finishSongbook, importDetails, importSongbook, inspectImportSong, pendingSongbook,
} from "./library";
import { setVirtualOutput, focusAudience, readAudience, reportAudienceReady, onAudienceChanged, outputFrame } from "./projection";
import { screens, route } from "./displays";
import { screenRefresh } from "../presentation/screenRefresh";
import { onOperatorChanged, selectPreview, loadOperator, previewText, sendPresentationAction } from "./presentation";
import type { ImportPreview } from "../types/generated/ImportPreview";
import type { ImportSummary } from "../types/generated/ImportSummary";
import type { IncomingSong } from "../types/generated/IncomingSong";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn() }));
test("keeps the two empty signals and audience frame separate", async () => {
  const stop = vi.fn().mockRejectedValue("disposed");
  const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
  const frame = { revision: "9007199254740993", slide: slide(1), blackout: true };
  vi.mocked(listen).mockResolvedValue(stop);
  const info = vi.fn(), operator = vi.fn(), audience = vi.fn();
  const stops = await Promise.all([onAppInfoRequested(info), onOperatorChanged(operator), onAudienceChanged(audience)]);
  expect(vi.mocked(listen).mock.calls.map(([name]) => name)).toEqual(["app-info-requested","operator-changed","audience-changed"]);
  for (const [event, receive] of vi.mocked(listen).mock.calls)
    receive({ event, id: 1, payload: event === "audience-changed" ? frame : null });
  expect(info).toHaveBeenCalledOnce();
  expect(operator).toHaveBeenCalledOnce();
  expect(audience).toHaveBeenCalledExactlyOnceWith(frame);
  await Promise.all(stops.map(dispose => dispose()));
  expect(warn).toHaveBeenCalledTimes(3);
  warn.mockRestore();
});

test("preserves nullable responses and decimal revisions", async () => {
  command.mockResolvedValue(null);
  const target = { kind: "acceptParts", revision: "9007199254740993" } as const;
  expect(await selectPreview(target)).toBeNull();
  expect(await outputFrame(null)).toBeNull();
  expect(command.mock.calls).toEqual([
    ["route", { command: { kind: "preview", target } }], ["output_frame", { shown: null }],
  ]);
});
const command = vi.mocked(invoke);
const slide = (id: number) => ({ id, entry: id, omitted: false, name: "Fixture", title: "Fixture", text: "Text" });

beforeEach(() => { command.mockReset(); });

test("ignores an older discovery result and errors after reassignment", async () => {
  const discovery = screenRefresh();
  const first = discovery.begin();
  const next = discovery.begin();
  expect(next()).toBe(true);
  expect(first()).toBe(false);
  discovery.invalidate();
  expect(next()).toBe(false);
});

test("keeps local library parameters and cancellation results", async () => {
  command.mockResolvedValue(false);
  await getAppInfo();
  await searchSongs("ż", 12, true);
  await inspectSong("2");
  await prepareSong("2", "7", "a");
  await copyReviewSong("2", "Title", [1,0]);
  await saveSong("Name", "Body", true);
  await songText("2");
  await retryLibrary();
  await rebuildLibraryIndex();
  expect(await exportSong("2")).toBe(false);
  expect(await backupLibrary()).toBe(false);
  expect(command.mock.calls).toEqual([
    ["get_app_info"], ["search_songs",{query:"ż",offset:12,reviewOnly:true}],
    ["inspect_song",{id:"2"}], ["prepare_song",{id:"2",revision:"7",choice:"a"}],
    ["copy_review_song",{id:"2",title:"Title",order:[1,0]}],
    ["save_song",{title:"Name",lyrics:"Body",splitOnBlankLines:true}], ["song_text",{id:"2"}],
    ["retry_library"], ["rebuild_library_index"], ["export_song",{id:"2"}], ["backup_library"],
  ]);
});

test("reads injected instances at call time and forwards output tokens", async () => {
  vi.stubGlobal("window", { __PSALMOPEN_AUDIENCE__: "1" });
  try {
    await setVirtualOutput(true);
    await focusAudience();
    await readAudience();
    window.__PSALMOPEN_AUDIENCE__ = "2";
    await reportAudienceReady("9007199254740993");
    await reportAudienceReady(null);
    await outputFrame("1:2:3x4");
    expect(command.mock.calls).toEqual([
      ["set_virtual_output",{enabled:true}], ["focus_audience"], ["audience_snapshot",{instance:"1"}],
      ["audience_ready",{instance:"2",revision:"9007199254740993"}],
      ["audience_ready",{instance:"2",revision:null}], ["output_frame",{shown:"1:2:3x4"}],
    ]);
  } finally { vi.unstubAllGlobals(); }
});

test("display routing excludes Preview selection", async () => {
  command.mockResolvedValue(null);
  await screens();
  const commands = [{kind:"assign",key:"b",role:"live",source:"a"}, {kind:"identify",key:null}, {kind:"detach",key:"b"}] as const;
  for (const value of commands) expect(await route(value)).toBeNull();
  expect(command.mock.calls).toEqual([["screens"], ...commands.map(command=>["route",{command}])]);
  // @ts-expect-error Preview has its own typed service.
  if (false) await route({kind:"preview",target:{kind:"queue",slideId:1}});
});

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
