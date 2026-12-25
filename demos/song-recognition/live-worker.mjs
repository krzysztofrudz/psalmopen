import { usableTranscript } from "./live-transcript.mjs";

const port = process.parentPort;

try {
  const { createRecognizer, sampleRate, recognizerConfig } = await import("./recognizer.mjs");
  const recognizer = await createRecognizer();
  port.on("message", async ({ data }) => {
    try {
      const { samples } = data;
      const rms = Math.sqrt(samples.reduce((sum, sample) => sum + sample * sample, 0) / samples.length);
      // Avoid feeding near-silence to Whisper, which may invent words without a signal.
      const quiet = rms < 0.0015;
      const result = quiet
        ? { audioSeconds: samples.length / sampleRate, decodeMs: 0, transcript: "", suggestion: null }
        : await recognizer.analyze(samples);
      const transcript = usableTranscript(result.transcript, samples.length < 6 * sampleRate);
      port.postMessage({
        type: "result",
        result: {
          ...result,
          ...(data.diagnostic ? { rawTranscript: result.transcript } : {}),
          transcript,
          suggestion: transcript ? result.suggestion : null,
          quiet,
        },
      });
    } catch (error) {
      port.postMessage({ type: "analysis-error", message: error.message });
    }
  });
  port.postMessage({ type: "ready", config: recognizerConfig });
} catch (error) {
  const message = error.code === "ERR_MODULE_NOT_FOUND"
    ? "Install the song recognition demo dependencies before listening."
    : error.message;
  port.postMessage({ type: "load-error", message });
}
