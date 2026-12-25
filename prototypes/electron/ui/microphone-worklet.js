class MicrophoneCapture extends AudioWorkletProcessor {
  batch = new Float32Array(4096);
  count = 0;
  peak = 0;
  stopped = false;

  constructor() {
    super();
    this.port.onmessage = ({ data }) => {
      if (data !== "flush") return;
      this.stopped = true;
      if (this.count) {
        const samples = this.batch.subarray(0, this.count);
        this.port.postMessage({ samples, peak: this.peak }, [samples.buffer]);
      }
      this.port.postMessage("flushed");
    };
  }

  process(inputs) {
    const channel = inputs[0]?.[0];
    if (this.stopped || !channel) return true;

    for (const sample of channel) {
      this.batch[this.count++] = sample;
      this.peak = Math.max(this.peak, Math.abs(sample));
      if (this.count === this.batch.length) {
        this.port.postMessage({ samples: this.batch, peak: this.peak }, [this.batch.buffer]);
        this.batch = new Float32Array(4096);
        this.count = 0;
        this.peak = 0;
      }
    }
    // The output remains silent: microphone audio is never sent to the speakers.
    return true;
  }
}

registerProcessor("microphone-capture", MicrophoneCapture);
