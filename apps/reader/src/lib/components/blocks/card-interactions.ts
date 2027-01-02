// oxlint-disable typescript/prefer-readonly-parameter-types -- DOM event targets are mutable platform objects.
const INTERACTIVE_SELECTOR =
  'button, a, input, textarea, select, summary, [role="button"], [role="menuitem"]';

const isInteractiveTarget = (target: EventTarget | undefined): boolean =>
  target instanceof Element && Boolean(target.closest(INTERACTIVE_SELECTOR));

const hasTextSelection = (): boolean => {
  const selection = globalThis.getSelection();

  return (selection?.toString().length ?? 0) > 0;
};

export { hasTextSelection, isInteractiveTarget };
