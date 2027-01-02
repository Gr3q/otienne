import { expect, test } from 'vitest';
import { isEditableTarget, matchesRefreshShortcut } from '../keyboard-shortcuts';

test('matchesRefreshShortcut accepts unmodified r', () => {
  expect(matchesRefreshShortcut(new KeyboardEvent('keydown', { key: 'r' }))).toBe(true);
});

test('matchesRefreshShortcut ignores other keys, modifiers, and repeats', () => {
  expect([
    matchesRefreshShortcut(new KeyboardEvent('keydown', { key: 'x' })),
    matchesRefreshShortcut(new KeyboardEvent('keydown', { key: 'R', shiftKey: true })),
    matchesRefreshShortcut(new KeyboardEvent('keydown', { ctrlKey: true, key: 'r' })),
    matchesRefreshShortcut(new KeyboardEvent('keydown', { key: 'r', metaKey: true })),
    matchesRefreshShortcut(new KeyboardEvent('keydown', { key: 'r', repeat: true })),
  ]).toEqual([false, false, false, false, false]);
});

test('isEditableTarget detects text controls and contenteditable descendants', () => {
  const input = document.createElement('input');
  const editable = document.createElement('div');
  const child = document.createElement('span');
  const plain = document.createElement('div');

  editable.setAttribute('contenteditable', 'true');
  editable.append(child);

  expect([
    isEditableTarget(input),
    isEditableTarget(child),
    isEditableTarget(editable),
    isEditableTarget(plain),
    isEditableTarget(document),
  ]).toEqual([true, true, true, false, false]);
});
