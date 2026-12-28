import { cx } from 'class-variance-authority';
import twMerge from './tw-merge';

const cn = (base: string, extra?: string, override?: string): string =>
  twMerge(cx(base, extra, override));

export default cn;
