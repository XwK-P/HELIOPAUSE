# helio-session

One sitting at the stand: the running simulation, the controls and the camera, put together once for the desktop game and the browser.

**Governed by** [docs/tech/01](../../docs/tech/01-architecture.md), section 3, and for the guided steps [docs/design/teaching/02](../../docs/design/teaching/02-guided-steps.md).

**The whole game:** `sitting` joins a campaign, its place and the page that is open. `steps` follows a file of guided steps: what has happened, what holds and what the hand did decide where it stands. **Built by** `stand/game` and `stand/session-kit`.

**The night engine** is everything else, governed by the direction sheet for the night firing, sections 5 and 6. A host calls `update(&Controls, dt)` once per frame and draws the `Frame` it gets back: the true state for the picture and the sound, the camera, and how black the picture is. Text comes from `view`, `caption`, `face` and `strip`. The player has the controls, or one of these does:
- a take, from its own fresh stand, which ends by handing over the camera where it stands;
- a benchmark, which fires and films by itself and leaves its samples in `take_result`.

**Rules**
- `scene` changes whenever the stand starts over. The host then needs a fresh renderer and fresh sound, and calls `update` only once they are there.
- Guided steps read the closed lists of `helio-content` and nothing else. They never keep the player from a control.
- Nothing here draws, plays or reads a clock.
