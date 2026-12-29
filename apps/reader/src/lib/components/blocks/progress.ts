import { clamp } from 'lodash-es';

const PERCENT_MAX = 100;

export const progressPercent = (progress: number | undefined): number => {
  const fraction = clamp(progress ?? 0, 0, 1);

  return Math.round(fraction * PERCENT_MAX);
};
