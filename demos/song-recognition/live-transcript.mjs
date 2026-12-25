export function usableTranscript(text, shortClip) {
  const words = text.toLowerCase().match(/\p{L}+/gu) ?? [];
  if (new Set(words).size < (shortClip ? 2 : 3)) return "";

  const triples = new Set(words.slice(2).map((word, index) => `${words[index]} ${words[index + 1]} ${word}`));
  // Whisper can loop on the same short phrase over backing music.
  return words.length > 10 && triples.size / (words.length - 2) < 0.4 ? "" : text;
}
