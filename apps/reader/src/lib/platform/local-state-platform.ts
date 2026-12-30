type PreferenceValue =
  | string
  | number
  | boolean
  | null
  | readonly PreferenceValue[]
  | { readonly [key: string]: PreferenceValue };

interface ReaderPreferences {
  readonly values: Readonly<Record<string, PreferenceValue>>;
}

interface LocalStatePlatform {
  getPreferences: () => Promise<ReaderPreferences>;
  setPreference: (key: string, value: PreferenceValue) => Promise<void>;
}

export type { LocalStatePlatform, PreferenceValue, ReaderPreferences };
