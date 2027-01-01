import { expect, test } from "vitest";
import { draftTitleTooLong } from "./draftTitle";

test("counts Unicode scalars and trims the same whitespace as Rust", () => {
  const boundary = "🎵".repeat(160);
  expect(draftTitleTooLong(`\u0085 ${boundary}\u00a0`)).toBe(false);
  expect(draftTitleTooLong(`${boundary}a`)).toBe(true);
  expect(draftTitleTooLong(`\uFEFF${boundary}`)).toBe(true);
  expect(draftTitleTooLong(`e\u0301`.repeat(81))).toBe(true);
});

test("handles long whitespace runs without changing which scalars count", () => {
  const spaces = " ".repeat(40_000);
  expect(draftTitleTooLong(`A${spaces}B`)).toBe(true);
  expect(draftTitleTooLong(`${spaces}${"🎵".repeat(160)}${spaces}`)).toBe(false);
  expect(draftTitleTooLong(spaces)).toBe(false);
});
