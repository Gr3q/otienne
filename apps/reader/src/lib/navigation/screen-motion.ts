import { isReaderPath } from './routes';

type ScreenMotion = 'back' | 'crossfade' | 'push';
type ScreenNavigationMotion = ScreenMotion | 'none';
type ScreenNavigationType = 'form' | 'goto' | 'link' | 'popstate';

interface ScreenMotionNavigation {
  readonly type: ScreenNavigationType;
  readonly shallow: boolean;
  readonly fromPath: string | undefined;
  readonly toPath: string | undefined;
  readonly delta: number | undefined;
}

const isReaderTabChange = (fromPath: string | undefined, toPath: string): boolean =>
  fromPath !== undefined && isReaderPath(fromPath) && isReaderPath(toPath);

const defaultScreenMotion = (
  type: ScreenNavigationType,
  delta: number | undefined,
): ScreenNavigationMotion => {
  if (type === 'popstate') {
    return (delta ?? 0) < 0 ? 'back' : 'push';
  }

  return type === 'link' || type === 'form' ? 'push' : 'crossfade';
};

const resolveScreenMotion = (
  navigation: ScreenMotionNavigation,
  requested?: ScreenMotion,
): ScreenNavigationMotion => {
  if (navigation.shallow || navigation.toPath === undefined) {
    return 'none';
  }

  if (navigation.fromPath === navigation.toPath) {
    return 'none';
  }

  if (isReaderTabChange(navigation.fromPath, navigation.toPath)) {
    return 'crossfade';
  }

  if (navigation.type === 'goto' && requested !== undefined) {
    return requested;
  }

  return defaultScreenMotion(navigation.type, navigation.delta);
};

export { resolveScreenMotion };
export type { ScreenMotion, ScreenMotionNavigation, ScreenNavigationMotion };
