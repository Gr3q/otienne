import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import Spinner from '../spinner.svelte';

test('Spinner renders hidden reduced-motion-aware activity', () => {
  const { container } = render(Spinner);

  const spinner = container.querySelector('.spinner');
  expect(spinner).toHaveAttribute('aria-hidden', 'true');
  expect(spinner).toHaveClass('animate-spin', 'motion-reduce:animate-none');
  expect(screen.queryByRole('img')).not.toBeInTheDocument();
});
