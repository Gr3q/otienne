import twMerge from './tw-merge';

type CnInput = Parameters<typeof twMerge>[number];

const cn = (...inputs: readonly CnInput[]): string => twMerge(...inputs);

export default cn;
