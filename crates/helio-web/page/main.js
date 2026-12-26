// The page around the game: it opens the graphics card, runs the clock and writes what the game says.
import init, { Game } from './helio_web.js';
import { listen } from './controls.js';
import { Speaker } from './speaker.js';

const REST = 6000; // The choices go away when nothing has been touched for this long, ms.
const parts = Object.fromEntries([...document.querySelectorAll('[id]')].map((node) => [node.id, node]));
const asked = new URLSearchParams(location.search);

function say(words) {
  parts.message.textContent = words;
  parts.message.classList.add('words');
  parts.message.hidden = false;
}

const write = (node, words) => {
  if (node.textContent !== words) node.textContent = words;
};

async function load() {
  const response = await fetch('helio_web_bg.wasm');
  if (!response.ok) throw new Error(`The game's code could not be loaded (${response.status})`);
  const code = await response.arrayBuffer();
  await init({ module_or_path: code });
  return code;
}

/// Which computer this is, as far as the browser tells.
async function machine() {
  const info = (await navigator.gpu.requestAdapter({ powerPreference: 'high-performance' }))?.info;
  const graphics = [info?.vendor, info?.architecture, info?.device, info?.description].filter(Boolean).join(' ') || 'not told by the browser';
  return { system: navigator.userAgent, graphics, software: Boolean(info?.isFallbackAdapter) || /swiftshader|llvmpipe|basic render/i.test(graphics) };
}

class Page {
  hidden = asked.has('hide');
  rate = true;
  touchedAt = performance.now();
  busy = 0;
  scene = 0;
  written = 0;
  drawn = 0;

  constructor(game, code, computer) {
    this.game = game;
    this.computer = computer;
    this.speaker = new Speaker(code);
    this.trace = parts.trace.querySelector('canvas').getContext('2d');
    this.addCameras();
    this.addChoices();
    if (asked.has('quick')) game.draw_coarsely();
    if (asked.has('reduced-flash')) game.reduced_flash = true;
    if (asked.has('lines')) game.height = Number(asked.get('lines'));
    if (asked.has('shot')) game.choose(Number(asked.get('shot')) - 1);
    const channel = new MessageChannel();
    channel.port1.onmessage = () => this.step(performance.now());
    this.soon = () => channel.port2.postMessage(null);
  }

  touched = () => (this.touchedAt = performance.now());

  addCameras() {
    this.cameras = Game.cameras().map((name, i) => {
      const button = document.createElement('button');
      button.append(name, Object.assign(document.createElement('kbd'), { textContent: i + 1 }));
      button.onclick = () => this.game.choose(i);
      return button;
    });
    const hint = Object.assign(document.createElement('p'), { textContent: 'drag to look, W A S D to walk, wheel to zoom' });
    parts.cameras.append(...this.cameras, hint);
  }

  addChoices() {
    const acts = {
      take: () => this.game.play_take(false),
      'take-far': () => this.game.play_take(true),
      benchmark: () => this.game.start_benchmark(),
      quality: () => this.game.next_quality(),
      height: () => this.game.next_height(),
      sound: () => this.speaker.toggle(),
      motion: () => (this.game.reduced_motion = !this.game.reduced_motion),
      flash: () => (this.game.reduced_flash = !this.game.reduced_flash),
      range: () => this.game.next_range(),
      full: () => this.fullScreen(),
      hide: () => (this.hidden = !this.hidden),
      rate: () => (this.rate = !this.rate),
    };
    for (const [id, act] of Object.entries(acts)) {
      parts[id].onclick = (event) => {
        act();
        // The space bar belongs to the switch, not to whatever was clicked last.
        if (event.detail) event.currentTarget.blur();
      };
    }
    parts.full.hidden = !document.fullscreenEnabled;
    const escape = () => this.game.stand_down();
    const keys = { KeyT: acts.take, KeyM: acts.sound, KeyF: acts.full, KeyH: acts.hide, F3: acts.rate, Escape: escape };
    listen(this.game, parts.picture, parts.switch, keys, this.touched);
    parts.close.onclick = () => parts.card.close();
    // A hidden page is drawn seldom or not at all.
    document.addEventListener('visibilitychange', () => document.hidden && this.measuring && this.giveUp());
    parts.copy.onclick = () => this.copy();
  }

  fullScreen() {
    const change = document.fullscreenElement ? document.exitFullscreen() : document.documentElement.requestFullscreen();
    change.catch(() => (parts.full.hidden = true));
  }

  /// One frame. A benchmark doesn't wait for the screen, only for the graphics card.
  step(now) {
    if (this.game.lost) throw new Error('The browser stopped the graphics card. Reload the page to try again.');
    // Frames handed over faster than they are drawn would only arrive later.
    if (this.game.waiting < 2) this.advance(now);
    if (this.measuring) this.soon();
    else requestAnimationFrame((at) => this.step(at));
  }

  advance(now) {
    const began = performance.now();
    const seconds = this.last ? Math.max(0, now - this.last) / 1000 : 0;
    this.last = now;
    const scale = devicePixelRatio || 1;
    this.game.frame(seconds, this.busy, Math.round(innerWidth * scale), Math.round(innerHeight * scale));
    this.hear();
    this.show(now);
    this.busy = performance.now() - began;
  }

  hear() {
    if (this.scene !== this.game.scene) {
      this.scene = this.game.scene;
      this.speaker.startOver();
    }
    const values = this.game.sound();
    if (values) this.speaker.hear(values);
  }

  show(now) {
    const r = this.game.readout();
    this.measuring = r.benchmark >= 0;
    parts.message.hidden = r.ready;
    parts.interface.hidden = !r.ready;
    parts.veil.style.opacity = r.fade;
    parts.slit.hidden = !r.slit;
    const clean = this.hidden && !r.taking;
    const away = (node, gone) => node.classList.toggle('away', gone);
    away(parts.title, clean || !r.title);
    away(parts.commit, clean || !r.playing);
    away(parts.strip, clean || r.fade === 1);
    away(parts.rate, clean || !(this.rate || r.taking || this.measuring));
    const resting = now - this.touchedAt > REST;
    for (const node of document.querySelectorAll('.fleeting')) away(node, clean || !r.playing || resting);
    parts.caption.hidden = clean || !r.caption || r.fade === 1;
    this.write(r, now);
    this.finish();
    r.free();
  }

  write(r, now) {
    write(parts.speaker, r.speaker);
    write(parts.line, r.caption);
    write(parts.prompt, r.prompt);
    const guard = parts.switch.querySelector('.guard');
    guard.dataset.word = r.button;
    parts.switch.setAttribute('aria-label', r.button);
    parts.switch.style.setProperty('--lift', r.guard);
    parts.switch.classList.toggle('up', r.guard > 0.76);
    parts.switch.classList.toggle('thrown', r.thrown);
    write(parts.clock, r.clock);
    const [pressure, ...dials] = r.gauges;
    write(parts.pressure, pressure);
    dials.forEach((words, i) => write(parts.dials.children[i], words));
    this.cameras.forEach((button, i) => button.setAttribute('aria-pressed', i === r.shot));
    write(parts.quality, `Quality: ${this.game.quality}${this.game.quality_waits ? ', after this test' : ''}`);
    write(parts.motion, `Reduced motion: ${this.game.reduced_motion ? 'on' : 'off'}`);
    write(parts.flash, `Reduced flash: ${this.game.reduced_flash ? 'on' : 'off'}`);
    write(parts.height, `Picture: ${this.game.height} lines`);
    parts.sound.firstChild.data = this.speaker.muted ? 'Sound: off ' : 'Sound: on ';
    write(parts.range, `Heard on: ${this.game.range}`);
    if (now - this.written > 500) {
      this.written = now;
      const progress = this.measuring ? `Benchmark ${Math.round(r.benchmark * 100)}%, Esc stops it   ` : '';
      write(parts.rate, progress + this.game.frame_rate());
    }
    if (now - this.drawn > 50) {
      this.drawn = now;
      this.drawStrip();
    }
  }

  drawStrip() {
    const { width, height } = this.trace.canvas;
    const pixels = this.game.strip(width, height, 2);
    this.trace.putImageData(new ImageData(new Uint8ClampedArray(pixels.buffer, pixels.byteOffset, pixels.length), width, height), 0, 0);
    const marks = this.game.marks();
    if (marks.length !== this.marked) {
      this.marked = marks.length;
      parts.trace.querySelectorAll('span').forEach((node) => node.remove());
      marks.forEach((along, i) => {
        const mark = Object.assign(document.createElement('span'), { textContent: i ? i * 10 : '0 s' });
        mark.style.left = `${along * 100}%`;
        parts.trace.append(mark);
      });
    }
  }

  finish() {
    if (!this.measuring) return;
    const { system, graphics, software } = this.computer;
    const outcome = this.game.outcome(system, graphics, software);
    if (!outcome) return;
    this.card(outcome);
    console.log(outcome.full);
  }

  giveUp() {
    this.game.stand_down();
    this.card({ verdict: 'The page was hidden, so the result would mean nothing. Run it again and leave the page in front.' });
  }

  card(outcome) {
    for (const id of ['verdict', 'average', 'low', 'goals', 'slowest']) write(parts[id], outcome[id] ?? '');
    parts['full-result'].value = outcome.full ?? outcome.verdict;
    parts['full-result'].hidden = true;
    write(parts.copy, 'Copy the full result');
    parts.card.showModal();
  }

  async copy() {
    try {
      await navigator.clipboard.writeText(parts['full-result'].value);
      write(parts.copy, 'Copied');
    } catch {
      parts['full-result'].hidden = false;
      parts['full-result'].select();
      write(parts.copy, 'Copy it from here');
    }
  }
}

async function open() {
  if (!navigator.gpu) {
    say('This browser has no WebGPU, which the picture is drawn with.\nIt works in Safari 26 and later on macOS 26, and in current Chrome and Edge.');
    return;
  }
  try {
    const [code, computer] = await Promise.all([load(), machine()]);
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const game = await Game.open(parts.picture, asked.has('seed') ? Number(asked.get('seed')) : undefined, still);
    const page = new Page(game, code, computer);
    if (asked.has('take')) game.play_take(asked.get('take') === 'c');
    if (asked.has('benchmark')) game.start_benchmark();
    const fail = (problem) => {
      if (!page.speaker.muted) page.speaker.toggle();
      parts.picture.style.visibility = 'hidden';
      parts.interface.hidden = true;
      say(`Something went wrong, and the test stopped.\n${problem.message ?? problem}`);
    };
    const step = page.step.bind(page);
    page.step = (now) => {
      try {
        step(now);
      } catch (problem) {
        console.error(problem);
        fail(problem);
      }
    };
    globalThis.heliopause = page;
    requestAnimationFrame(page.step);
  } catch (problem) {
    console.error(problem);
    say(`The game could not start.\n${problem.message ?? problem}`);
  }
}

open();
