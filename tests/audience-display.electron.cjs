const assert = require("node:assert/strict");
const { app, BrowserWindow, screen } = require("electron");
const { startTestApp, until } = require("./fixtures/electron-app.cjs");

startTestApp({ showVirtualAudience: true });

async function run() {
  await app.whenReady();
  const [operator] = BrowserWindow.getAllWindows();
  const ui = (source) => operator.webContents.executeJavaScript(source);
  const text = (id) => ui(`document.getElementById(${JSON.stringify(id)}).textContent`);
  const click = (id) => ui(`document.getElementById(${JSON.stringify(id)}).click()`);
  const state = () => ui("window.projection.getOperatorState()");
  const status = (pattern) => until(async () => pattern.test(await text("output-status")), String(pattern));
  const audienceWindow = () => BrowserWindow.getAllWindows().find((window) => window !== operator);
  const lyrics = (window) => window.webContents.executeJavaScript("document.getElementById('lyrics').textContent");
  const start = async (target, pattern) => {
    await ui(`{
      const picker = document.getElementById('display');
      picker.value = ${JSON.stringify(target)};
      picker.dispatchEvent(new Event('change'));
    }`);
    await click("start");
    await status(pattern);
    return audienceWindow();
  };

  await until(() => ui("document.getElementById('publish')?.disabled === false"), "operator view");
  const workspace = screen.getDisplayMatching(operator.getBounds());
  const nativeCount = screen.getAllDisplays().length;
  if (nativeCount > 1) {
    screen.getAllDisplays = () => [workspace];
    screen.emit("display-metrics-changed", {}, workspace);
  }
  assert.deepEqual((await state()).displays.map(({ id }) => id), ["virtual"]);
  assert.equal(audienceWindow(), undefined, "the selector does not start output automatically");
  const virtual = await start("virtual", /Simulation active/);
  await until(() => virtual.isVisible(), "visible virtual window");
  assert.ok(virtual.isResizable());
  assert.equal(virtual.isAlwaysOnTop(), false);
  const initialSlide = await lyrics(virtual);
  assert.ok(initialSlide);
  await click("next");
  const savedSlide = await until(async () => {
    const current = await lyrics(virtual);
    return current && current !== initialSlide && current;
  }, "manual slide before closing virtual output");
  virtual.close();
  await until(async () => !audienceWindow() && (await state()).outputStatus === "idle", "independent virtual close");
  assert.equal(operator.isDestroyed(), false);
  const reopened = await start("virtual", /Simulation active/);
  assert.equal(await lyrics(reopened), savedSlide);
  await click("previous");
  await until(async () => (await lyrics(reopened)) === initialSlide, "manual navigation in virtual output");
  console.log(`✓ Virtual window opens and closes independently (${nativeCount === 1 ? "one native display" : "one simulated display"})`);

  for (const [width, height] of [[1000, 400], [480, 680]]) {
    reopened.setContentSize(width, height);
    const geometry = await until(async () => {
      const current = await reopened.webContents.executeJavaScript(`(() => {
        const stage = document.getElementById('audience-stage');
        const rect = stage.getBoundingClientRect();
        return {
          viewport: { width: innerWidth, height: innerHeight },
          logical: { width: stage.offsetWidth, height: stage.offsetHeight },
          rect: rect.toJSON(),
          background: getComputedStyle(document.body).backgroundColor,
          text: document.body.innerText
        };
      })()`);
      const scale = Math.min(width / 1920, height / 1080);
      return current.viewport.width === width && current.viewport.height === height &&
        Math.abs(current.rect.width - 1920 * scale) < 1 &&
        Math.abs(current.rect.height - 1080 * scale) < 1 && current;
    }, `virtual canvas in a ${width} × ${height} viewport`);
    assert.deepEqual(geometry.logical, { width: 1920, height: 1080 });
    assert.ok(Math.abs(geometry.rect.x * 2 + geometry.rect.width - width) < 1);
    assert.ok(Math.abs(geometry.rect.y * 2 + geometry.rect.height - height) < 1);
    assert.equal(geometry.background, "rgb(0, 0, 0)");
    assert.equal(geometry.text.trim(), initialSlide.trim());
  }
  console.log("✓ Wide and tall windows fit and center the same 1920 × 1080 canvas");

  await ui("document.querySelectorAll('#slide-list button')[1].click()");
  assert.equal(await text("preview"), savedSlide);
  assert.equal(await lyrics(reopened), initialSlide, "changing the preview does not publish it");
  await click("publish");
  await until(async () => (await lyrics(reopened)) === savedSlide, "published slide in virtual output");

  const caption = "Pierwszy wiersz.\nDrugi wiersz.";
  await ui(`window.projection.publishCaption(${JSON.stringify(caption)})`);
  assert.equal((await state()).caption, "", "captions remain opt-in in virtual output");
  await click("live-captions");
  await ui(`window.projection.publishCaption(${JSON.stringify(caption)})`);
  await until(async () => (await lyrics(reopened)) === caption, "recognition caption in virtual output");
  const captionHidden = () => reopened.webContents.executeJavaScript("document.getElementById('caption-note').hidden");
  assert.equal(await captionHidden(), false);
  await click("blackout");
  await until(async () => (await lyrics(reopened)) === "" && await captionHidden(), "blackout clears the caption and its label");
  await click("blackout");
  await until(async () => (await lyrics(reopened)) === caption, "restore live caption");
  await click("publish");
  await until(async () => (await lyrics(reopened)) === savedSlide && await captionHidden(), "manual takeover");
  assert.equal((await state()).liveCaptions, false);
  await click("previous");
  await until(async () => (await lyrics(reopened)) === initialSlide, "return to starting slide");
  console.log("✓ Preview, manual publish, captions, blackout and restore share the audience renderer");

  const projector = {
    id: workspace.id + 1,
    label: "Simulated projector",
    bounds: { x: workspace.workArea.x + 450, y: workspace.workArea.y + 120, width: 400, height: 300 },
  };
  const simulatedWorkspace = {
    ...workspace,
    bounds: { ...workspace.bounds, width: projector.bounds.x - workspace.bounds.x },
  };
  let connected = true;
  screen.getAllDisplays = () => connected ? [simulatedWorkspace, projector] : [simulatedWorkspace];
  screen.getDisplayMatching = (rect) =>
    rect.x === projector.bounds.x && rect.y === projector.bounds.y ? projector : simulatedWorkspace;
  screen.emit("display-added", {}, projector);
  await until(async () => (await state()).displays.some(({ id }) => id === projector.id), "physical display added during simulation");
  connected = false;
  screen.emit("display-removed", {}, projector);
  await until(async () => (await state()).displays.length === 1, "physical display removed during simulation");
  assert.equal(audienceWindow(), reopened);
  assert.equal(await lyrics(reopened), initialSlide);
  reopened.close();
  await status(/Select an audience display/);

  connected = true;
  screen.emit("display-added", {}, projector);
  const physical = await start(String(projector.id), /Projection active/);
  assert.equal(physical.isResizable(), false);
  assert.deepEqual(physical.getBounds(), projector.bounds);
  assert.equal(await physical.webContents.executeJavaScript(
    "getComputedStyle(document.getElementById('audience-stage')).display",
  ), "contents", "physical projection still uses the viewport directly");
  connected = false;
  screen.emit("display-removed", {}, projector);
  await status(/Projection disconnected/);
  assert.equal(audienceWindow(), undefined, "physical disconnect must not open the virtual target");
  connected = true;
  screen.emit("display-added", {}, projector);
  assert.equal(audienceWindow(), undefined, "reconnection requires explicit resume");
  assert.equal(await text("start"), "Resume projection");
  const resumed = await start(String(projector.id), /Projection active/);
  assert.equal(await lyrics(resumed), initialSlide);
  console.log("✓ Virtual output ignores physical topology changes; physical output still requires explicit resume");
}

run().then(() => app.exit(0), (error) => {
  console.error(error);
  app.exit(1);
});
