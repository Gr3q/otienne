import { expect, test } from 'vitest';
import cn from './cn';

test('cn removes replaced standard and token-derived utilities', () => {
  const result = cn(
    'p-4 bg-text-primary text-button font-ui rounded-medium shadow-card',
    'p-2 bg-background-surface text-body-ui font-reading rounded-small shadow-dialog',
  );

  expect(result).not.toContain('p-4');
  expect(result).not.toContain('bg-text-primary');
  expect(result).not.toContain('text-button');
  expect(result).not.toContain('font-ui');
  expect(result).not.toContain('rounded-medium');
  expect(result).not.toContain('shadow-card');
});

test('cn keeps the later standard and token-derived utilities', () => {
  const result = cn(
    'p-4 bg-text-primary text-button font-ui rounded-medium shadow-card',
    'p-2 bg-background-surface text-body-ui font-reading rounded-small shadow-dialog',
  );

  expect(result).toContain('p-2');
  expect(result).toContain('bg-background-surface');
  expect(result).toContain('text-body-ui');
  expect(result).toContain('font-reading');
  expect(result).toContain('rounded-small');
  expect(result).toContain('shadow-dialog');
});
