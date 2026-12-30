import { readFileSync, writeFileSync } from 'node:fs';
import { defineConfig, parse } from '@terrazzo/parser';

const resolverPath = '../../../docs/foundations/visual/tokens/tokens.resolver.json';
const resolverUrl = new URL(resolverPath, import.meta.url);

const config = defineConfig({ tokens: [resolverPath] }, { cwd: new URL('.', import.meta.url) });

const { tokens } = await parse(
  [{ filename: resolverUrl, src: readFileSync(resolverUrl, 'utf8') }],
  {
    config,
    skipLint: true,
  },
);

const formatList = (values: readonly string[]): string =>
  `[${values.map((value) => `'${value}'`).join(', ')}]`;

const tokenSuffixes = (prefix: string): string[] =>
  Object.keys(tokens)
    .filter((id) => id.startsWith(prefix))
    .map((id) => id.slice(prefix.length))
    .toSorted();

const textTokens = (): string[] =>
  tokenSuffixes('typography.')
    .map((id) => id.replaceAll('.', '-'))
    .toSorted();

writeFileSync(
  new URL('../src/lib/utils/tw-merge.generated.ts', import.meta.url),
  `export const theme = {
  font: ${formatList(tokenSuffixes('font.family.'))},
  radius: ${formatList(tokenSuffixes('radius.'))},
  shadow: ${formatList(tokenSuffixes('shadow.'))},
  text: ${formatList(textTokens())},
};
`,
);
