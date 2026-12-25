const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const { app, BrowserWindow, ipcMain, screen } = require("electron");
const { root, startTestApp, until } = require("./fixtures/electron-app.cjs");

startTestApp();

async function run() {
  await app.whenReady();
  const { usableTranscript } = await import("../../../demos/song-recognition/live-transcript.mjs");
  const [operator] = BrowserWindow.getAllWindows();
  const ui = (source) => operator.webContents.executeJavaScript(source);
  const element = (id) => `document.getElementById(${JSON.stringify(id)})`;
  const text = (id) => ui(`${element(id)}.textContent`);
  const click = (id) => ui(`${element(id)}.click()`);
  const status = (pattern) => until(async () => pattern.test(await text("recognition-status")), String(pattern));
  const projectionState = () => ui("window.projection.getOperatorState()");
  const advance = async (count, through) => {
    await ui(`feedMicrophone(${count})`);
    await status(new RegExp(`through ${through} seconds`));
  };

  await until(() => ui(`${element("publish")}?.disabled === false`), "operator view");
  await ui(readFileSync(join(__dirname, "fixtures", "controlled-microphone.js"), "utf8"));
  await ui(readFileSync(join(root, "ui", "microphone-worklet.js"), "utf8"));

  const workspace = { id: 101, bounds: { x: 0, y: 0, width: 650, height: 600 } };
  const projector = { id: 102, label: "Test display", bounds: { x: 650, y: 80, width: 450, height: 480 } };
  screen.getAllDisplays = () => [workspace, projector];
  screen.getDisplayMatching = (rect) => rect.x >= projector.bounds.x ? projector : workspace;
  screen.emit("display-added", {}, projector);
  await until(async () => (await text("display")).includes("Test display"), "simulated display");
  await ui(`{
    const picker = ${element("display")};
    picker.value = '102';
    picker.dispatchEvent(new Event('change'));
  }`);
  await click("start");
  await until(async () => (await text("output-status")).includes("active"), "audience window");
  const audience = BrowserWindow.getAllWindows().find((window) => window !== operator);
  const lyrics = () => audience.webContents.executeJavaScript("document.getElementById('lyrics').textContent");
  const manualSlide = await lyrics();
  assert.ok(manualSlide, "initial manual slide");

  let response;
  ipcMain.removeHandler("recognition:prepare");
  ipcMain.removeHandler("recognition:analyze");
  ipcMain.handle("recognition:prepare", () => {});
  ipcMain.handle("recognition:analyze", async (_event, samples) => {
    const audioSeconds = samples.length / 16_000;
    const raw = await response(samples);
    return {
      audioSeconds,
      suggestion: null,
      quiet: false,
      transcript: usableTranscript(raw, audioSeconds < 6),
    };
  });
  const listen = async ({ captions = false } = {}) => {
    if (captions) await click("live-captions");
    await click("listen");
    await status(/Listening — play/);
  };
  const stop = async () => {
    await click("stop-listening");
    await status(/transcript complete/);
  };

  response = (samples) => ({
    3: "Wielka okolica",
    6: "To są przypadkowe słowa",
    9: "W tym roku, ".repeat(9),
    12: "To są przypadkowe słowa",
    15: "Wielka Wielka",
  })[samples.length / 16_000] ?? "";
  await listen({ captions: true });
  await advance(52_096, 3);
  await advance(48_000, 6);
  await advance(48_000, 9);
  await advance(48_000, 12);
  assert.equal((await projectionState()).caption, "", "a rejected intervening result breaks draft agreement");
  assert.equal(await lyrics(), manualSlide, "a rejected intervening result breaks draft agreement");
  await advance(48_000, 15);
  assert.equal(await lyrics(), manualSlide, "a rejected final result must not publish the unstable draft");
  assert.match(await text("recognized-text"), /Waiting for the first recognized words/);
  await stop();
  assert.match(await text("recognized-text"), /No words were recognized/);
  console.log("✓ Instrumental hallucinations are neither projected nor retained as final text");

  response = (samples) => samples.length === 48_000
    ? "Przychodzę tutaj śpiewać rano"
    : "Przychodzę tutaj śpiewać razem";
  await listen({ captions: true });
  await advance(52_096, 3);
  assert.equal((await projectionState()).caption, "", "a single draft stays private");
  assert.equal(await lyrics(), manualSlide, "a single draft stays private");
  await advance(48_000, 6);
  await until(async () => (await lyrics()) === "Przychodzę tutaj śpiewać", "stable projected phrase");
  assert.match(await text("recognized-text"), /razem/);
  await stop();
  await until(async () => (await lyrics()) === manualSlide, "slide after stopping captions");
  console.log("✓ Only the agreed phrase is published while the draft is still changing");

  let finalSamples;
  response = (samples) => {
    finalSamples = samples;
    return "To jest końcówka nagrania.";
  };
  await listen();
  await ui("feedMicrophone(4096); feedMicrophone(256, 0.375)");
  assert.equal(finalSamples, undefined, "a short input is not analyzed until Stop");
  await stop();
  assert.equal(finalSamples.length, 4352);
  assert.equal(finalSamples.at(-1), 0.375, "last samples came from the worklet's unfinished batch");
  assert.equal(await ui("isTestMicrophoneStopped()"), true);
  assert.equal(await text("recognized-text"), "To jest końcówka nagrania.");
  console.log("✓ Stop flushes and transcribes the last microphone samples");

  let finishDraft;
  response = (samples) => {
    if (samples.length === 48_000) {
      return new Promise((resolve) => { finishDraft = resolve; });
    }
    assert.equal(samples.length, 52_096);
    return "To jest początek oraz końcówka.";
  };
  await listen();
  await ui("feedMicrophone(52096)");
  await until(() => finishDraft, "in-flight draft");
  await click("stop-listening");
  await status(/finishing the transcript/);
  assert.equal(await ui("isTestMicrophoneStopped()"), true);
  finishDraft("To jest początek.");
  await status(/transcript complete/);
  assert.equal(await text("recognized-text"), "To jest początek oraz końcówka.");
  console.log("✓ Stop waits for in-flight recognition and processes the complete final block once");

  let rejectAnalysis;
  response = () => new Promise((_resolve, reject) => { rejectAnalysis = reject; });
  await listen();
  await ui("feedMicrophone(52096)");
  await until(() => rejectAnalysis, "in-flight recognition");
  await click("next");
  const nextSlide = await until(async () => {
    const current = await lyrics();
    return current && current !== manualSlide && current;
  }, "manual next slide while recognition is waiting");
  await click("blackout");
  await until(async () => (await lyrics()) === "", "manual blackout");
  rejectAnalysis(new Error("Simulated recognition failure"));
  await status(/Simulated recognition failure/);
  assert.equal(await lyrics(), "", "recognition failure does not alter blackout");
  await click("blackout");
  await until(async () => (await lyrics()) === nextSlide, "manual restore after recognition failure");
  await click("previous");
  await until(async () => (await lyrics()) === manualSlide, "manual navigation after recognition failure");
  console.log("✓ Manual projection remains responsive during recognition and after a worker error");

  response = (samples) => {
    assert.equal(samples.length, 4096);
    return "Ocalała część nagrania.";
  };
  await listen();
  await ui("feedMicrophone(4352); ignoreMicrophoneFlush()");
  await click("stop-listening");
  await status(/may be missing the last audio samples/);
  assert.equal(await text("recognized-text"), "Ocalała część nagrania.");
  console.log("✓ A failed microphone flush preserves available audio and reports the incomplete result");
}

run().then(() => app.exit(0), (error) => {
  console.error(error);
  app.exit(1);
});
