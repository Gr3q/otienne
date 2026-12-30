import type { AppPageState } from './lib/navigation/state';

declare global {
  namespace App {
    // oxlint-disable-next-line typescript/no-empty-interface -- SvelteKit requires App.PageState to be an interface for module augmentation.
    interface PageState extends AppPageState {}
  }
}

export {};
