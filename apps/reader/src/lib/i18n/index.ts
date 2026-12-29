import i18next, { changeLanguage as changeI18nextLanguage, init } from 'i18next';
import { readable } from 'svelte/store';
import { en } from './en';

const defaultNS = 'translation';
const supportedLanguages = ['en'] as const;
const resources = { en: { translation: en } } as const;

type SupportedLanguage = (typeof supportedLanguages)[number];

await init({
  defaultNS,
  fallbackLng: 'en',
  interpolation: { escapeValue: false },
  lng: 'en',
  ns: [defaultNS],
  resources,
  supportedLngs: [...supportedLanguages],
});

const i18n = readable(i18next, (set) => {
  const handleLanguageChanged = () => {
    set(i18next);
  };

  i18next.on('languageChanged', handleLanguageChanged);

  return () => {
    i18next.off('languageChanged', handleLanguageChanged);
  };
});

const changeLanguage = async (language: SupportedLanguage): Promise<void> => {
  await changeI18nextLanguage(language);
};

export { changeLanguage, defaultNS, i18n, resources, supportedLanguages };
export type { SupportedLanguage };
