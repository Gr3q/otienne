import { extendTailwindMerge } from 'tailwind-merge';

const twMerge = extendTailwindMerge({
  extend: {
    theme: {
      font: ['reading', 'ui'],
      radius: ['card', 'control', 'dialog', 'medium', 'pill', 'sheet', 'small'],
      shadow: ['card', 'dialog', 'sheet'],
      text: [
        'body-excerpt',
        'body-reader',
        'body-ui',
        'button',
        'label',
        'meta',
        'title-card',
        'title-dialog',
        'title-display',
        'title-reader',
        'title-screen',
        'title-sheet',
        'title-topbar',
      ],
    },
  },
});

export default twMerge;
