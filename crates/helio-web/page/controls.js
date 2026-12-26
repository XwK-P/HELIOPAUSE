// Pointer and keys. Only what needs no more than the game itself; the rest are named acts.

const WALK = ['KeyD', 'KeyA', 'KeyE', 'KeyQ', 'KeyW', 'KeyS'];

/// `acts` maps key codes to what they do. `touched` is called whenever the player does anything.
export function listen(game, canvas, lever, acts, touched) {
  const down = new Set();
  let held = false;
  const hold = (now) => {
    held = now;
    game.hold_switch(held);
  };
  const walk = () => {
    const [d, a, e, q, w, s] = WALK.map((code) => Number(down.has(code)));
    game.walk(d - a, e - q, w - s, down.has('ShiftLeft'));
  };
  const throwsSwitch = ({ code }) => code === 'Space' || (code === 'Enter' && document.activeElement === lever);

  addEventListener('keydown', (event) => {
    touched();
    if (event.metaKey || event.ctrlKey || event.altKey || document.querySelector('dialog[open]')) return;
    if (throwsSwitch(event)) {
      event.preventDefault();
      hold(true);
    } else if (!event.repeat) {
      const digit = /^Digit([1-9])$/.exec(event.code);
      if (digit) game.choose(Number(digit[1]) - 1);
      const act = acts[event.code];
      if (act) {
        // The browser has uses of its own for some keys, such as F3.
        event.preventDefault();
        act();
      }
      down.add(event.code);
      walk();
    }
  });
  addEventListener('keyup', (event) => {
    // Elsewhere the space bar presses a button, and does so when it is let go.
    if (held) event.preventDefault();
    if (throwsSwitch(event)) hold(false);
    down.delete(event.code);
    walk();
  });
  addEventListener('blur', () => {
    down.clear();
    hold(false);
    walk();
  });

  lever.addEventListener('pointerdown', (event) => {
    lever.setPointerCapture(event.pointerId);
    hold(true);
  });
  for (const kind of ['pointerup', 'pointercancel']) lever.addEventListener(kind, () => hold(false));

  let from = null;
  canvas.addEventListener('pointerdown', (event) => {
    canvas.setPointerCapture(event.pointerId);
    from = event;
  });
  canvas.addEventListener('pointermove', (event) => {
    if (from?.pointerId !== event.pointerId) return;
    game.drag((event.clientX - from.clientX) / innerHeight, (event.clientY - from.clientY) / innerHeight);
    from = event;
  });
  for (const kind of ['pointerup', 'pointercancel']) canvas.addEventListener(kind, () => (from = null));
  canvas.addEventListener('wheel', (event) => {
    event.preventDefault();
    game.zoom(-event.deltaY / (event.deltaMode === 1 ? 3 : 100));
    touched();
  }, { passive: false });
  addEventListener('pointermove', touched);
  addEventListener('pointerdown', touched);
}
