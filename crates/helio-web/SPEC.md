# helio-web

The browser version: the same renderer, simulation and sound as the desktop game, in a page of our own instead of Bevy.

**Governed by** [docs/tech/08](../../docs/tech/08-platforms-and-performance.md).

`cargo run -p helio-web` writes the whole page into `target/web`. Any web server can serve that folder. It asks no other server for anything and needs WebGPU.

- `src/` is what the page can ask of the game (`Game`), the canvas (`screen`), and the sound for the browser's audio thread (`Sound`).
- `page/` is the page: `index.html`, `style.css`, the frame loop and text (`main.js`), pointer and keys (`controls.js`), and the audio device (`speaker.js`, `sound.js`).
- For tests: `?quick&lines=108` draws coarsely enough for a machine without a graphics card, `?shot=3` starts at a camera, `?take`, `?benchmark` and `?hide` do what they say.

**Rules**
- Sound starts only after a click or a key, as browsers demand.
- At most two frames wait for the graphics card.
- A browser can't stop waiting for the screen, so a benchmark hands over its next frame as soon as the card is done with an earlier one.
