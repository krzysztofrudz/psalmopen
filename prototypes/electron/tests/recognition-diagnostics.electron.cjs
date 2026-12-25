const assert = require("node:assert/strict");
const { createHash } = require("node:crypto");
const { EventEmitter } = require("node:events");
const { mkdtempSync, readFileSync, readdirSync, rmSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { join } = require("node:path");
const { app, BrowserWindow, dialog, utilityProcess } = require("electron");
const { root, startTestApp, until } = require("./fixtures/electron-app.cjs");

startTestApp();

async function run(directory) {
  const [operator] = BrowserWindow.getAllWindows();
  const ui = (source) => operator.webContents.executeJavaScript(source);
  const click = (id) => ui(`document.getElementById(${JSON.stringify(id)}).click()`);
  const text = (id) => ui(`document.getElementById(${JSON.stringify(id)}).textContent`);
  const status = (pattern) => until(async () => pattern.test(await text("recognition-status")), String(pattern));
  const requests = [];
  let foldersRequested = 0;
  const config = { model: "test-model", sampleRate: 16_000, decoding: { language: "polish" } };
  dialog.showOpenDialog = async () => {
    foldersRequested++;
    return { canceled: false, filePaths: [directory] };
  };
  utilityProcess.fork = () => {
    const child = new EventEmitter();
    child.kill = () => true;
    child.postMessage = ({ samples, diagnostic }) => {
      requests.push({ samples, diagnostic });
      queueMicrotask(() => child.emit("message", {
        type: "result",
        result: {
          audioSeconds: samples.length / 16_000,
          decodeMs: 1,
          quiet: false,
          transcript: "Tekst po filtrze.",
          suggestion: null,
          ...(diagnostic ? { rawTranscript: "Surowy tekst modelu." } : {}),
        },
      }));
    };
    queueMicrotask(() => child.emit("message", { type: "ready", config }));
    return child;
  };

  await until(() => ui("document.getElementById('publish')?.disabled === false"), "operator view");
  await ui(readFileSync(join(__dirname, "fixtures", "controlled-microphone.js"), "utf8"));
  await ui(readFileSync(join(root, "ui", "microphone-worklet.js"), "utf8"));

  await click("listen");
  await status(/Listening — play/);
  await ui("feedMicrophone(4352)");
  await click("stop-listening");
  await status(/transcript complete/);
  assert.equal(foldersRequested, 0);
  assert.deepEqual(readdirSync(directory), []);
  assert.equal(requests[0].diagnostic, false);

  await click("record-diagnostics");
  await click("listen");
  await status(/Listening — play/);
  await ui("feedMicrophone(49152)");
  await status(/through 3 seconds/);
  await ui("feedMicrophone(192512)");
  await status(/through 15 seconds/);
  await ui("feedMicrophone(256, 0.375)");
  await click("stop-listening");
  await until(async () => (await text("diagnostic-status")).startsWith("Audio diagnostics saved"), "diagnostic export");

  const [folder] = readdirSync(directory);
  const report = JSON.parse(readFileSync(join(directory, folder, "report.json"), "utf8"));
  const wav = readFileSync(join(directory, folder, "capture.wav"));
  assert.equal(foldersRequested, 1);
  assert.equal(await ui("document.getElementById('record-diagnostics').checked"), false);
  assert.deepEqual(report.engine, config);
  assert.equal(report.complete, true);
  assert.equal(report.microphone.sampleRate, 48_000);
  assert.equal(report.audio.sampleRate, 16_000);
  assert.equal(report.audio.sampleCount, 241_920);
  assert.equal(report.audio.peak, 0.375);
  assert.equal(wav.readUInt16LE(20), 3, "IEEE Float32");
  assert.equal(wav.readUInt32LE(24), 16_000);
  assert.equal(wav.readFloatLE(wav.length - 4), 0.375, "unfinished microphone batch was captured");
  assert.deepEqual(report.windows.map((window) => [window.startSample, window.sampleCount]), [
    [0, 48_000], [0, 240_000], [240_000, 1920],
  ]);
  for (const [index, window] of report.windows.entries()) {
    const start = 58 + window.startSample * 4;
    const pcm = wav.subarray(start, start + window.sampleCount * 4);
    const submitted = requests[index + 1];
    assert.equal(submitted.diagnostic, true);
    assert.deepEqual(pcm, Buffer.copyBytesFrom(submitted.samples));
    assert.equal(window.sha256, createHash("sha256").update(pcm).digest("hex"));
    assert.equal(window.result.rawTranscript, "Surowy tekst modelu.");
    assert.equal(window.result.transcript, "Tekst po filtrze.");
  }
  assert.deepEqual(report.windows.map((window) => window.application.stage), ["draft", "final", "final"]);
  assert.equal(report.windows.at(-1).application.text, "Tekst po filtrze.\nTekst po filtrze.");
  console.log("✓ Diagnostics are opt-in and preserve exact overlapping input windows, the last samples, and all transcript stages");
}

app.whenReady().then(async () => {
  const directory = mkdtempSync(join(tmpdir(), "psalmopen-diagnostics-test-"));
  try {
    await run(directory);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}).then(() => app.exit(0), (error) => {
  console.error(error);
  app.exit(1);
});
