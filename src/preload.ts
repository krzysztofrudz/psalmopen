// A sandboxed preload exposes require("electron"), but has no CommonJS exports.
const { contextBridge, ipcRenderer } = require("electron") as typeof import("electron");

contextBridge.exposeInMainWorld("projection", {
  getOperatorState: () => ipcRenderer.invoke("projection:get-operator-state"),
  onOperatorState: (listen: (state: unknown) => void) => {
    ipcRenderer.on("projection:operator-state", (_event, state) => listen(state));
  },
  command: (command: string, value?: number | "virtual") => ipcRenderer.invoke("projection:command", command, value),
  setLiveCaptions: (enabled: boolean) => ipcRenderer.send("projection:live-captions", enabled),
  publishCaption: (text: string) => ipcRenderer.send("projection:caption", text),
  getAudienceState: () => ipcRenderer.invoke("projection:get-audience-state"),
  onAudienceState: (listen: (state: unknown) => void) => {
    ipcRenderer.on("projection:audience-state", (_event, state) => listen(state));
  },
  audienceReady: () => ipcRenderer.send("projection:audience-ready"),
});

contextBridge.exposeInMainWorld("songRecognition", {
  prepare: () => ipcRenderer.invoke("recognition:prepare"),
  analyze: (samples: Float32Array, diagnostic?: { id: string; startSample: number }) =>
    ipcRenderer.invoke("recognition:analyze", samples, diagnostic),
  startDiagnostics: (sampleRate: number) => ipcRenderer.invoke("recognition:diagnostics-start", sampleRate),
  diagnosticSettings: (id: string, settings: MediaTrackSettings) =>
    ipcRenderer.send("recognition:diagnostics-settings", id, settings),
  diagnosticAudio: (id: string, offset: number, samples: Float32Array) =>
    ipcRenderer.send("recognition:diagnostics-audio", id, offset, samples),
  diagnosticText: (id: string, index: number, stage: "draft" | "final", text: string) =>
    ipcRenderer.send("recognition:diagnostics-text", id, index, stage, text),
  stopDiagnostics: (id: string, complete: boolean) => ipcRenderer.invoke("recognition:diagnostics-stop", id, complete),
});
