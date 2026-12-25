import { app, BrowserWindow, ipcMain, screen, type BrowserWindowConstructorOptions, type Display } from "electron";
import { join } from "node:path";
import { registerRecognition } from "./recognition";
import { slides } from "./slides";

type OperatorCommand = "publish" | "previous" | "next" | "blackout" | "start" | "stop";
type OutputStatus = "idle" | "opening" | "live" | "disconnected";
type AudienceTarget = number | "virtual";

const virtualCanvas = { width: 1920, height: 1080 };
const virtualDisplay = { id: "virtual", label: `Virtual Audience Display (${virtualCanvas.width} × ${virtualCanvas.height})` } as const;

let operator: BrowserWindow | null = null;
let output: { window: BrowserWindow; displayId: AudienceTarget } | null = null;
let outputStatus: OutputStatus = "idle";
let liveIndex = 0;
let blackout = false;
let liveCaptions = false;
let caption = "";

const uiFile = (name: string) => join(app.getAppPath(), "ui", name);
const webPreferences = {
  preload: join(__dirname, "preload.js"),
  contextIsolation: true,
  sandbox: true,
  nodeIntegration: false,
};

function restrictNavigation(window: BrowserWindow): void {
  window.webContents.on("will-navigate", (event) => event.preventDefault());
  window.webContents.setWindowOpenHandler(() => ({ action: "deny" }));
}

function audienceDisplays(): Display[] {
  if (!operator) return [];

  const workspace = screen.getDisplayMatching(operator.getBounds());
  const bounds = workspace.bounds;
  return screen.getAllDisplays().filter((display) => {
    const candidate = display.bounds;
    const overlapsWorkspace =
      candidate.x < bounds.x + bounds.width && candidate.x + candidate.width > bounds.x &&
      candidate.y < bounds.y + bounds.height && candidate.y + candidate.height > bounds.y;
    return display.id !== workspace.id && !overlapsWorkspace;
  });
}

function audienceState() {
  return {
    slide: slides[liveIndex],
    blackout,
    caption,
    canvas: output?.displayId === "virtual" ? virtualCanvas : null,
  };
}

function operatorState() {
  return {
    slides,
    liveIndex,
    blackout,
    liveCaptions,
    caption,
    outputStatus,
    activeDisplayId: output?.displayId ?? null,
    displays: [
      ...audienceDisplays().map(({ id, label, bounds }) => ({
        id,
        label: `${label || `Display ${id}`} (${bounds.width} × ${bounds.height})`,
      })),
      virtualDisplay,
    ],
  };
}

function notifyOperator(): void {
  operator?.webContents.send("projection:operator-state", operatorState());
}

function publishState(): void {
  output?.window.webContents.send("projection:audience-state", audienceState());
  notifyOperator();
}

function stopCaptions(): void {
  liveCaptions = false;
  caption = "";
}

function stopOutput(status: "idle" | "disconnected"): void {
  const window = output?.window;
  output = null;
  outputStatus = status;
  if (window && !window.isDestroyed()) {
    window.hide();
    window.destroy();
  }
  notifyOperator();
}

function syncDisplays(): void {
  const activeOutput = output;
  if (activeOutput && activeOutput.displayId !== "virtual") {
    const display = audienceDisplays().find(({ id }) => id === activeOutput.displayId);
    if (!display) {
      stopOutput("disconnected");
      return;
    }

    const currentBounds = activeOutput.window.getBounds();
    const { x, y, width, height } = display.bounds;
    if (currentBounds.x !== x || currentBounds.y !== y ||
        currentBounds.width !== width || currentBounds.height !== height) {
      activeOutput.window.setBounds(display.bounds);
    }

    if (screen.getDisplayMatching(activeOutput.window.getBounds()).id !== display.id) {
      stopOutput("disconnected");
      return;
    }
  }
  notifyOperator();
}

function virtualWindowOptions(workspace: Display): BrowserWindowConstructorOptions {
  const area = workspace.workArea;
  const scale = Math.min(1, area.width * 0.8 / virtualCanvas.width, area.height * 0.8 / virtualCanvas.height);
  const width = Math.floor(virtualCanvas.width * scale);
  const height = Math.floor(virtualCanvas.height * scale);
  return {
    x: area.x + Math.floor((area.width - width) / 2),
    y: area.y + Math.floor((area.height - height) / 2),
    width,
    height,
    useContentSize: true,
    resizable: true,
    fullscreenable: false,
  };
}

function openOutput(displayId: AudienceTarget): void {
  if (output || !operator) return;
  let windowOptions: BrowserWindowConstructorOptions;
  if (displayId === "virtual") {
    windowOptions = virtualWindowOptions(screen.getDisplayMatching(operator.getBounds()));
  } else {
    const display = audienceDisplays().find(({ id }) => id === displayId);
    if (!display) return;
    windowOptions = {
      ...display.bounds,
      frame: false,
      focusable: false,
      fullscreenable: false,
      resizable: false,
      skipTaskbar: true,
      // macOS otherwise constrains frameless bounds to the area below the menu bar.
      enableLargerThanScreen: true,
    };
  }

  const window = new BrowserWindow({
    ...windowOptions,
    title: "PsalmOpen Audience",
    show: false,
    backgroundColor: "#000000",
    webPreferences,
  });
  if (process.platform === "win32") window.removeMenu();
  if (displayId !== "virtual") window.setAlwaysOnTop(true, "screen-saver");
  restrictNavigation(window);
  output = { window, displayId };
  outputStatus = "opening";
  notifyOperator();

  window.on("closed", () => {
    if (output?.window === window) stopOutput(displayId === "virtual" ? "idle" : "disconnected");
  });
  window.webContents.on("render-process-gone", () => {
    if (output?.window === window) stopOutput("disconnected");
  });
  void window.loadFile(uiFile("audience.html")).catch((error: unknown) => {
    if (output?.window !== window) return;
    console.error(error);
    stopOutput("disconnected");
  });
}

function registerProjectionHandlers(): void {
  ipcMain.handle("projection:get-operator-state", (event) => {
    if (event.senderFrame === operator?.webContents.mainFrame) return operatorState();
  });

  ipcMain.handle("projection:command", (event, command: OperatorCommand, value?: AudienceTarget) => {
    if (event.senderFrame !== operator?.webContents.mainFrame) return;

    switch (command) {
      case "publish":
        if (typeof value !== "number" || !Number.isInteger(value) || value < 0 || value >= slides.length) return;
        stopCaptions();
        liveIndex = value;
        break;
      case "previous":
        stopCaptions();
        liveIndex = Math.max(0, liveIndex - 1);
        break;
      case "next":
        stopCaptions();
        liveIndex = Math.min(slides.length - 1, liveIndex + 1);
        break;
      case "blackout":
        blackout = !blackout;
        break;
      case "start":
        if (typeof value === "number" || value === "virtual") openOutput(value);
        return;
      case "stop":
        stopOutput("idle");
        return;
      default:
        return;
    }
    publishState();
  });

  ipcMain.on("projection:live-captions", (event, enabled: unknown) => {
    if (event.senderFrame !== operator?.webContents.mainFrame || typeof enabled !== "boolean") return;
    if (enabled === liveCaptions) return;
    if (enabled) liveCaptions = true;
    else stopCaptions();
    publishState();
  });

  ipcMain.on("projection:caption", (event, text: unknown) => {
    if (event.senderFrame !== operator?.webContents.mainFrame || !liveCaptions || typeof text !== "string") return;
    const next = text.trim();
    if (!next || next === caption) return;
    caption = next;
    publishState();
  });

  ipcMain.handle("projection:get-audience-state", (event) => {
    if (event.senderFrame === output?.window.webContents.mainFrame) return audienceState();
  });

  ipcMain.on("projection:audience-ready", (event) => {
    if (!output || event.senderFrame !== output.window.webContents.mainFrame) return;
    syncDisplays();
    if (!output) return;
    output.window.showInactive();
    outputStatus = "live";
    notifyOperator();
  });
}

async function openOperator(): Promise<void> {
  const window = new BrowserWindow({
    width: 1100,
    height: 760,
    title: "PsalmOpen",
    webPreferences,
  });
  operator = window;
  restrictNavigation(window);
  window.on("move", syncDisplays);
  window.on("resize", syncDisplays);
  window.on("closed", () => {
    operator = null;
    stopOutput("idle");
  });
  await window.loadFile(uiFile("operator.html"));
}

app.whenReady().then(async () => {
  registerProjectionHandlers();
  app.once("before-quit", registerRecognition(() => operator));
  screen.on("display-added", syncDisplays);
  screen.on("display-removed", (_event, display) => {
    if (output?.displayId === display.id) {
      stopOutput("disconnected");
    } else {
      syncDisplays();
    }
  });
  screen.on("display-metrics-changed", syncDisplays);
  await openOperator();
}).catch((error: unknown) => {
  console.error(error);
  app.quit();
});

app.on("window-all-closed", () => app.quit());
