import { invoke } from '@tauri-apps/api/core';
import { toAuthCallError } from '../auth/errors';
import type {
  LocalStatePlatform,
  PreferenceValue,
  ReaderPreferences,
} from './local-state-platform';
import { parsePreferences } from './tauri-local-state-codec';

const getPreferences = async (): Promise<ReaderPreferences> => {
  try {
    return parsePreferences(await invoke<unknown>('preferences_get'));
  } catch (error) {
    throw toAuthCallError(error);
  }
};

const setPreference = async (key: string, value: PreferenceValue): Promise<void> => {
  try {
    await invoke<unknown>('preferences_set_preference', { key, value });
  } catch (error) {
    throw toAuthCallError(error);
  }
};

const createTauriLocalState = (): LocalStatePlatform => ({
  getPreferences,
  setPreference,
});

export { createTauriLocalState };
