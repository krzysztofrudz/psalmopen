const recognitionBridge = window.songRecognition;
const startListeningButton = document.querySelector("#listen");
const stopListeningButton = document.querySelector("#stop-listening");
const micSignal = document.querySelector("#mic-signal");
const micLevel = document.querySelector("#mic-level");
const recognitionStatus = document.querySelector("#recognition-status");
const recognizedTitle = document.querySelector("#recognized-title");
const recognizedText = document.querySelector("#recognized-text");
const suggestionButton = document.querySelector("#preview-suggestion");
const captionSwitch = document.querySelector("#live-captions");
const recordDiagnostics = document.querySelector("#record-diagnostics");
const diagnosticStatus = document.querySelector("#diagnostic-status");

const micSampleRate = 16_000;
const recognitionStep = 3 * micSampleRate;
const blocksPerPhrase = 5;
let activeListening = null;
let microphoneRequest = Promise.resolve();
let analysisRequest = Promise.resolve();

function closeMicrophone(round) {
  if (round.processor) {
    round.processor.port.onmessage = null;
    round.processor.disconnect();
    round.processor = null;
  }
  round.stream?.getTracks().forEach((track) => track.stop());
  if (round.context.state !== "closed") void round.context.close().catch(console.error);
  micSignal.hidden = true;
  micLevel.value = 0;
}

function finishListening(round, message) {
  if (activeListening !== round) return;
  activeListening = null;
  closeMicrophone(round);
  window.projection.setLiveCaptions(false);
  startListeningButton.disabled = false;
  stopListeningButton.disabled = true;
  recordDiagnostics.disabled = false;
  recognitionStatus.textContent = message;
  const id = round.diagnosticId;
  if (id) {
    diagnosticStatus.textContent = "Saving audio diagnostics…";
    void recognitionBridge.stopDiagnostics(id, round.diagnosticComplete).then((directory) => {
      if (diagnosticStatus.dataset.capture === id) diagnosticStatus.textContent = `Audio diagnostics saved to ${directory}`;
    }).catch((error) => {
      if (diagnosticStatus.dataset.capture === id) diagnosticStatus.textContent = `Could not save audio diagnostics: ${error.message}`;
    });
  }
}

function flushMicrophone(round) {
  return new Promise((resolve) => {
    const timer = setTimeout(() => resolve(false), 750);
    round.flushed = () => {
      clearTimeout(timer);
      resolve(true);
    };
    round.processor.port.postMessage("flush");
  });
}

async function stopAndFinalize(round) {
  if (round.stopping) return;
  if (!round.processor) {
    finishListening(round, "Listening stopped. Microphone off.");
    return;
  }

  round.stopping = true;
  stopListeningButton.disabled = true;
  micSignal.hidden = true;
  window.projection.setLiveCaptions(false);
  recognitionStatus.textContent = "Microphone off · finishing the transcript…";
  round.stream.getTracks().forEach((track) => track.stop());
  const flushed = await flushMicrophone(round);
  if (activeListening !== round) return;
  closeMicrophone(round);

  if (round.blockSize) round.blocks.push(round.building.subarray(0, round.blockSize));
  if (round.blocks.length) {
    round.completedAudio.push({
      blocks: round.blocks,
      position: round.captured + round.blockSize / recognitionStep,
    });
    round.blocks = [];
  }
  await round.analysis;
  if (activeListening !== round) return;
  await analyzeWindow(round);
  if (activeListening !== round) return;

  if (!round.transcript.length) {
    recognizedText.textContent = "No words were recognized in this recording.";
  } else {
    recognizedText.classList.add("transcript-complete");
    recognizedText.scrollTop = 0;
  }
  round.diagnosticComplete = flushed;
  finishListening(round, flushed
    ? "Microphone off · transcript complete."
    : "Microphone off · transcript may be missing the last audio samples.");
}

function openMicrophone(round) {
  const request = microphoneRequest.then(async () => {
    if (activeListening !== round) return;
    const stream = await navigator.mediaDevices.getUserMedia({
      audio: { channelCount: 1, autoGainControl: false, echoCancellation: false, noiseSuppression: false },
      video: false,
    });
    if (activeListening === round) {
      round.stream = stream;
    } else {
      stream.getTracks().forEach((track) => track.stop());
    }
  });
  microphoneRequest = request.catch(() => {});
  return request;
}

function analyzeWindow(round) {
  round.analysis ??= analyzeMostRecent(round).catch((error) => {
    finishListening(round, error.message);
  }).finally(() => {
    round.analysis = null;
  });
  return round.analysis;
}

function publishStableTranscript(round) {
  if (round.stopping) return;
  const text = [...round.transcript, round.stableDraft].filter(Boolean).join("\n");
  if (text) window.projection.publishCaption(text);
}

function renderTranscript(round) {
  const text = [...round.transcript, round.draft].filter(Boolean).join("\n");
  if (!text) {
    recognizedText.textContent = "Waiting for the first recognized words…";
    recognizedText.removeAttribute("lang");
    recognizedText.classList.add("transcript-placeholder");
    return;
  }
  if (text === recognizedText.textContent) return;

  const following = recognizedText.scrollTop + recognizedText.clientHeight >= recognizedText.scrollHeight - 8;
  recognizedText.textContent = text;
  recognizedText.lang = "pl";
  recognizedText.classList.remove("transcript-placeholder");
  if (following) recognizedText.scrollTop = recognizedText.scrollHeight;
}

function updateDraft(round, text) {
  const previous = round.previousDraft.split(/\s+/);
  const words = text.split(/\s+/);
  const normalize = (word) => word.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");
  let shared = 0;
  while (shared < previous.length && shared < words.length &&
         normalize(previous[shared]) === normalize(words[shared])) {
    shared++;
  }
  if (shared >= 3 && shared > round.stableWords) {
    round.stableDraft = words.slice(0, shared).join(" ");
    round.stableWords = shared;
  }
  round.draft = text;
}

async function analyzeMostRecent(round) {
  while (activeListening === round) {
    const job = analysisRequest.then(() => {
      if (activeListening !== round) return;
      const completed = round.completedAudio.shift();
      if (!completed && (round.stopping || !round.blocks.length ||
                         round.lastTested === round.captured)) return;
      const blocks = completed ? completed.blocks : round.blocks;
      const audio = new Float32Array(blocks.reduce((length, block) => length + block.length, 0));
      let offset = 0;
      for (const block of blocks) {
        audio.set(block, offset);
        offset += block.length;
      }
      round.lastTested = completed ? completed.position : round.captured;
      const diagnostic = round.diagnosticId ? {
        id: round.diagnosticId,
        startSample: Math.round(round.lastTested * recognitionStep) - audio.length,
      } : undefined;
      return recognitionBridge.analyze(audio, diagnostic).then((result) => ({ result, completed }));
    });
    analysisRequest = job.catch(() => {});
    const analysis = await job;
    if (activeListening !== round || !analysis) return;
    const { result, completed } = analysis;

    if (completed) {
      const text = result.transcript || round.stableDraft;
      if (text) round.transcript.push(text);
      round.draft = "";
      round.previousDraft = "";
      round.stableDraft = "";
      round.stableWords = 0;
    } else {
      if (result.transcript) updateDraft(round, result.transcript);
      round.previousDraft = result.transcript;
    }
    renderTranscript(round);
    if (round.diagnosticId && Number.isInteger(result.diagnosticWindow)) {
      const text = recognizedText.classList.contains("transcript-placeholder") ? "" : recognizedText.textContent;
      recognitionBridge.diagnosticText(round.diagnosticId, result.diagnosticWindow, completed ? "final" : "draft", text);
    }
    publishStableTranscript(round);

    if (result.suggestion) {
      recognizedTitle.textContent = result.suggestion;
      suggestionButton.dataset.title = result.suggestion;
      suggestionButton.hidden = false;
    }
    if (!round.stopping) {
      recognitionStatus.textContent = result.quiet
        ? "Listening · the microphone signal is very quiet."
        : `Listening · transcribed through ${round.lastTested * recognitionStep / micSampleRate} seconds.`;
    }
  }
}

function captureSamples(round, { samples, peak }) {
  if (activeListening !== round) return;
  if (round.diagnosticId) {
    recognitionBridge.diagnosticAudio(round.diagnosticId, round.diagnosticOffset, samples);
    round.diagnosticOffset += samples.length;
  }
  if (!round.stopping) micLevel.value = Math.sqrt(peak);

  // A phrase gets a draft while recording, then one final pass before it is appended.
  const remaining = recognitionStep - round.blockSize;
  const count = Math.min(remaining, samples.length);
  round.building.set(samples.subarray(0, count), round.blockSize);
  round.blockSize += count;
  if (round.blockSize === recognitionStep) {
    round.blocks.push(round.building);
    round.captured++;
    if (round.blocks.length === blocksPerPhrase) {
      round.completedAudio.push({ blocks: round.blocks, position: round.captured });
      round.blocks = [];
    }
    round.building = new Float32Array(recognitionStep);
    round.building.set(samples.subarray(count));
    round.blockSize = samples.length - count;
    if (!round.stopping) {
      analyzeWindow(round);
    }
  }
}

async function startListening() {
  const context = new AudioContext({ sampleRate: micSampleRate });
  const saveDiagnostics = recordDiagnostics.checked;
  const round = {
    context,
    stream: null,
    processor: null,
    blocks: [],
    completedAudio: [],
    transcript: [],
    draft: "",
    previousDraft: "",
    stableDraft: "",
    stableWords: 0,
    building: new Float32Array(recognitionStep),
    blockSize: 0,
    captured: 0,
    lastTested: 0,
    analysis: null,
    stopping: false,
    flushed: null,
    diagnosticId: null,
    diagnosticOffset: 0,
    diagnosticComplete: false,
  };
  activeListening = round;
  startListeningButton.disabled = true;
  stopListeningButton.disabled = false;
  recordDiagnostics.checked = false;
  recordDiagnostics.disabled = true;
  delete diagnosticStatus.dataset.capture;
  diagnosticStatus.textContent = "";
  recognizedTitle.textContent = "No confident match yet.";
  recognizedText.textContent = "Waiting for the first recognized words…";
  recognizedText.removeAttribute("lang");
  recognizedText.classList.remove("transcript-complete");
  recognizedText.classList.add("transcript-placeholder");
  suggestionButton.hidden = true;
  delete suggestionButton.dataset.title;
  recognitionStatus.textContent = "Loading the local recognition model…";

  try {
    await Promise.all([
      context.resume(),
      context.audioWorklet.addModule("microphone-worklet.js"),
      recognitionBridge.prepare(),
    ]);
    if (activeListening !== round) return;
    if (saveDiagnostics) {
      diagnosticStatus.textContent = "Choose a folder for the audio diagnostics.";
      try {
        const id = await recognitionBridge.startDiagnostics(context.sampleRate);
        if (activeListening !== round) {
          if (id) await recognitionBridge.stopDiagnostics(id, false);
          return;
        }
        round.diagnosticId = id;
        if (id) diagnosticStatus.dataset.capture = id;
        diagnosticStatus.textContent = id ? "Saving this session locally." : "Audio diagnostics canceled.";
      } catch (error) {
        if (activeListening === round) diagnosticStatus.textContent = `Could not start audio diagnostics: ${error.message}`;
      }
    }
    if (activeListening !== round) return;
    recognitionStatus.textContent = "Waiting for microphone access…";
    await openMicrophone(round);
    if (activeListening !== round) return;

    const track = round.stream.getAudioTracks()[0];
    if (round.diagnosticId) {
      const { sampleRate, channelCount, echoCancellation, noiseSuppression, autoGainControl } = track.getSettings();
      recognitionBridge.diagnosticSettings(round.diagnosticId, { sampleRate, channelCount, echoCancellation, noiseSuppression, autoGainControl });
    }
    track.addEventListener("ended", () => {
      void stopAndFinalize(round).catch((error) => finishListening(round, error.message));
    });
    const source = context.createMediaStreamSource(round.stream);
    const processor = new AudioWorkletNode(context, "microphone-capture", {
      channelCount: 1,
      channelCountMode: "explicit",
    });
    round.processor = processor;
    processor.port.onmessage = ({ data }) => {
      if (data === "flushed") round.flushed?.();
      else captureSamples(round, data);
    };
    source.connect(processor);
    processor.connect(context.destination);
    micSignal.hidden = false;
    recognitionStatus.textContent = "Listening — play the song now.";
  } catch (error) {
    const message = error.name === "NotAllowedError"
      ? "Microphone access was denied. Allow it in System Settings and try again."
      : error.message;
    finishListening(round, message);
  }
}

startListeningButton.addEventListener("click", () => {
  void startListening().catch((error) => { recognitionStatus.textContent = error.message; });
});
stopListeningButton.addEventListener("click", () => {
  const round = activeListening;
  if (round) void stopAndFinalize(round).catch((error) => finishListening(round, error.message));
});
captionSwitch.addEventListener("change", () => {
  if (captionSwitch.checked && activeListening) publishStableTranscript(activeListening);
});
