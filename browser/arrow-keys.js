// Keyboard adapter only: Rust still owns taps, holds, chords and game actions.
export function arrowBit(key, view, presentation = false) {
  if (key !== 'ArrowLeft' && key !== 'ArrowRight') return 0;
  const graph = view === 'LongRunEv' || presentation;
  return key === 'ArrowLeft' ? (graph ? 1 : 2) : (graph ? 2 : 1);
}

export function createArrowKeys(getView, setSource, getPresentation = () => false) {
  const held = new Map();
  return {
    keydown(event) {
      if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
      event.preventDefault();
      if (event.repeat || held.has(event.key)) return;
      const bit = arrowBit(event.key, getView(), getPresentation());
      held.set(event.key, bit);
      setSource(`key:${event.key}`, bit, true);
    },
    keyup(event) {
      if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
      event.preventDefault();
      const bit = held.get(event.key);
      if (bit === undefined) return;
      held.delete(event.key);
      // Keep the original button when a hold or queued input changed screens.
      setSource(`key:${event.key}`, bit, false);
    },
    cancel() { held.clear(); }
  };
}
