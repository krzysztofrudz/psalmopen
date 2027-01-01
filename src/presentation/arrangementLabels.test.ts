import { expect, test } from "vitest";
import { arrangementLabels } from "./arrangementLabels";

test("adds IDs when valid arrangements carry the same display name", () => {
  expect(arrangementLabels([
    { id: "pl", name: "Standard" },
    { id: "en", name: "Standard" },
    { id: "short", name: null },
    { id: "full", name: "Full" },
  ])).toEqual(["Standard (pl)", "Standard (en)", "short", "Full"]);
});

test("keeps labels distinct when a name already contains the generated suffix", () => {
  expect(arrangementLabels([
    { id: "pl", name: "Standard" },
    { id: "en", name: "Standard" },
    { id: "other", name: "Standard (pl)" },
  ])).toEqual(["Standard (pl)", "Standard (en)", "Standard (pl) (other)"]);
});

test("detects labels that HTML options display identically after collapsing whitespace", () => {
  expect(arrangementLabels([
    { id: "pl", name: "Standard" },
    { id: "en", name: " Standard " },
    { id: "short", name: "Short\t \n version" },
    { id: "full", name: "Short version" },
  ])).toEqual(["Standard (pl)", "Standard (en)", "Short version (short)", "Short version (full)"]);
});
