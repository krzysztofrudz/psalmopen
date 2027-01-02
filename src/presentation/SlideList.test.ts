import { render } from "svelte/server";
import { expect, test } from "vitest";
import SlideList from "./SlideList.svelte";
import { messages } from "./locale";

test.each(["en", "pl"] as const)("part titles and eyes explain recovery in %s", language => {
  const text = messages[language];
  const view = (selectReason?: string) => render(SlideList, {
    props: {
      slides: [{ id: 1, entry: 1, title: "Test", name: "Test", text: "First", omitted: false }],
      selected: 0, text, liveLabel: text.current, select: () => {}, selectReason,
    },
  }).body;
  for (const reason of [text.previewLoading, text.previewRetry]) {
    const body = view(reason);
    const title = body.match(/<button[^>]*class="row-title"[^>]*>/)?.[0] ?? "";
    expect(title).toContain("disabled");
    const id = title.match(/aria-describedby="([^"]+)"/)?.[1];
    const description = body.match(/<span hidden[^>]*id="([^"]+)"[^>]*>([^<]+)<\/span>/);
    expect(description?.slice(1)).toEqual([id, reason]);
    const eye = body.match(/<button[^>]*data-icon="eye"[^>]*>/)?.[0] ?? "";
    expect(eye).toContain('aria-disabled="true"');
    expect(eye).toContain(reason);
  }
  const available = view();
  expect(available).not.toContain("aria-describedby");
  expect(available).toContain('aria-disabled="false"');
});
