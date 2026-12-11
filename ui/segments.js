'use strict';

/* The highlight that slides to the chosen segment of a launch bar. The bars are rebuilt on every change,
   so the previous position is remembered here for the highlight to start from. */
function slidingThumb() {
  let last = null;
  return (group) => {
    const thumb = document.createElement('span');
    thumb.className = 'thumb';
    thumb.setAttribute('aria-hidden', 'true');
    group.prepend(thumb);
    const place = ({ x, y, width, height }) =>
      Object.assign(thumb.style, { width: `${width}px`, height: `${height}px`, transform: `translate(${x}px, ${y}px)` });
    // Observing also covers a bar that is built while hidden, and segments that wrap on resize.
    new ResizeObserver(() => {
      const on = group.querySelector('[aria-checked="true"]');
      if (!on?.offsetWidth) return;
      if (last && !thumb.classList.contains('moves')) {
        place(last);
        void thumb.offsetWidth;
      }
      thumb.classList.add('moves');
      last = { x: on.offsetLeft, y: on.offsetTop, width: on.offsetWidth, height: on.offsetHeight };
      place(last);
    }).observe(group);
  };
}
