import i18next from 'i18next';
import { get } from 'svelte/store';
import { expect, test } from 'vitest';
import { i18n } from '../index';

// @ts-expect-error -- unknown translation keys must fail type checking
const unknownKey = (): string => get(i18n).t('missing.key');

// @ts-expect-error -- interpolation variables are required by the type
const missingVariables = (): string => get(i18n).t('article.openSource');

const EXPECTED_NOTIFICATIONS = 2;

test('English is the initial language and fallback', () => {
  const instance = get(i18n);

  expect(instance.language).toBe('en');
  expect(instance.options.fallbackLng).toEqual(['en']);
  expect(instance.t('nav.feed')).toBe('Feed');
});

test('interpolation inserts values without HTML escaping', () => {
  const value = get(i18n).t('article.openSource', { source: "Ben's <Feed>" });

  expect(value).toBe("Open source view: Ben's <Feed>");
});

test('typed translations reject unknown keys and missing variables', () => {
  expect(unknownKey).toBeTypeOf('function');
  expect(missingVariables).toBeTypeOf('function');
});

test('the i18n store notifies when language changes', () => {
  let notifications = 0;

  const unsubscribe = i18n.subscribe(() => {
    notifications += 1;
  });

  i18next.emit('languageChanged', 'en');
  unsubscribe();

  expect(notifications).toBe(EXPECTED_NOTIFICATIONS);
});
