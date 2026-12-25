import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { open, readFile } from "node:fs/promises";
import { join } from "node:path";

const wavHeaderSize = 58;
const sampleBytes = Float32Array.BYTES_PER_ELEMENT;

async function readAt(file, size, position) {
  const buffer = Buffer.allocUnsafe(size);
  let offset = 0;
  while (offset < size) {
    const { bytesRead } = await file.read(buffer, offset, size - offset, position + offset);
    if (!bytesRead) throw new Error("The diagnostic WAV is incomplete.");
    offset += bytesRead;
  }
  return buffer;
}

async function replay(directory) {
  const report = JSON.parse(await readFile(join(directory, "report.json"), "utf8"));
  if (report.version !== 1) throw new Error("Unsupported diagnostics report version.");
  if (!report.windows.length) throw new Error("No recognition windows were recorded.");
  if (report.audio.sampleRate !== report.engine.sampleRate) {
    console.warn(`Capture rate ${report.audio.sampleRate} Hz differs from the model's ${report.engine.sampleRate} Hz. Replaying the same samples without resampling.`);
  }
  process.env.PSALMOPEN_WHISPER_MODEL = report.engine.model;
  process.env.PSALMOPEN_AI_OFFLINE = "1";
  const { createRecognizer, recognizerConfig } = await import("./recognizer.mjs");
  assert.deepEqual(JSON.parse(JSON.stringify(recognizerConfig)), report.engine, "The replay configuration differs from the recording.");

  const file = await open(join(directory, "capture.wav"), "r");
  try {
    const header = await readAt(file, wavHeaderSize, 0);
    const dataSize = report.audio.sampleCount * sampleBytes;
    if (header.toString("ascii", 0, 4) !== "RIFF" ||
        header.toString("ascii", 8, 16) !== "WAVEfmt " ||
        header.readUInt32LE(16) !== 18 ||
        header.readUInt16LE(20) !== 3 ||
        header.readUInt16LE(22) !== 1 ||
        header.readUInt32LE(24) !== report.audio.sampleRate ||
        header.readUInt16LE(34) !== 32 ||
        header.toString("ascii", 50, 54) !== "data" ||
        header.readUInt32LE(54) !== dataSize) {
      throw new Error("The WAV does not match the diagnostic report.");
    }

    const recognizer = await createRecognizer();
    try {
      for (const window of report.windows) {
        const { index, startSample, sampleCount, result, application } = window;
        if (!Number.isSafeInteger(startSample) || !Number.isSafeInteger(sampleCount) ||
            startSample < 0 || sampleCount < 1 || sampleCount > 30 * report.engine.sampleRate ||
            startSample + sampleCount > report.audio.sampleCount) {
          throw new Error(`Window ${index} falls outside the captured audio.`);
        }
        const pcm = await readAt(file, sampleCount * sampleBytes, wavHeaderSize + startSample * sampleBytes);
        const sha256 = createHash("sha256").update(pcm).digest("hex");
        if (sha256 !== window.sha256) throw new Error(`Window ${index} does not match Whisper's original input.`);
        const replayed = result?.quiet ? null :
          await recognizer.analyze(Float32Array.from({ length: sampleCount }, (_, i) => pcm.readFloatLE(i * sampleBytes)));
        console.log(JSON.stringify({
          index,
          startSample,
          sampleCount,
          skippedQuiet: result?.quiet ?? false,
          originalRaw: result?.rawTranscript ?? null,
          replayedRaw: replayed?.transcript ?? null,
          rawMatches: replayed && typeof result?.rawTranscript === "string"
            ? replayed.transcript === result.rawTranscript : null,
          filtered: result?.transcript ?? null,
          application: application ?? null,
          originalError: result?.error ?? null,
        }));
      }
    } finally {
      await recognizer.dispose();
    }
  } finally {
    await file.close();
  }
}

const [directory, ...extra] = process.argv.slice(2);
if (!directory || extra.length) {
  console.error("Usage: node replay-diagnostics.mjs <diagnostic directory>");
  process.exitCode = 1;
} else {
  await replay(directory).catch((error) => {
    console.error(error.message);
    process.exitCode = 1;
  });
}
