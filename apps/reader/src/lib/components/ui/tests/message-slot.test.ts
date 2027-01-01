import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';
import MessageSlot from '../message-slot.svelte';

test('MessageSlot keeps the helper and error in one grid cell and replaces helper visually', () => {
  render(MessageSlot, {
    error: 'Enter a valid address.',
    errorId: 'field-error',
    helper: 'The address you use to open your reader.',
    helperId: 'field-helper',
  });

  const helper = screen.getByText('The address you use to open your reader.');
  const error = screen.getByRole('alert');
  const slot = helper.parentElement;

  expect(slot).toHaveClass('grid');
  expect(slot).toContainElement(error);
  expect(helper).toHaveClass('col-start-1', 'row-start-1', 'invisible');
  expect(helper).toHaveAttribute('aria-hidden', 'true');
  expect(error).toHaveTextContent('Enter a valid address.');
});

test('MessageSlot can reserve a message line before an error appears', () => {
  const { container } = render(MessageSlot, { reserve: true });

  expect(container.firstElementChild).toHaveClass('min-h-4');
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
});
