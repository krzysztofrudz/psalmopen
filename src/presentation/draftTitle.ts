export function draftTitleTooLong(title: string): boolean {
  // Rust's str::trim uses Unicode White_Space, which differs from JavaScript's trim.
  const nonWhitespace = /\P{White_Space}/gu;
  const first = nonWhitespace.exec(title);
  if (!first) return false;

  let index = first.index;
  for (let length = 0; length < 160 && index < title.length; length++) {
    index += (title.codePointAt(index) ?? 0) > 0xffff ? 2 : 1;
  }

  // Only a non-whitespace scalar beyond this boundary can make the trimmed title too long.
  nonWhitespace.lastIndex = index;
  return nonWhitespace.test(title);
}
