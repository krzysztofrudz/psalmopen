import { dialog, ipcMain, type BrowserWindow } from "electron";
import { createHash, randomUUID } from "node:crypto";
import { mkdtemp, open, rename, writeFile, type FileHandle } from "node:fs/promises";
import { endianness } from "node:os";
import { join } from "node:path";

type CaptureSettings = {
  sampleRate?: number;
  channelCount?: number;
  echoCancellation?: boolean;
  noiseSuppression?: boolean;
  autoGainControl?: boolean;
};

type DiagnosticWindow = {
  index: number;
  startSample: number;
  sampleCount: number;
  sha256: string;
  result?: unknown;
  application?: { stage: "draft" | "final"; text: string };
};

const wavHeaderSize = 58;
const sampleBytes = Float32Array.BYTES_PER_ELEMENT;
const littleEndian = endianness() === "LE";

function pcmBytes(samples: Float32Array): Buffer {
  if (littleEndian) return Buffer.from(samples.buffer, samples.byteOffset, samples.byteLength);
  const buffer = Buffer.allocUnsafe(samples.byteLength);
  samples.forEach((value, index) => buffer.writeFloatLE(value, index * sampleBytes));
  return buffer;
}

function wavHeader(sampleRate: number, sampleCount: number): Buffer {
  const dataSize = sampleCount * sampleBytes;
  const header = Buffer.alloc(wavHeaderSize);
  header.write("RIFF", 0);
  header.writeUInt32LE(wavHeaderSize + dataSize - 8, 4);
  header.write("WAVEfmt ", 8);
  header.writeUInt32LE(18, 16);
  header.writeUInt16LE(3, 20); // IEEE float
  header.writeUInt16LE(1, 22);
  header.writeUInt32LE(sampleRate, 24);
  header.writeUInt32LE(sampleRate * sampleBytes, 28);
  header.writeUInt16LE(sampleBytes, 32);
  header.writeUInt16LE(sampleBytes * 8, 34);
  header.write("fact", 38);
  header.writeUInt32LE(4, 42);
  header.writeUInt32LE(sampleCount, 46);
  header.write("data", 50);
  header.writeUInt32LE(dataSize, 54);
  return header;
}

async function writeAt(file: FileHandle, buffer: Buffer, position: number): Promise<void> {
  let written = 0;
  while (written < buffer.length) {
    const { bytesWritten } = await file.write(buffer, written, buffer.length - written, position + written);
    if (!bytesWritten) throw new Error("Could not write captured audio.");
    written += bytesWritten;
  }
}

export class DiagnosticRecording {
  readonly id = randomUUID();
  readonly windows: DiagnosticWindow[] = [];
  settings: CaptureSettings | null = null;
  private sampleCount = 0;
  private energy = 0;
  private peak = 0;
  private nearFullScale = 0;
  private writes = Promise.resolve();
  private failure: unknown;

  private constructor(
    readonly directory: string,
    private readonly file: FileHandle,
    private readonly sampleRate: number,
    private readonly engine: unknown,
  ) {}

  static async create(parent: string, sampleRate: number, engine: unknown): Promise<DiagnosticRecording> {
    const directory = await mkdtemp(join(parent, "psalmopen-audio-"));
    const file = await open(join(directory, "capture.partial.wav"), "wx");
    return new DiagnosticRecording(directory, file, sampleRate, engine);
  }

  append(startSample: number, samples: Float32Array): void {
    if (this.failure) return;
    if (startSample !== this.sampleCount) {
      this.failure = new Error(`Diagnostic audio gap at sample ${this.sampleCount}.`);
      return;
    }

    this.sampleCount += samples.length;
    for (const sample of samples) {
      const amplitude = Math.abs(sample);
      this.peak = Math.max(this.peak, amplitude);
      this.energy += sample * sample;
      if (amplitude >= 0.999) this.nearFullScale++;
    }

    const bytes = pcmBytes(samples);
    this.writes = this.writes.then(async () => {
      if (!this.failure) await writeAt(this.file, bytes, wavHeaderSize + startSample * sampleBytes);
    }).catch((error: unknown) => { this.failure = error; });
  }

  addWindow(startSample: number, samples: Float32Array): DiagnosticWindow {
    const window = {
      index: this.windows.length,
      startSample,
      sampleCount: samples.length,
      sha256: createHash("sha256").update(pcmBytes(samples)).digest("hex"),
    };
    this.windows.push(window);
    return window;
  }

  async finish(complete: boolean): Promise<string> {
    try {
      await this.writes;
      if (this.failure) throw this.failure;
      await writeAt(this.file, wavHeader(this.sampleRate, this.sampleCount), 0);
    } finally {
      await this.file.close();
    }

    await rename(join(this.directory, "capture.partial.wav"), join(this.directory, "capture.wav"));
    const report = {
      version: 1,
      complete,
      audio: {
        sampleRate: this.sampleRate,
        sampleCount: this.sampleCount,
        peak: this.peak,
        rms: this.sampleCount ? Math.sqrt(this.energy / this.sampleCount) : 0,
        nearFullScaleSamples: this.nearFullScale,
      },
      microphone: this.settings,
      engine: this.engine,
      windows: this.windows,
    };
    await writeFile(join(this.directory, "report.json"), JSON.stringify(report, null, 2));
    return this.directory;
  }
}

export function registerRecognitionDiagnostics(
  getOperator: () => BrowserWindow | null,
  getEngineConfig: () => unknown,
): Map<string, DiagnosticRecording> {
  const recordings = new Map<string, DiagnosticRecording>();
  const fromOperator = (event: Electron.IpcMainEvent | Electron.IpcMainInvokeEvent) => {
    const operator = getOperator();
    return operator !== null && event.senderFrame === operator.webContents.mainFrame;
  };

  ipcMain.handle("recognition:diagnostics-start", async (event, sampleRate: number) => {
    const operator = getOperator();
    if (!operator || !fromOperator(event)) return null;
    if (!Number.isInteger(sampleRate) || sampleRate <= 0) throw new Error("Invalid diagnostic sample rate.");
    const engine = getEngineConfig();
    const { canceled, filePaths } = await dialog.showOpenDialog(operator, {
      title: "Choose a folder for the audio diagnostics",
      properties: ["openDirectory", "createDirectory"],
    });
    if (canceled) return null;
    const recording = await DiagnosticRecording.create(filePaths[0], sampleRate, engine);
    recordings.set(recording.id, recording);
    return recording.id;
  });
  ipcMain.on("recognition:diagnostics-settings", (event, id: string, settings: CaptureSettings) => {
    if (!fromOperator(event)) return;
    const recording = recordings.get(id);
    if (recording) recording.settings = settings;
  });
  ipcMain.on("recognition:diagnostics-audio", (event, id: string, offset: number, samples: Float32Array) => {
    if (fromOperator(event) && samples instanceof Float32Array) recordings.get(id)?.append(offset, samples);
  });
  ipcMain.on("recognition:diagnostics-text", (
    event, id: string, index: number, stage: "draft" | "final", text: string,
  ) => {
    if (!fromOperator(event)) return;
    const window = recordings.get(id)?.windows[index];
    if (window) window.application = { stage, text };
  });
  ipcMain.handle("recognition:diagnostics-stop", async (event, id: string, complete: boolean) => {
    if (!fromOperator(event)) return;
    const recording = recordings.get(id);
    if (!recording) return;
    recordings.delete(id);
    return recording.finish(complete);
  });
  return recordings;
}
