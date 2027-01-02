import { beforeEach, expect, test, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { PreviewSelection } from "./previewSelection.svelte";
import { editQueue, enqueueSong, previewText, readOperator, type LoadedOperator } from "../services/presentation";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
const command = vi.mocked(invoke);
beforeEach(() => command.mockReset());

function deferred() {
  let resolve!: (value: unknown) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<unknown>((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}

const revision = "9007199254740993";
const choice = { kind: "reviewPart", revision: "9007199254740992", index: 1 } as const;
const preview = {
  revision, target: { kind: "review", songId: "7", index: 1 }, slideCount: 2,
  missingMarker: 3, library: null,
};
const metadata = { queueRevision: "4", preview, state: { revision }, remainingCapacity: 8 };
const empty = { slides: [], nextOffset: null };
const slides = [1,2].map(id => ({ id, entry: 1, title: "Test", name: "Test", text: `Part ${id}`, omitted: false }));

function operator() {
  const apply = vi.fn(() => true);
  const update = vi.fn<(data: LoadedOperator) => void>();
  const selection = new PreviewSelection(apply, update, error => error === "Stale preview" ? "stalePreview" : undefined);
  return { selection, apply, update };
}

test("B rejects on the prior review revision while A is paging; only a fresh read recovers A", async () => {
  const { selection, apply, update } = operator();
  const reveal = vi.fn();
  const page = deferred(), started = deferred(), boot = deferred();
  command.mockResolvedValueOnce(preview)
    .mockImplementationOnce(() => { started.resolve(null); return page.promise; })
    .mockRejectedValueOnce("Stale preview")
    .mockImplementationOnce(async () => { boot.resolve(null); return metadata; })
    .mockResolvedValueOnce(empty)
    .mockResolvedValueOnce({ slides: [slides[0]], nextOffset: 1 })
    .mockResolvedValueOnce({ slides: [slides[1]], nextOffset: null });
  const a = selection.open(choice, reveal);
  await started.promise;
  expect(selection.partRestriction).toBeUndefined();
  const b = selection.open({ ...choice, index: 0 }, reveal);
  await boot.promise;
  expect(selection.partRestriction).toBe("previewLoading");
  expect(selection.loading).toBe(true);
  expect(selection.problem).toBe("stalePreview");
  page.resolve({ slides, nextOffset: null });
  await Promise.all([a,b]);
  expect(selection.loading || selection.retryNeeded).toBe(false);
  expect(selection.partRestriction).toBeUndefined();
  expect(selection.problem).toBe("stalePreview");
  expect(apply).not.toHaveBeenCalled();
  expect(reveal).not.toHaveBeenCalled();
  expect(update.mock.calls[0][0].preview).toEqual({ ...preview, slides });
  expect(command.mock.calls.map(([name]) => name)).toEqual([
    "route","slide_page","route","operator_bootstrap","slide_page","slide_page","slide_page",
  ]);
  expect(command).toHaveBeenLastCalledWith("slide_page", { preview: true, revision, offset: 1 });
});

test.each(["dispose","success","failure"])("obsolete reconciliation stays silent: %s", async outcome => {
  const { selection, apply, update } = operator();
  const started = deferred(), boot = deferred(), c = deferred();
  command.mockResolvedValueOnce(null)
    .mockImplementationOnce(() => { started.resolve(null); return boot.promise; })
    .mockReturnValueOnce(c.promise);
  const b = selection.open(choice);
  await started.promise;
  if (outcome === "dispose") selection.dispose();
  const newer = selection.open({kind:"queue",slideId:2});
  if (outcome === "failure") boot.reject("late");
  else boot.resolve(metadata);
  await b;
  expect(update).not.toHaveBeenCalled();
  expect(selection.loading).toBe(true);
  expect(selection.retryNeeded).toBe(false);
  c.resolve({ revision:"9007199254740994", slideCount:0, target:{kind:"queue",slideId:2} });
  await newer;
  expect(apply).toHaveBeenCalledTimes(outcome === "dispose" ? 0 : 1);
  if (outcome !== "dispose") expect(selection.problem).toBeUndefined();
});

test("incomplete Preview and failed recovery require explicit read-only retry; empty is valid", async () => {
  const { selection, update } = operator();
  command.mockResolvedValueOnce(preview).mockResolvedValueOnce(empty).mockRejectedValueOnce("offline")
    .mockResolvedValueOnce({ ...metadata, preview:{...preview,target:null,slideCount:0} }).mockResolvedValueOnce(empty);
  await selection.open(choice);
  expect(selection.retryNeeded).toBe(true);
  expect(selection.partRestriction).toBe("previewRetry");
  await selection.open(choice);
  await selection.open({kind:"libraryPart",snapshot:"7",index:0});
  expect(command).toHaveBeenCalledTimes(3);
  const retry = selection.retry();
  expect(selection.partRestriction).toBe("previewLoading");
  await retry;
  expect(selection.partRestriction).toBeUndefined();
  expect(selection.retryNeeded || selection.loading).toBe(false);
  expect(update.mock.calls[0][0].preview.target).toBeNull();
  expect(command.mock.calls.map(([name])=>name)).toEqual(["route","slide_page","operator_bootstrap","operator_bootstrap","slide_page"]);
});

test("queue selection remains available after failed Preview recovery", async () => {
  const { selection, apply } = operator();
  const target = { kind:"queue", slideId:2 } as const;
  command.mockRejectedValueOnce("Stale preview").mockRejectedValueOnce("offline")
    .mockResolvedValueOnce({ revision, target, slideCount:0 });
  await selection.open(choice);
  expect(selection.partRestriction).toBe("previewRetry");
  await selection.open(target);
  expect(selection.partRestriction).toBeUndefined();
  expect(apply).toHaveBeenCalledOnce();
});

test("queue and Preview can read during a draft, and a cancelled draft never starts", async () => {
  const draft = {title:"T",body:"Body",scripture:false,splitOnBlankLines:true};
  const started = deferred(), pending = deferred();
  command.mockImplementationOnce(() => { started.resolve(null); return pending.promise; })
    .mockResolvedValueOnce(metadata).mockResolvedValueOnce(empty).mockResolvedValueOnce({slides,nextOffset:null})
    .mockResolvedValueOnce({presentation:metadata,firstSlideId:1}).mockResolvedValueOnce(empty)
    .mockResolvedValueOnce({slides,nextOffset:null}).mockResolvedValueOnce(metadata.state);
  const first = previewText(draft);
  await started.promise;
  const second = previewText(draft,()=>false);
  expect((await editQueue({kind:"rehearsal"})).preview.slides).toEqual(slides);
  expect((await enqueueSong("7","8")).firstSlideId).toBe(1);
  expect(await readOperator()).toEqual(metadata.state);
  expect(command).toHaveBeenCalledWith("edit_queue",{edit:{kind:"rehearsal"}});
  expect(command).toHaveBeenCalledWith("enqueue_song",{id:"7",snapshot:"8"});
  expect(command).toHaveBeenLastCalledWith("operator_snapshot");
  pending.resolve(empty);
  expect(await first).toEqual([]);
  expect(await second).toBeNull();
  expect(command).toHaveBeenCalledTimes(8);
});
