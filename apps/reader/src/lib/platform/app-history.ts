import { goto } from '$app/navigation';
import { page } from '$app/state';
import { untrack } from 'svelte';
import type { AuthFlow } from '../auth/auth-flow.svelte';
import { planHistoryTransition } from '../navigation/planner';
import {
  navigationViewFromPageState,
  navigationViewsEqual,
  parseAppPageState,
} from '../navigation/state';
import type { AppNavigationView, AppPageState } from '../navigation/state';
import type { HistoryAction } from '../navigation/planner';

interface PendingReset {
  readonly target: AppPageState;
  readonly resolve: () => void;
}

interface PendingSignals {
  reset?: PendingReset;
  stateChange?: () => void;
}

interface AppHistory {
  readonly back: () => void;
  readonly handlePageState: (rawState: unknown) => void;
  readonly sync: (desired: AppNavigationView | undefined, rawState: unknown) => void;
}

const navigateBack = (): void => {
  globalThis.history.back();
};

class AppHistoryController implements AppHistory {
  readonly #flow: Readonly<AuthFlow>;
  readonly #getDesiredView: () => AppNavigationView | undefined;
  readonly #pending: PendingSignals = {};
  #navigationBusy = false;
  #needsSync = false;

  readonly back = navigateBack;

  constructor(flow: Readonly<AuthFlow>, getDesiredView: () => AppNavigationView | undefined) {
    this.#flow = flow;
    this.#getDesiredView = getDesiredView;
  }

  handlePageState(rawState: unknown): void {
    const notify = this.#pending.stateChange;

    if (notify !== undefined) {
      delete this.#pending.stateChange;
      notify();
    }

    untrack(() => {
      if (this.#flow.phase === 'loading') {
        return;
      }

      if (this.#handlePendingReset(rawState)) {
        return;
      }

      this.#applyPageState(rawState);
    });
  }

  sync(desired: AppNavigationView | undefined, rawState: unknown): void {
    this.#runNavigationSync(desired, rawState);
  }

  #waitForPageStateChange(steps: number): Promise<void> {
    return new Promise((resolve) => {
      this.#pending.stateChange = resolve;
      globalThis.history.go(-steps);
    });
  }

  #resetHistoryTo(target: AppPageState, currentDepth: number): Promise<void> {
    if (currentDepth === 0) {
      return goto('', { replace: true, shallow: true, state: target });
    }

    return new Promise((resolve) => {
      this.#pending.reset = { resolve, target };
      globalThis.history.go(-currentDepth);
    });
  }

  async #executeHistoryAction(
    action: Readonly<Exclude<HistoryAction, { readonly type: 'none' }>>,
    current: Readonly<AppPageState> | undefined,
  ): Promise<void> {
    switch (action.type) {
      case 'push': {
        await goto('', { shallow: true, state: action.state });
        return;
      }
      case 'replace': {
        await goto('', { replace: true, shallow: true, state: action.state });
        return;
      }
      case 'back': {
        await this.#waitForPageStateChange(action.steps);
        return;
      }
      case 'reset': {
        await this.#resetHistoryTo(action.state, current?.depth ?? 0);
      }
    }
  }

  #finishNavigationSync(): void {
    this.#navigationBusy = false;

    if (!this.#needsSync) {
      return;
    }

    this.#needsSync = false;
    this.#runNavigationSync(this.#getDesiredView(), page.state);
  }

  #runNavigationAction(
    action: Readonly<Exclude<HistoryAction, { readonly type: 'none' }>>,
    current: Readonly<AppPageState> | undefined,
  ): void {
    this.#navigationBusy = true;

    void (async () => {
      try {
        await this.#executeHistoryAction(action, current);
      } catch {
        this.#needsSync = true;
      } finally {
        this.#finishNavigationSync();
      }
    })();
  }

  #runNavigationSync(desired: AppNavigationView | undefined, rawState: unknown): void {
    if (desired === undefined) {
      return;
    }

    if (this.#pending.reset !== undefined || this.#navigationBusy) {
      this.#needsSync = true;
      return;
    }

    const current = parseAppPageState(rawState);
    const action = planHistoryTransition(current, desired);

    if (action.type === 'none') {
      return;
    }

    this.#runNavigationAction(action, current);
  }

  #handlePendingReset(rawState: unknown): boolean {
    const { reset } = this.#pending;

    if (reset === undefined) {
      return false;
    }

    const parsed = parseAppPageState(rawState);

    if (parsed !== undefined && parsed.depth !== 0) {
      return true;
    }

    delete this.#pending.reset;

    void goto('', { replace: true, shallow: true, state: reset.target })
      .catch(() => false)
      .finally(() => {
        reset.resolve();
      });

    return true;
  }

  #applyPageState(rawState: unknown): void {
    const parsed = parseAppPageState(rawState);

    if (parsed === undefined) {
      return;
    }

    const desired = this.#getDesiredView();

    if (
      desired !== undefined &&
      navigationViewsEqual(navigationViewFromPageState(parsed), desired)
    ) {
      return;
    }

    this.#flow.restoreNavigation(parsed);
  }
}

const createAppHistory = (
  flow: Readonly<AuthFlow>,
  getDesiredView: () => AppNavigationView | undefined,
): AppHistory => new AppHistoryController(flow, getDesiredView);

export { createAppHistory };
