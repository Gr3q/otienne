import { int, literal, object, optional } from 'zod';

type AppOverlay = 'account-menu' | 'sign-out' | 'remove-account';

interface AppPageState {
  readonly depth: number;
  readonly overlay?: AppOverlay;
}

const appPageStateSchema = object({
  depth: int().nonnegative().optional(),
  overlay: optional(literal(['account-menu', 'sign-out', 'remove-account'])),
}).readonly();

const parseAppPageState = (value: unknown): AppPageState | undefined => {
  const result = appPageStateSchema.safeParse(value);

  if (!result.success) {
    return undefined;
  }

  return {
    depth: result.data.depth ?? 0,
    ...(result.data.overlay === undefined ? {} : { overlay: result.data.overlay }),
  };
};

const pageStateDepth = (value: unknown): number => parseAppPageState(value)?.depth ?? 0;

const pageStateOverlay = (value: unknown): AppOverlay | undefined =>
  parseAppPageState(value)?.overlay;

export { pageStateDepth, pageStateOverlay, parseAppPageState };
export type { AppOverlay, AppPageState };
