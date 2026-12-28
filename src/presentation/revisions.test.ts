import { expect, test } from "vitest";
import { isNewer } from "./revisions";

test("accepts the first revision and ignores stale responses and duplicates", () => {
  const latest = { revision: "10" };
  expect(isNewer({ revision: "0" })).toBe(true);
  expect(isNewer({ revision: "9" }, latest)).toBe(false);
  expect(isNewer({ revision: "10" }, latest)).toBe(false);
  expect(isNewer({ revision: "11" }, latest)).toBe(true);
});

test("keeps revisions distinct beyond the JavaScript safe integer range", () => {
  expect(isNewer({ revision: "9007199254740993" }, { revision: "9007199254740992" })).toBe(true);
});
