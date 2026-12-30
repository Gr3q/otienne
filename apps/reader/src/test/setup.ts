import '@testing-library/jest-dom/vitest';

if (typeof Element.prototype.animate !== 'function') {
  Object.defineProperty(Element.prototype, 'animate', {
    configurable: true,
    value: () => ({ cancel: () => 0 }),
  });
}

Object.defineProperty(Element.prototype, 'getClientRects', {
  configurable: true,
  // oxlint-disable-next-line typescript/prefer-readonly-parameter-types -- The DOM shim reads the element receiver.
  value(this: Element) {
    return [this.getBoundingClientRect()];
  },
});
