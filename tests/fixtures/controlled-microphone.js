// Run in the operator renderer before starting recognition. The fixture drives
// the app's AudioWorklet processor with deterministic input instead of a device.
(() => {
  let processorClass;
  let microphone;
  let stopped;
  let ignoreFlush = false;

  globalThis.AudioWorkletProcessor = class {
    port = {};
  };
  globalThis.registerProcessor = (_name, processor) => {
    processorClass = processor;
  };
  globalThis.AudioContext = class {
    state = "running";
    destination = {};
    audioWorklet = { addModule: async () => {} };

    constructor({ sampleRate }) { this.sampleRate = sampleRate; }

    async resume() {}
    async close() { this.state = "closed"; }
    createMediaStreamSource() { return { connect() {} }; }
  };
  globalThis.AudioWorkletNode = class {
    constructor() {
      const processor = new processorClass();
      microphone = processor;
      this.port = {
        postMessage: (data) => {
          if (!ignoreFlush) queueMicrotask(() => processor.port.onmessage({ data }));
        },
      };
      processor.port.postMessage = (data) => {
        queueMicrotask(() => this.port.onmessage?.({ data }));
      };
    }

    connect() {}
    disconnect() {}
  };
  navigator.mediaDevices.getUserMedia = async () => {
    stopped = false;
    const track = {
      addEventListener() {},
      getSettings: () => ({ sampleRate: 48_000, channelCount: 1, autoGainControl: false }),
      stop() { stopped = true; },
    };
    return { getTracks: () => [track], getAudioTracks: () => [track] };
  };

  globalThis.feedMicrophone = (count, value = 0.125) => {
    for (let offset = 0; offset < count; offset += 128) {
      const channel = new Float32Array(Math.min(128, count - offset)).fill(value);
      microphone.process([[channel]]);
    }
  };
  globalThis.isTestMicrophoneStopped = () => stopped;
  globalThis.ignoreMicrophoneFlush = () => { ignoreFlush = true; };
})();
