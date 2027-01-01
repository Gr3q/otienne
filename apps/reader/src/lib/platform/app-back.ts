import { onBackButtonPress } from '@tauri-apps/api/app';

const listenForBackButton = async (handler: () => void): Promise<(() => void) | undefined> => {
  try {
    const listener = await onBackButtonPress(() => {
      handler();
    });

    return () => {
      void listener.unregister();
    };
  } catch {
    return undefined;
  }
};

export { listenForBackButton };
