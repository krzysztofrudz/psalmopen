# Polish song recognition demo

**Status: deferred to the final development phase.** The experiment and its
diagnostic tools remain available. See [experiment notes](../../docs/WHISPER.md)
for the results, known issues, and deferred tasks.

The terminal benchmark and desktop microphone demo share a local Whisper model.
The terminal demo transcribes up to the first 30 seconds of a recording in Polish. The matcher
suggests a title from the songs in the desktop demo library only when the transcript contains
enough matching consecutive word pairs and one song clearly leads. Small
transcription differences can count alongside an exact phrase. On desktop,
**Preview song** selects the existing library text and **Send to live** publishes
it explicitly.

From this directory, with Node.js and pnpm:

```sh
pnpm install --frozen-lockfile
pnpm benchmark
pnpm recognize /path/to/recording.wav
```

With these dependencies installed, start the desktop app from the repository root.
Click **Start listening**, grant microphone access if asked, then play the song
when the operator view says **Listening — play the song now**. The first run may
download the model. The input meter shows the microphone signal. Recognition
updates draft text every three seconds within each 15-second audio block.
It appends each finished block to the transcript,
even when no song matches the library. **Stop listening** shuts off the microphone
and finishes transcribing the remaining buffered audio, including an incomplete block.
The recognition worker filters near-silence and some repeated fragments caused
by music. Text is still unverified.

Enable **Show live captions on the audience screen** to show finalized text
and draft words consistent across consecutive passes, with the newest lines
in view. The complete transcript remains in the operator panel. Captions are off initially.
**Black out** hides both the text and the
automatic caption label. **Stop listening**, publishing a slide, or using the
live navigation controls restores slide output immediately.

## Diagnose the microphone and transcriber

1. In the operator panel, check **Save diagnostic audio**, click **Start
   listening**, and choose a parent folder. Speak or play a short sample, then
   click **Stop listening** and wait for the diagnostics to save.
2. Open `capture.wav` in the new `psalmopen-audio-*` folder to listen to the
   captured mono Float32 signal at the actual AudioContext sample rate. The
   recording is made after browser resampling and without gain normalization.
3. From this demo directory, run `pnpm replay-diagnostics "/path/to/psalmopen-audio-…"`
   (with the same `PSALMOPEN_AI_CACHE` if you used a custom one). Replay uses
   the cached model only. It checks each slice against the hash of the samples
   originally submitted for recognition and reports the original and replayed raw
   text, filtered text, and text assembled by the operator view. Quiet windows
   that did not reach Whisper are identified separately.

`report.json` contains capture settings, audio levels, the decoder configuration,
and per-window offsets in samples. Recording is opt-in for one listening session.
The files may contain private audio and text and stay in the folder you choose.
A capture interrupted before export can leave a `capture.partial.wav` file.

The benchmark downloads the model and recordings on its first run; macOS uses
`afconvert` and other systems need `ffmpeg` to convert the example recordings.
The `recognize` command expects a 16-bit PCM WAV, mono, at 16 kHz. Diagnostic
replay takes the recording directory with the original Float32 WAV. Inference is local.
Use `PSALMOPEN_AI_OFFLINE=1 pnpm benchmark` to rerun without downloads after
caching both the model and the samples. The default is Whisper Small with
8-bit weights on the CPU. `PSALMOPEN_WHISPER_MODEL=onnx-community/whisper-base`
repeats the benchmark with the smaller model.

Each result reports the amount of audio considered, processing time for that
window in milliseconds, transcript, and suggested title (or `null`). Windows
contain the first 6, 12, 18, 24 and 30 seconds; they are independent, not
microphone streaming. The benchmark includes three known songs, one out-of-library
song, an instrumental recording, and generated silence. The results only
describe these samples; they do not establish reliability in a live room.

On an Apple M4, Whisper Small first suggested *Wśród nocnej ciszy* at 18 seconds
of audio and *Dzisiaj w Betlejem* at 24 seconds (about one additional second of
processing per window). It made no suggestion for *Bóg się rodzi* or the three
negative controls. Whisper Base only suggested *Wśród nocnej ciszy* at 18
seconds. This was an exploratory benchmark: the same samples informed the
matcher and were used to measure it.

Benchmark recordings from Wikimedia Commons (credits and licenses on the file
pages):
[Bóg się rodzi](https://commons.wikimedia.org/wiki/File:B%C3%B3g_si%C4%99_rodzi.wav),
[Wśród nocnej ciszy](https://commons.wikimedia.org/wiki/File:W%C5%9Br%C3%B3d_nocnej_ciszy.ogg),
[Dzisiaj w Betlejem](https://commons.wikimedia.org/wiki/File:Dzisiaj_w_Betlejem.ogg),
[Lulajże, Jezuniu](https://commons.wikimedia.org/wiki/File:Lulaj%C5%BCe,_Jezuniu.ogg)
and [Bóg się rodzi, instrumental](https://commons.wikimedia.org/wiki/File:B%C3%B3g_si%C4%99_rodzi_-_instrumental.wav).
