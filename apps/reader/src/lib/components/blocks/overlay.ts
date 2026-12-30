// oxlint-disable typescript/prefer-readonly-parameter-types -- DOM elements are mutable platform objects.

import { createFocusTrap } from 'focus-trap';
import type { Attachment } from 'svelte/attachments';

const focusTrap =
  (onEscape: () => void): Attachment<HTMLElement> =>
  (node) => {
    const autofocus = node.querySelector<HTMLElement>('[data-autofocus]:not([disabled])');

    const trap = createFocusTrap(node, {
      allowOutsideClick: () => true,
      delayInitialFocus: false,
      delayReturnFocus: false,
      escapeDeactivates: (event) => {
        event.stopPropagation();
        onEscape();
        return false;
      },
      fallbackFocus: node,
      ...(autofocus === null ? {} : { initialFocus: autofocus }),
    });

    trap.activate();

    return () => {
      trap.deactivate();
    };
  };

const portal = (node: HTMLElement): (() => void) => {
  document.body.append(node);

  return () => {
    node.remove();
  };
};

export { focusTrap, portal };
