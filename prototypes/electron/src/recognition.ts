import { app, ipcMain, session, utilityProcess, type BrowserWindow, type UtilityProcess } from "electron";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { registerRecognitionDiagnostics } from "./recognition-diagnostics";

type RecognitionResult = {
  audioSeconds: number;
  decodeMs: number;
  transcript: string;
  suggestion: string | null;
  quiet: boolean;
  rawTranscript?: string;
};

type WorkerMessage =
  | { type: "ready"; config: unknown }
  | { type: "result"; result: RecognitionResult }
  | { type: "load-error" | "analysis-error"; message: string };

export function registerRecognition(getOperator: () => BrowserWindow | null): () => void {
  let engine: { child: UtilityProcess; ready: Promise<void> } | null = null;
  let engineConfig: unknown;
  let pending: { resolve: (result: RecognitionResult) => void; reject: (error: Error) => void } | null = null;
  const recordings = registerRecognitionDiagnostics(getOperator, () => engineConfig);

  function prepare(): Promise<void> {
    if (engine) return engine.ready;

    const worker = join(app.getAppPath(), "../..", "demos", "song-recognition", "live-worker.mjs");
    const child = utilityProcess.fork(worker, [], { serviceName: "PsalmOpen Song Recognition" });
    const ready = new Promise<void>((resolve, reject) => {
      child.on("message", (message: WorkerMessage) => {
        switch (message.type) {
          case "ready":
            engineConfig = message.config;
            resolve();
            break;
          case "load-error":
            reject(new Error(message.message));
            child.kill();
            break;
          case "result":
            pending?.resolve(message.result);
            pending = null;
            break;
          case "analysis-error":
            pending?.reject(new Error(message.message));
            pending = null;
            break;
        }
      });
      child.once("exit", () => {
        if (engine?.child !== child) return;
        const error = new Error("The song recognition process stopped.");
        reject(error);
        pending?.reject(error);
        pending = null;
        engine = null;
      });
    });
    engine = { child, ready };
    return ready;
  }

  const operatorUrl = pathToFileURL(join(app.getAppPath(), "ui", "operator.html")).href;
  session.defaultSession.setPermissionCheckHandler((sender, permission, _origin, details) =>
    sender === getOperator()?.webContents && permission === "media" && details.isMainFrame &&
    details.requestingUrl === operatorUrl && details.mediaType === "audio",
  );
  session.defaultSession.setPermissionRequestHandler((sender, permission, grant, details) => {
    grant(sender === getOperator()?.webContents && permission === "media" && details.isMainFrame &&
      details.requestingUrl === operatorUrl && "mediaTypes" in details &&
      details.mediaTypes?.length === 1 && details.mediaTypes[0] === "audio");
  });

  ipcMain.handle("recognition:prepare", (event) => {
    if (event.senderFrame === getOperator()?.webContents.mainFrame) return prepare();
  });
  ipcMain.handle("recognition:analyze", async (
    event, samples: unknown, diagnostic?: { id: string; startSample: number },
  ) => {
    if (event.senderFrame !== getOperator()?.webContents.mainFrame) return;
    if (!(samples instanceof Float32Array) || samples.length === 0 || samples.length > 30 * 16_000) {
      throw new Error("Invalid microphone input.");
    }
    await prepare();
    if (!engine || pending) throw new Error("Song recognition is busy. Start another listening round.");
    const { child } = engine;
    const recording = diagnostic && recordings.get(diagnostic.id);
    const window = recording && Number.isSafeInteger(diagnostic.startSample)
      ? recording.addWindow(diagnostic.startSample, samples)
      : undefined;
    try {
      const { rawTranscript, ...result } = await new Promise<RecognitionResult>((resolve, reject) => {
        pending = { resolve, reject };
        try {
          child.postMessage({ samples, diagnostic: Boolean(window) });
        } catch (error) {
          pending = null;
          reject(error);
        }
      });
      if (!window) return result;
      window.result = { ...result, rawTranscript };
      return { ...result, diagnosticWindow: window.index };
    } catch (error) {
      if (window) window.result = { error: error instanceof Error ? error.message : String(error) };
      throw error;
    }
  });

  return () => { engine?.child.kill(); };
}
