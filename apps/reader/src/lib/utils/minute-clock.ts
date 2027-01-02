const MILLISECONDS_PER_MINUTE = 60_000;

class MinuteTimer {
  timeout: ReturnType<typeof setTimeout> | undefined;

  clear(): void {
    if (this.timeout !== undefined) {
      clearTimeout(this.timeout);
      this.timeout = undefined;
    }
  }
}

const startMinuteClock = (onTick: () => void): (() => void) => {
  const timer = new MinuteTimer();

  const schedule = (): void => {
    timer.clear();

    if (document.visibilityState !== 'visible') {
      return;
    }

    const delay = MILLISECONDS_PER_MINUTE - (Date.now() % MILLISECONDS_PER_MINUTE);

    timer.timeout = setTimeout(() => {
      timer.timeout = undefined;
      onTick();
      schedule();
    }, delay);
  };

  const refresh = (): void => {
    onTick();
    schedule();
  };

  const handleVisibilityChange = (): void => {
    if (document.visibilityState === 'visible') {
      refresh();
    } else {
      timer.clear();
    }
  };

  schedule();
  document.addEventListener('visibilitychange', handleVisibilityChange);
  globalThis.addEventListener('focus', refresh);

  return () => {
    timer.clear();
    document.removeEventListener('visibilitychange', handleVisibilityChange);
    globalThis.removeEventListener('focus', refresh);
  };
};

export { startMinuteClock };
