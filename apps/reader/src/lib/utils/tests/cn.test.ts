import { expect, test } from 'vitest';
import { cn } from '../cn';

test('cn merges replaced custom theme utilities', () => {
  const result = cn(
    'rounded-medium bg-text-primary font-ui text-button shadow-card',
    'rounded-small bg-background-surface font-reading text-body-ui shadow-dialog',
  );

  expect(result).toContain('rounded-small');
  expect(result).toContain('bg-background-surface');
  expect(result).toContain('font-reading');
  expect(result).toContain('text-body-ui');
  expect(result).toContain('shadow-dialog');
});
