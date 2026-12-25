import { execFile } from "node:child_process";
import { mkdir, mkdtemp, readFile, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { promisify } from "node:util";

const run = promisify(execFile);
const audioRoot = "https://upload.wikimedia.org/wikipedia/commons/transcoded";

export const examples = [
  {
    file: "bog",
    title: "Bóg się rodzi",
    expected: "Bóg się rodzi",
    url: `${audioRoot}/6/61/B%C3%B3g_si%C4%99_rodzi.wav/B%C3%B3g_si%C4%99_rodzi.wav.mp3`,
  },
  {
    file: "wsrod",
    title: "Wśród nocnej ciszy",
    expected: "Wśród nocnej ciszy",
    url: `${audioRoot}/a/aa/W%C5%9Br%C3%B3d_nocnej_ciszy.ogg/W%C5%9Br%C3%B3d_nocnej_ciszy.ogg.mp3`,
  },
  {
    file: "dzisiaj",
    title: "Dzisiaj w Betlejem",
    expected: "Dzisiaj w Betlejem",
    url: `${audioRoot}/9/99/Dzisiaj_w_Betlejem.ogg/Dzisiaj_w_Betlejem.ogg.mp3`,
  },
  {
    file: "unknown",
    title: "Lulajże, Jezuniu (outside the song library)",
    expected: null,
    url: `${audioRoot}/4/44/Lulaj%C5%BCe%2C_Jezuniu.ogg/Lulaj%C5%BCe%2C_Jezuniu.ogg.mp3`,
  },
  {
    file: "instrumental",
    title: "Bóg się rodzi (instrumental)",
    expected: null,
    url: `${audioRoot}/8/88/B%C3%B3g_si%C4%99_rodzi_-_instrumental.wav/B%C3%B3g_si%C4%99_rodzi_-_instrumental.wav.mp3`,
  },
];

export async function exampleAudio(example, directory, allowDownload) {
  const wav = join(directory, `${example.file}.wav`);
  try {
    return await readFile(wav);
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
  }
  if (!allowDownload) throw new Error(`Missing cached audio for ${example.title}. Run the benchmark online once.`);

  const response = await fetch(example.url, { signal: AbortSignal.timeout(30_000) });
  if (!response.ok) throw new Error(`Could not download ${example.title}: HTTP ${response.status}`);
  await mkdir(directory, { recursive: true });
  const temporary = await mkdtemp(join(directory, `${example.file}-`));
  const mp3 = join(temporary, "input.mp3");
  const converted = join(temporary, "converted.wav");
  try {
    await writeFile(mp3, Buffer.from(await response.arrayBuffer()));
    if (process.platform === "darwin") {
      await run("afconvert", ["-f", "WAVE", "-d", "LEI16@16000", "-c", "1", mp3, converted]);
    } else {
      await run("ffmpeg", ["-v", "error", "-i", mp3, "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le", converted]);
    }
    await rename(converted, wav);
    return await readFile(wav);
  } finally {
    await rm(temporary, { recursive: true, force: true });
  }
}
