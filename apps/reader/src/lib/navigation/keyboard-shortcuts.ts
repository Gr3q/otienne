// oxlint-disable typescript/prefer-readonly-parameter-types -- DOM events and elements are mutable platform objects.

const matchesRefreshShortcut = (event: KeyboardEvent): boolean =>
  event.key.toLowerCase() === 'r' &&
  !event.altKey &&
  !event.ctrlKey &&
  !event.metaKey &&
  !event.shiftKey &&
  !event.repeat;

const isEditableTarget = (target: EventTarget | null): boolean => {
  if (!(target instanceof HTMLElement)) {
    return false;
  }

  return (
    target.matches('input, textarea, select') ||
    target.isContentEditable ||
    target.closest('[contenteditable="true"]') !== null
  );
};

export { isEditableTarget, matchesRefreshShortcut };
