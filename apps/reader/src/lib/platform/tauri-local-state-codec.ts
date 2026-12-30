import { json, record, string } from 'zod';
import type { ReaderPreferences } from './local-state-platform';

const preferencesSchema = record(string(), json()).readonly();

const parsePreferences = (value: unknown): ReaderPreferences => {
  const values = preferencesSchema.parse(value);

  return { values };
};

export { parsePreferences };
