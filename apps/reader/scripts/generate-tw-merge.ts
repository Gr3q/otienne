import { readFileSync, writeFileSync } from 'node:fs';

type TokenRecord = Record<string, unknown>;

const fontTokens = (): string[] => tokenKeys(readRecord(typographyPath, ['font', 'family'])),
  formatList = (values: readonly string[]): string =>
    `[${values.map((value) => `'${value}'`).join(', ')}]`,
  isRecord = (value: unknown): value is TokenRecord =>
    typeof value === 'object' && value !== null && !Array.isArray(value),
  layoutPath = '../../../docs/foundations/visual/tokens/layout.tokens.json',
  lightThemePath = '../../../docs/foundations/visual/themes/light.tokens.json',
  radiusTokens = (): string[] => tokenKeys(readRecord(layoutPath, ['radius'])),
  readJson = (relativePath: string): TokenRecord => {
    const parsed: unknown = JSON.parse(
      readFileSync(new URL(relativePath, import.meta.url), 'utf8'),
    );
    return isRecord(parsed) ? parsed : {};
  },
  readRecord = (relativePath: string, keys: readonly string[]): TokenRecord => {
    let current: unknown = readJson(relativePath);
    for (const key of keys) {
      if (!isRecord(current)) {
        return {};
      }
      current = current[key];
    }
    return isRecord(current) ? current : {};
  },
  shadowTokens = (): string[] => tokenKeys(readRecord(lightThemePath, ['shadow'])),
  textTokens = (): string[] =>
    typographyTokens(readRecord(typographyPath, ['typography'])).toSorted(),
  tokenKeys = (value: unknown): string[] => {
    if (!isRecord(value)) {
      return [];
    }
    return Object.keys(value)
      .filter((key) => !key.startsWith('$'))
      .toSorted();
  },
  typographyPath = '../../../docs/foundations/visual/tokens/typography.tokens.json',
  typographyTokens = (value: unknown, prefix: readonly string[] = []): string[] => {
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
  `const theme = {
  font: ${formatList(fontTokens())},
  radius: ${formatList(radiusTokens())},
  shadow: ${formatList(shadowTokens())},
  text: ${formatList(textTokens())},
};

export default theme;
`,
);
