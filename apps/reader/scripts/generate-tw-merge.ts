import { readFileSync, writeFileSync } from 'node:fs';

type TokenRecord = Record<string, unknown>;

const fontTokens = (): string[] => tokenKeys(readRecord(typographyPath, ['font', 'family']));

const formatList = (values: readonly string[]): string =>
  `[${values.map((value) => `'${value}'`).join(', ')}]`;

const isRecord = (value: unknown): value is TokenRecord =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

const layoutPath = '../../../docs/foundations/visual/tokens/layout.tokens.json';
const lightThemePath = '../../../docs/foundations/visual/themes/light.tokens.json';
const radiusTokens = (): string[] => tokenKeys(readRecord(layoutPath, ['radius']));

const readJson = (relativePath: string): TokenRecord => {
  const parsed: unknown = JSON.parse(readFileSync(new URL(relativePath, import.meta.url), 'utf8'));

  return isRecord(parsed) ? parsed : {};
};

const readRecord = (relativePath: string, keys: readonly string[]): TokenRecord => {
  let current: unknown = readJson(relativePath);

  for (const key of keys) {
    if (!isRecord(current)) {
      return {};
    }

    current = current[key];
  }

  return isRecord(current) ? current : {};
};

const shadowTokens = (): string[] => tokenKeys(readRecord(lightThemePath, ['shadow']));

const textTokens = (): string[] =>
  typographyTokens(readRecord(typographyPath, ['typography'])).toSorted();

const tokenKeys = (value: unknown): string[] => {
  if (!isRecord(value)) {
    return [];
  }

  return Object.keys(value)
    .filter((key) => !key.startsWith('$'))
    .toSorted();
};

const typographyPath = '../../../docs/foundations/visual/tokens/typography.tokens.json';

const typographyTokens = (value: unknown, prefix: readonly string[] = []): string[] => {
  if (!isRecord(value)) {
    return [];
  }

  const names: string[] = [];

  for (const [key, child] of Object.entries(value)) {
    if (!key.startsWith('$') && isRecord(child)) {
      if ('$value' in child) {
        names.push([...prefix, key].join('-'));
      } else {
        names.push(...typographyTokens(child, [...prefix, key]));
      }
    }
  }

  return names;
};

writeFileSync(
  new URL('../src/lib/utils/tw-merge.generated.ts', import.meta.url),
  `export const theme = {
  font: ${formatList(fontTokens())},
  radius: ${formatList(radiusTokens())},
  shadow: ${formatList(shadowTokens())},
  text: ${formatList(textTokens())},
};
`,
);
