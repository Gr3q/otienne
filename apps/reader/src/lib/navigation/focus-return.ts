// oxlint-disable typescript/prefer-readonly-parameter-types -- DOM elements are mutable platform objects.

const isUsableFocusTarget = (
  target: HTMLElement | undefined,
  root: Document,
): target is HTMLElement =>
  target !== undefined &&
  target !== root.body &&
  target.isConnected &&
  !target.matches(':disabled') &&
  target.closest('[inert]') === null;

const resolveFocusTarget = (
  preferred?: HTMLElement,
  root: Document = document,
): HTMLElement | undefined => {
  if (isUsableFocusTarget(preferred, root)) {
    return preferred;
  }

  const fallback =
    root.querySelector<HTMLElement>('[data-reauth-return-focus]') ??
    root.querySelector<HTMLElement>('main[tabindex]') ??
    undefined;

  return isUsableFocusTarget(fallback, root) ? fallback : undefined;
};

const restoreFocus = (
  preferred?: HTMLElement,
  root: Document = document,
): HTMLElement | undefined => {
  const target = resolveFocusTarget(preferred, root);

  target?.focus({ preventScroll: true });
  return target;
};

export { resolveFocusTarget, restoreFocus };
