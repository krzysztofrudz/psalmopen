import type { ArrangementChoice } from "../types/generated/ArrangementChoice";

export function arrangementLabels(choices: readonly ArrangementChoice[]) {
  // Match HTML option text: collapse runs of ASCII whitespace and strip the ends.
  const labels = choices.map(choice => (choice.name ?? choice.id)
    .replace(/[ \t\n\f\r]+/g, " ").replace(/^ | $/g, ""));
  const counts = new Map<string, number>();
  for (const label of labels) counts.set(label, (counts.get(label) ?? 0) + 1);
  const withId = (label: string, index: number) => choices[index].name ? `${label} (${choices[index].id})` : choices[index].id;
  const distinct = labels.map((label, index) => counts.get(label) === 1 ? label : withId(label, index));
  // An authored label could itself be identical to one of the generated labels.
  return new Set(distinct).size === choices.length ? distinct : labels.map(withId);
}
