'use strict';

/* Shared motion helpers for the main window. Everything goes through the Web Animations API, so an animation
   can be cancelled or overtaken by the next one, and none of it runs when the system asks for reduced motion
   (the CSS handles its own animations the same way). */
const Motion = (() => {
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');

  const ease = {
    out: 'cubic-bezier(.2, .8, .2, 1)',
    inOut: 'cubic-bezier(.45, 0, .2, 1)',
    spring: 'cubic-bezier(.2, .9, .25, 1.15)',
    bounce: 'cubic-bezier(.34, 1.56, .64, 1)',
  };

  /* Resolves when the animation ends, and also when it is cancelled, so callers can chain clean-up on it. */
  function play(el, keyframes, options = {}) {
    if (!el || !el.animate || reduced.matches) return Promise.resolve();
    const animation = el.animate(keyframes, { duration: 300, easing: ease.out, ...options });
    return animation.finished.then(() => undefined, () => undefined);
  }

  /* Elements come in one after the other, each rising from `y` pixels below. */
  function stagger(elements, { y = 10, step = 50, duration = 400, from = 0 } = {}) {
    [...elements].forEach((el, i) => {
      play(el, [{ opacity: 0, transform: `translateY(${y}px)` }, { opacity: 1, transform: 'none' }],
        { duration, delay: from + i * step, fill: 'backwards' });
    });
  }

  const same = (node) => node;

  /* Where each element is now, by key: the "first" half of a FLIP move. */
  function rects(elements, keyOf = same) {
    const map = new Map();
    for (const el of elements) map.set(keyOf(el), el.getBoundingClientRect());
    return map;
  }

  /* The "last" and "play" halves: every node that was on screen glides from its old place to its new one.
     Returns the nodes that were not there before, for the caller to bring in. */
  function flip(before, nodes, keyOf = same) {
    const entering = [];
    for (const node of nodes) {
      const old = before.get(keyOf(node));
      if (!old) { entering.push(node); continue; }
      const now = node.getBoundingClientRect();
      const dx = old.left - now.left;
      const dy = old.top - now.top;
      if (Math.abs(dx) < 1 && Math.abs(dy) < 1) continue;
      play(node, [{ transform: `translate(${dx}px, ${dy}px)` }, { transform: 'none' }], { duration: 480, easing: ease.spring });
    }
    return entering;
  }

  return { ease, play, stagger, rects, flip };
})();
