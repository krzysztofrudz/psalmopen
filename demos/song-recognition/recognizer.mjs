import { resolve, join } from "node:path";
import { fileURLToPath } from "node:url";
import { env, pipeline } from "@huggingface/transformers";
import library from "../../src/demo-library.json" with { type: "json" };

export const sampleRate = 16_000;
export const windows = [6, 12, 18, 24, 30];
export const cache = resolve(process.env.PSALMOPEN_AI_CACHE || fileURLToPath(new URL("./.cache/", import.meta.url)));
export const model = process.env.PSALMOPEN_WHISPER_MODEL || "onnx-community/whisper-small";
export const online = process.env.PSALMOPEN_AI_OFFLINE !== "1";
const inference = { device: "cpu", dtype: "q8" };
const decoding = { language: "polish", task: "transcribe", max_new_tokens: 64 };
export const recognizerConfig = { model, sampleRate, runtimeVersion: env.version, inference, decoding };
const songs = new Map();
for (const { kind, title, text } of library) {
  if (kind !== "song") continue;
  const phrases = songs.get(title) ?? new Set();
  for (const phrase of wordPairs(text)) phrases.add(phrase);
  songs.set(title, phrases);
}

function wordPairs(text) {
  const words = text.toLowerCase().replaceAll("ł", "l").normalize("NFD")
    .replace(/\p{M}/gu, "").match(/[a-z]{2,}\b/g) ?? [];
  return new Set(words.slice(1).map((word, index) => `${words[index]} ${word}`));
}

function trigrams(phrase) {
  const text = phrase.replaceAll(" ", "");
  const grams = new Set();
  for (let i = 0; i + 3 <= text.length; i++) grams.add(text.slice(i, i + 3));
  return grams;
}

function similarPhrase(left, right) {
  const leftGrams = trigrams(left);
  const rightGrams = trigrams(right);
  if (leftGrams.size < 6 || rightGrams.size < 6) return false;
  const shared = [...leftGrams].filter((gram) => rightGrams.has(gram)).length;
  return 2 * shared / (leftGrams.size + rightGrams.size) >= 0.72;
}

export function suggestSong(transcript) {
  const phrases = wordPairs(transcript);
  const matches = [...songs].map(([title, reference]) => {
    const matched = new Set([...phrases].filter((phrase) => reference.has(phrase)));
    if (matched.size === 0) return { title, evidence: 0 };

    for (const phrase of phrases) {
      if (reference.has(phrase)) continue;
      const nearMatch = [...reference].find((candidate) => !matched.has(candidate) && similarPhrase(phrase, candidate));
      if (nearMatch) matched.add(nearMatch);
    }
    return { title, evidence: matched.size };
  }).sort((left, right) => right.evidence - left.evidence);
  const [best, runnerUp] = matches;
  return best && best.evidence >= 2 && best.evidence / phrases.size >= 0.4 &&
    best.evidence - (runnerUp?.evidence ?? 0) >= 2
    ? best.title
    : null;
}

export async function createRecognizer() {
  env.cacheDir = join(cache, "model");
  env.allowRemoteModels = online;
  const transcribe = await pipeline("automatic-speech-recognition", model, inference);
  return {
    async analyze(clip) {
      const start = performance.now();
      const { text } = await transcribe(clip, decoding);
      const decodeMs = Math.round(performance.now() - start);
      const transcript = text.trim();
      return { audioSeconds: clip.length / sampleRate, decodeMs, transcript, suggestion: suggestSong(transcript) };
    },
    dispose: () => transcribe.dispose(),
  };
}
