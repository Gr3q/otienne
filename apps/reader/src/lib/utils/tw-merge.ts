import { extendTailwindMerge } from 'tailwind-merge';
import theme from './tw-merge.generated';

const twMerge = extendTailwindMerge({
  extend: {
    theme: {
      font: [...theme.font],
      radius: [...theme.radius],
      shadow: [...theme.shadow],
      text: [...theme.text],
    },
  },
});

export default twMerge;
