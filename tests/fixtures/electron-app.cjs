const assert = require("node:assert/strict");
const { mkdtempSync, rmSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { join } = require("node:path");
const { setTimeout: delay } = require("node:timers/promises");
const { app } = require("electron");

const root = join(__dirname, "../..");
function startTestApp({ showVirtualAudience = false } = {}) {
  const profile = mkdtempSync(join(tmpdir(), "psalmopen-electron-test-"));
  app.setPath("userData", profile);
  app.setPath("sessionData", profile);
  app.setAppPath(root);
  app.on("quit", () => rmSync(profile, { recursive: true, force: true }));
  app.on("browser-window-created", (_event, window) => {
    window.webContents.backgroundThrottling = false;
    const show = () => showVirtualAudience && window.isResizable() &&
      window.webContents.getURL().endsWith("/ui/audience.html");
    const showInactive = window.showInactive.bind(window);
    window.showInactive = () => {
      if (show()) showInactive();
    };
    window.once("ready-to-show", () => {
      if (!show()) window.hide();
    });
  });
  require("../../dist/main.js");
}

async function until(check, label) {
  const deadline = Date.now() + 5000;
  while (Date.now() < deadline) {
    const result = await check();
    if (result) return result;
    await delay(15);
  }
  assert.fail(`Timed out waiting for ${label}`);
}

module.exports = { root, startTestApp, until };
