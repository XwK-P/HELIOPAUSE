# helio-session

One sitting at the stand: the running simulation, the controls and the camera, put together once for the desktop game and the browser.

**Governed by** [docs/tech/01](../../docs/tech/01-architecture.md) section 3 and the direction sheet for the night firing, sections 5 and 6.

A host calls `update(&Controls, dt)` once per frame and draws the `Frame` it gets back: the true state for the picture and the sound, the camera, and how black the picture is. Text comes from `view`, `caption`, `face` and `strip`.

The player has the controls, or one of these does:
- a take, from its own fresh stand, which ends by handing over the camera where it stands;
- a benchmark, which fires and films by itself and leaves its samples in `take_result`.

**Rules**
- `scene` changes whenever the stand starts over. The host then needs a fresh renderer and fresh sound, and calls `update` only once they are there.
- Nothing here draws, plays or reads a clock.
