// oxlint-disable typescript/prefer-readonly-parameter-types -- DOM elements are mutable platform objects.

import { createFocusTrap } from 'focus-trap';
import type { Attachment } from 'svelte/attachments';

interface FocusTrapOptions {
  readonly returnFocus?: (() => HTMLElement | undefined) | undefined;
  readonly returnFocusOnDeactivate?: boolean;
}

const focusTrap =
  (onEscape: () => void, options: Readonly<FocusTrapOptions> = {}): Attachment<HTMLElement> =>
  (node) => {
    const autofocus = node.querySelector<HTMLElement>('[data-autofocus]:not([disabled])');
    const resolveReturnFocus = options.returnFocus;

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
      returnFocusOnDeactivate: options.returnFocusOnDeactivate ?? true,
      ...(resolveReturnFocus === undefined
        ? {}
        : { setReturnFocus: () => resolveReturnFocus() ?? false }),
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
