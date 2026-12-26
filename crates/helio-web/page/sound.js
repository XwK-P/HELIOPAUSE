// Runs in the browser's audio thread, with its own copy of the game's code.
import { initSync, Sound } from './helio_web.js';

class Stand extends AudioWorkletProcessor {
  constructor({ processorOptions }) {
    super();
    initSync({ module: new WebAssembly.Module(processorOptions.code) });
    this.sound = new Sound(sampleRate);
    this.port.onmessage = ({ data }) => (data ? this.sound.describe(data) : this.sound.start_over());
  }

  process(_, [[left, right]]) {
    if (left) this.sound.render(left, right ?? new Float32Array(left.length));
    return true;
  }
}

registerProcessor('stand', Stand);
