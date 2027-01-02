import { afterEach, expect, test } from 'vitest';
import { restoreFocus } from '../focus-return';

afterEach(() => {
  document.body.replaceChildren();
});

const createFallback = (): HTMLDivElement => {
  const fallback = document.createElement('div');

  fallback.dataset.reauthReturnFocus = '';
  fallback.tabIndex = 0;
  document.body.append(fallback);
  return fallback;
};

test('restoreFocus prefers a connected enabled element', () => {
  const preferred = document.createElement('button');
  const fallback = createFallback();

  document.body.append(preferred);

  expect(restoreFocus(preferred)).toBe(preferred);
  expect(preferred).toHaveFocus();
  expect(fallback).not.toHaveFocus();
});

test('restoreFocus falls back when the preferred target is absent', () => {
  const fallback = createFallback();

  expect(restoreFocus()).toBe(fallback);
  expect(fallback).toHaveFocus();
});

test('restoreFocus falls back when the preferred target is disabled or disconnected', () => {
  const preferred = document.createElement('button');
  const fallback = createFallback();

  document.body.append(preferred);

  preferred.disabled = true;
  expect(restoreFocus(preferred)).toBe(fallback);
  expect(fallback).toHaveFocus();

  preferred.disabled = false;
  preferred.remove();
  expect(restoreFocus(preferred)).toBe(fallback);
});

test('restoreFocus ignores an inert preferred target', () => {
  const preferred = document.createElement('button');
  const fallback = createFallback();
  const wrapper = document.createElement('div');

  wrapper.setAttribute('inert', '');
  wrapper.append(preferred);
  document.body.append(wrapper);

  expect(restoreFocus(preferred)).toBe(fallback);
  expect(fallback).toHaveFocus();
});

test('restoreFocus prefers the marked list region over its main ancestor', () => {
  const main = document.createElement('main');
  const list = document.createElement('div');

  main.tabIndex = -1;
  list.tabIndex = 0;
  list.dataset.reauthReturnFocus = '';
  main.append(list);
  document.body.append(main);

  expect(restoreFocus()).toBe(list);
  expect(list).toHaveFocus();
});

test('restoreFocus falls back to the main region and returns undefined without a target', () => {
  expect(restoreFocus()).toBeUndefined();

  const main = document.createElement('main');

  main.tabIndex = -1;
  document.body.append(main);
  expect(restoreFocus()).toBe(main);
  expect(main).toHaveFocus();
});
