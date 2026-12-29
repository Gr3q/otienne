import { twMerge } from './tw-merge';

type CnInput = Parameters<typeof twMerge>[number];

export const cn = (...inputs: readonly CnInput[]): string => twMerge(...inputs);
