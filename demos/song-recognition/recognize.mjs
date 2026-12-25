import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { exampleAudio, examples } from "./examples.mjs";
import { cache, createRecognizer, model, online, sampleRate, windows } from "./recognizer.mjs";

function readWav(bytes) {
  const formatError = new Error("Provide a non-empty 16-bit PCM WAV file, mono, at 16000 Hz.");
  if (bytes.toString("ascii", 0, 4) !== "RIFF" || bytes.toString("ascii", 8, 12) !== "WAVE") throw formatError;

  let validFormat = false;
  for (let offset = 12; offset + 8 <= bytes.length;) {
    const type = bytes.toString("ascii", offset, offset + 4);
    const size = bytes.readUInt32LE(offset + 4);
    const start = offset + 8;
    if (start + size > bytes.length) throw formatError;
    if (type === "fmt " && size >= 16) {
      validFormat = bytes.readUInt16LE(start) === 1 && bytes.readUInt16LE(start + 2) === 1 &&
        bytes.readUInt32LE(start + 4) === sampleRate && bytes.readUInt16LE(start + 14) === 16;
    }
    if (type === "data") {
      if (!validFormat || size === 0 || size % 2 !== 0) throw formatError;
      const length = Math.min(size / 2, windows.at(-1) * sampleRate);
      return Float32Array.from({ length }, (_, index) => bytes.readInt16LE(start + index * 2) / 32768);
    }
    offset = start + size + size % 2;
  }
  throw formatError;
}

async function analyze(recognizer, audio) {
  const length = Math.min(audio.length, windows.at(-1) * sampleRate);
  const limits = new Set(windows.map((seconds) => Math.min(seconds * sampleRate, length)));
  const results = [];
  for (const limit of limits) {
    results.push(await recognizer.analyze(audio.subarray(0, limit)));
  }
  return results;
}

async function main() {
  const [input, ...extra] = process.argv.slice(2);
  if (!input || input === "--help" || extra.length) {
    console.log("Usage: node recognize.mjs --benchmark | <16-kHz mono PCM WAV file>");
    process.exitCode = !input || extra.length ? 1 : 0;
    return;
  }
  const benchmark = input === "--benchmark";
  const singleInput = benchmark ? null : readWav(await readFile(input));
  const recognizer = await createRecognizer();
  try {
    if (!benchmark) {
      console.log(JSON.stringify({ file: input, model, windows: await analyze(recognizer, singleInput) }, null, 2));
      return;
    }
    const directory = join(cache, "audio");
    for (const example of examples) {
      const audio = readWav(await exampleAudio(example, directory, online));
      const results = await analyze(recognizer, audio);
      console.log(JSON.stringify({ model, title: example.title, expected: example.expected, windows: results }));
    }
    const silence = await analyze(recognizer, new Float32Array(windows.at(-1) * sampleRate));
    console.log(JSON.stringify({ model, title: "Silence", expected: null, windows: silence }));
  } finally {
    await recognizer.dispose();
  }
}

main().catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
