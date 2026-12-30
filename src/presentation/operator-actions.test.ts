import { describe, expect, it } from "vitest";
import type { OperatorSnapshot } from "../types/generated/OperatorSnapshot";
import type { Screen } from "../types/generated/Screen";
import type { Slide } from "../types/generated/Slide";
import { delivery } from "./delivery";
import { actionLabel, messages, partLabel } from "./locale";
import { acceptsDrop, queueGroups } from "./queue-rows";
import { tooltipPosition } from "./tooltip";

const slide = (id: number, entry: number, omitted = false): Slide => ({
  id, entry, name: "Same title", title: "Same label", text: "Repeat", omitted,
});
const current: OperatorSnapshot = {
  revision: "9007199254740994", frameRevision: "9007199254740993",
  liveSlide: slide(2, 1), liveOrigin: {kind:"queue", entry:1, slideId:2},
  playing: true, blackout: false, confirmed: false, output: "stopped",
  canPrevious: true, canNext: false, slideCount: 2,
};
const live: Screen = {
  key: "projector", number: 2, name: "Projector", operator: false, role: "live",
  canvas: {width:1200, height:900}, confirmed: true, acknowledgedRevision: current.frameRevision,
};
const preview = {...live, key:"preview", role:"preview" as const};
const stale = {...live, acknowledgedRevision:"9007199254740992"};

describe("delivery reflects the current live frame and route", () => {
  it("counts no preview-only, absent or unavailable outputs", () => {
    expect(delivery(current, [preview], false, "Virtual")).toEqual({state:"off", targets:[]});
    expect(delivery({...current, output:"unavailable"}, [], false, "Virtual").state).toBe("unavailable");
    expect(delivery({...current, output:"unavailable"}, [live], false, "Virtual")).toEqual({
      state:"onAir", targets:[{name:"Projector", receipt:"delivered"}, {name:"Virtual", receipt:"unavailable"}],
    });
  });

  it("does not mistake old revisions for a current acknowledgement", () => {
    expect(delivery(current, [stale, preview], false, "Virtual").state).toBe("waiting");
    const opening = {...current, output:"opening" as const, confirmed:true};
    expect(delivery(opening, [live], false, "Virtual")).toEqual({
      state:"partial", targets:[{name:"Projector", receipt:"delivered"}, {name:"Virtual", receipt:"opening"}],
    });
    const active = {...opening, output:"active" as const};
    expect(delivery(active, [live], false, "Virtual").state).toBe("onAir");
    expect(delivery(active, [live], true, "Virtual").state).toBe("partial");
    expect(delivery(current, [live], true, "Virtual").state).toBe("unknown");
  });

  it("retains output status while stopped or masked without claiming visibility", () => {
    expect(delivery({...current, blackout:true}, [live], false, "Virtual").state).toBe("blackedOut");
    expect(delivery({...current, blackout:true, playing:false}, [live], false, "Virtual").state).toBe("idle");
  });
});

it("keeps the previewed occurrence distinct from the first included part and current occurrence", () => {
  const deck = [slide(1,1,true), slide(2,1), slide(3,1), slide(4,4,true)];
  const [first, skipped] = queueGroups(deck, 3, 1);
  expect([first.firstIncluded?.id, first.preview.id, first.current?.id]).toEqual([2,3,1]);
  expect(skipped.firstIncluded).toBeUndefined();
  expect(skipped.preview.id).toBe(4);
  expect(queueGroups(deck, 1)[0].preview.id).toBe(1);
});

it("allows only valid movement of whole entries or occurrences within one entry", () => {
  const part = {id:2, entry:1, whole:false};
  expect(acceptsDrop(part, {...part, id:3})).toBe(true);
  expect(acceptsDrop(part, {...part, id:4, entry:4})).toBe(false);
  expect(acceptsDrop(part, {...part, whole:true})).toBe(false);
  expect(acceptsDrop(part, part)).toBe(false);
  expect(acceptsDrop(part, undefined)).toBe(false);
  expect(acceptsDrop({...part, whole:true}, {id:4, entry:4, whole:true})).toBe(true);
});

it("composes localized labels without shortening long titles or conflating repeated occurrences", () => {
  const long = "LangesZusammengesetztesWort".repeat(4);
  for (const text of Object.values(messages)) {
    const first = actionLabel(text.playSlide, partLabel(text, long, 0), text.previewSkipped);
    expect(first).toContain(long);
    expect(first).toContain(text.previewSkipped);
    expect(first).not.toBe(actionLabel(text.playSlide, partLabel(text, long, 2), text.previewSkipped));
    expect(actionLabel(text.publish, partLabel(text, long, 0))).not.toContain(text.previewSkipped);
  }
});

it("positions large hints within an eight pixel inset and anchors short ones above or below", () => {
  expect(tooltipPosition({left:0,right:32,top:8,bottom:40}, 320, 70, 800, 600)).toEqual({x:8,y:40});
  expect(tooltipPosition({left:760,right:792,top:550,bottom:582}, 100, 80, 800, 600)).toEqual({x:692,y:470});
  expect(tooltipPosition({left:392,right:424,top:300,bottom:332}, 320, 584, 800, 600)).toEqual({x:248,y:8});
});
