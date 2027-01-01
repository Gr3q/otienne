// oxlint-disable typescript/prefer-readonly-parameter-types -- Touch lists are mutable platform objects.

const NO_INPUT_ID = -1;
const PULL_AXIS_RATIO = 1.5;
const PULL_HOLD_PX = 56;
const PULL_INDICATOR_HEIGHT_PX = 48;
const PULL_MAX_PX = 112;
const PULL_SLOP_PX = 8;
const PULL_THRESHOLD_PX = 64;

interface PullTouch {
  readonly clientX: number;
  readonly clientY: number;
  readonly identifier: number;
}

const findTouch = (touches: TouchList, identifier: number): PullTouch | undefined => {
  for (let index = 0; index < touches.length; index += 1) {
    const touch = touches.item(index);

    if (touch?.identifier === identifier) {
      return touch;
    }
  }

  return undefined;
};

const isHorizontalDrag = (dx: number, dy: number): boolean => Math.abs(dx) * PULL_AXIS_RATIO >= dy;

const pullDistanceFor = (dy: number): number =>
  PULL_MAX_PX * (1 - Math.exp(-Math.max(0, dy - PULL_SLOP_PX) / PULL_MAX_PX));

export {
  findTouch,
  isHorizontalDrag,
  NO_INPUT_ID,
  PULL_HOLD_PX,
  PULL_INDICATOR_HEIGHT_PX,
  PULL_SLOP_PX,
  PULL_THRESHOLD_PX,
  pullDistanceFor,
};

export type { PullTouch };
