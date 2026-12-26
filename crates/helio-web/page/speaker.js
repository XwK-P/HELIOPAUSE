// The audio device. It may only start after a click or a key, and the game goes on without it.
import { Sound } from './helio_web.js';

export class Speaker {
  muted = false;
  #code;
  #context;
  #volume;
  #tell = () => {};

  constructor(code) {
    this.#code = code;
    for (const kind of ['pointerup', 'click', 'keydown']) addEventListener(kind, () => this.#wake());
    document.addEventListener('visibilitychange', () => (document.hidden ? this.#context?.suspend() : this.#wake()));
  }

  /// What the last picture sounds like.
  hear(values) {
    this.#tell(values);
  }

  startOver() {
    this.#tell(null);
  }

  toggle() {
    this.muted = !this.muted;
    this.#volume?.gain.setTargetAtTime(this.muted ? 0 : 1, this.#context.currentTime, 0.03);
  }

  #wake() {
    if (this.#context) {
      if (this.#context.state === 'suspended') this.#context.resume().catch(() => {});
      return;
    }
    try {
      // The browser fits this to the speakers, whatever rate they run at.
      this.#context = new AudioContext({ latencyHint: 'interactive', sampleRate: 48000 });
    } catch (problem) {
      console.warn('No sound:', problem);
      return;
    }
    this.#volume = new GainNode(this.#context, { gain: this.muted ? 0 : 1 });
    this.#volume.connect(this.#context.destination);
    this.#onItsOwnThread().catch((problem) => {
      console.warn('The sound shares a thread with the picture:', problem);
      this.#onThisThread();
    });
  }

  async #onItsOwnThread() {
    await this.#context.audioWorklet.addModule('sound.js');
    const node = new AudioWorkletNode(this.#context, 'stand', { numberOfInputs: 0, outputChannelCount: [2], processorOptions: { code: this.#code } });
    node.onprocessorerror = (event) => console.error('The sound stopped:', event.message ?? event);
    node.connect(this.#volume);
    this.#tell = (values) => node.port.postMessage(values);
  }

  #onThisThread() {
    const sound = new Sound(this.#context.sampleRate);
    const node = this.#context.createScriptProcessor(2048, 0, 2);
    node.onaudioprocess = ({ outputBuffer }) => sound.render(outputBuffer.getChannelData(0), outputBuffer.getChannelData(1));
    node.connect(this.#volume);
    this.#tell = (values) => (values ? sound.describe(values) : sound.start_over());
  }
}
