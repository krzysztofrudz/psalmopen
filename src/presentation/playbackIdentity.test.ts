import { expect, test } from "vitest";
import type { LiveOrigin } from "../types/generated/LiveOrigin";
import { currentLibraryPart } from "./playbackIdentity";

test("marks the actual repeat only for the same song, revision and arrangement", () => {
  const identity = { songId: "1", revision: "1", arrangement: "long" };
  const live: Extract<LiveOrigin, {kind: "library"}> = {
    kind: "library", identity, index: 3, occurrence: { orderPosition: 3, slideIndex: 0 },
  };
  expect(currentLibraryPart({ ...identity }, live)).toBe(3);
  expect(currentLibraryPart({ ...identity, songId: "2" }, live)).toBeUndefined();
  expect(currentLibraryPart({ ...identity, revision: "2" }, live)).toBeUndefined();
  expect(currentLibraryPart({ ...identity, arrangement: "short" }, live)).toBeUndefined();
  expect(currentLibraryPart(identity, undefined)).toBeUndefined();
});
