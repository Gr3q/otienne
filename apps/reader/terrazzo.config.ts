import { defineConfig } from '@terrazzo/cli';
import css from '@terrazzo/plugin-css';
import tailwind from '@terrazzo/plugin-tailwind';

export default defineConfig({
  outDir: './src/lib/styles/',
  plugins: [
    css({
      permutations: [
        { input: { theme: 'light' }, prepare: (contents) => contents },
        { input: { theme: 'dark' }, prepare: (contents) => contents },
      ],
      skipBuild: true,
      subValueVariableName: (variableName, subValueName) => `${variableName}--${subValueName}`,
      variableName: (token: Readonly<{ id: string }>) => {
        if (token.id.startsWith('font.family.')) {
          return `--font-${token.id.slice('font.family.'.length)}`;
        }

        if (token.id.startsWith('typography.')) {
          return `--text-${token.id.slice('typography.'.length)}`;
        }

        return `--${token.id.replaceAll('.', '-')}`;
      },
    }),
    tailwind({
      filename: 'tokens.generated.css',
      template: 'theme.template.css',
      theme: {
        color: ['color.**'],
        focus: ['focus.**'],
        font: ['font.family.**'],
        motion: ['motion.**'],
        radius: ['radius.**'],
        shadow: ['shadow.**'],
        size: ['size.**'],
        text: ['typography.**'],
      },
    }),
  ],
  tokens: ['../../docs/foundations/visual/tokens/tokens.resolver.json'],
});
