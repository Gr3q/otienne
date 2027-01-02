import { getContext, setContext } from 'svelte';

interface TabToolbarControls {
  readonly onrefresh: (() => void) | undefined;
  readonly onShowReadChange: ((next: boolean) => void) | undefined;
  readonly refreshDisabled: boolean;
  readonly refreshing: boolean;
  readonly showReadDisabled: boolean;
}

class TabToolbar {
  controls = $state<TabToolbarControls>();

  setControls(controls: TabToolbarControls | undefined): void {
    this.controls = controls;
  }
}

const TAB_TOOLBAR_CONTEXT = Symbol('tab-toolbar');

const provideTabToolbar = (toolbar: Readonly<TabToolbar>): void => {
  setContext(TAB_TOOLBAR_CONTEXT, toolbar);
};

const useTabToolbar = (): Readonly<TabToolbar> => {
  const toolbar = getContext<Readonly<TabToolbar> | undefined>(TAB_TOOLBAR_CONTEXT);

  if (toolbar === undefined) {
    throw new Error('TabToolbar is not available in this route');
  }

  return toolbar;
};

export { provideTabToolbar, TabToolbar, useTabToolbar };
export type { TabToolbarControls };
