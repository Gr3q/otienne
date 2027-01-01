import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import StatusNote from '../status-note.svelte';

test('StatusNote renders plain live status text', () => {
  render(StatusNote, { message: 'Refreshing…' });

  expect(screen.getByRole('status')).toHaveTextContent('Refreshing…');
});
