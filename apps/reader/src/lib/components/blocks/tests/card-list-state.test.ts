import { expect, test } from 'vitest';
import { cardArrivalMode, ESTIMATED_CARD_HEIGHT_PX } from '../card-list-state';

const THREE_CARDS = 3;
const FOUR_CARDS = 4;
const FIVE_CARDS = 5;
const EIGHT_CARDS = 8;

const heightFor = (cards: number): number => ESTIMATED_CARD_HEIGHT_PX * cards;

test('cardArrivalMode returns none without new arrivals', () => {
  expect(cardArrivalMode([], heightFor(FIVE_CARDS))).toBe('none');
});

test('cardArrivalMode slides below a screenful and crossfades at a screenful', () => {
  const screenful = heightFor(FIVE_CARDS);

  expect(cardArrivalMode(['a', 'b', 'c', 'd'], screenful)).toBe('slide');
  expect(cardArrivalMode(['a', 'b', 'c', 'd', 'e'], screenful)).toBe('crossfade');
});

test('cardArrivalMode adapts to different viewport heights', () => {
  expect(cardArrivalMode(['a', 'b', 'c'], heightFor(FOUR_CARDS))).toBe('slide');
  expect(cardArrivalMode(['a', 'b', 'c'], heightFor(THREE_CARDS))).toBe('crossfade');
  expect(cardArrivalMode(['a', 'b', 'c', 'd', 'e', 'f'], heightFor(EIGHT_CARDS))).toBe('slide');

  expect(cardArrivalMode(['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'], heightFor(EIGHT_CARDS))).toBe(
    'crossfade',
  );
});
