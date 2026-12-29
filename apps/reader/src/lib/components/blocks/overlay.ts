// oxlint-disable typescript/prefer-readonly-parameter-types -- DOM elements and events are mutable platform objects.

import type { Attachment } from 'svelte/attachments';

const FOCUSABLE_SELECTOR = [
  'a[href]',
  'button:not([disabled])',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(',');

const LAST_INDEX = -1;

const getFocusable = (node: HTMLElement): HTMLElement[] =>
  [...node.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)].filter(
    (element) => element.tabIndex >= 0,
  );

const focusInitial = (node: HTMLElement) => {
  const autofocus = node.querySelector<HTMLElement>('[data-autofocus]:not([disabled])');
  const [first] = getFocusable(node);
  const target = autofocus ?? first ?? node;

  target.focus();
};

const handleShiftTab = (
  node: HTMLElement,
  event: KeyboardEvent,
  focusable: readonly HTMLElement[],
) => {
  const [first] = focusable;
  const last = focusable.at(LAST_INDEX);

  if (first === undefined || last === undefined) {
    return;
  }

  const active = document.activeElement;
  const isAtStart = active === first || active === node || !node.contains(active);

  if (!isAtStart) {
    return;
  }

  event.preventDefault();
  last.focus();
};

const handleForwardTab = (event: KeyboardEvent, focusable: readonly HTMLElement[]) => {
  const last = focusable.at(LAST_INDEX);

  if (last === undefined || document.activeElement !== last) {
    return;
  }

  event.preventDefault();
  const [first] = focusable;
  first?.focus();
};

const handleTab = (node: HTMLElement, event: KeyboardEvent) => {
  const focusable = getFocusable(node);

  if (focusable.length === 0) {
    event.preventDefault();
    node.focus();
    return;
  }

  if (event.shiftKey) {
    handleShiftTab(node, event, focusable);
    return;
  }

  handleForwardTab(event, focusable);
};

const createKeydownHandler =
  (node: HTMLElement, onEscape: () => void) => (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      event.stopPropagation();
      onEscape();
      return;
    }

    if (event.key === 'Tab') {
      handleTab(node, event);
    }
  };

const portal = (node: HTMLElement): (() => void) => {
  document.body.append(node);

  return () => {
    node.remove();
  };
};

const focusTrap =
  (onEscape: () => void): Attachment<HTMLElement> =>
  (node) => {
    const { activeElement } = document;
    const previousFocus = activeElement instanceof HTMLElement ? activeElement : undefined;
    const handleKeydown = createKeydownHandler(node, onEscape);

    node.addEventListener('keydown', handleKeydown);
    focusInitial(node);

    return () => {
      node.removeEventListener('keydown', handleKeydown);

      if (previousFocus !== undefined && previousFocus !== document.body) {
        previousFocus.focus();
      }
    };
  };

export { focusTrap, portal };
