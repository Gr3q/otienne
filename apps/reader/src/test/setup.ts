import '@testing-library/jest-dom/vitest';

if (typeof Element.prototype.animate !== 'function') {
  Object.defineProperty(Element.prototype, 'animate', {
    configurable: true,
    value: () => ({ cancel: () => 0 }),
  });
}
