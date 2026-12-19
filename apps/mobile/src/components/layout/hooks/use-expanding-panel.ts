import { useCallback, useState } from "react";
import { Easing, useSharedValue, withTiming } from "react-native-reanimated";
import { scheduleOnRN } from "react-native-worklets";

export const OPEN = { duration: 380, easing: Easing.out(Easing.cubic) } as const;
/** The web's overlay motion: 0.3 s on the CSS `ease` curve. */
const CLOSE = { duration: 300, easing: Easing.bezier(0.25, 0.1, 0.25, 1) } as const;

/** A drag faster than this (px/s) decides the direction on its own. */
export const FLICK = 500;

export type ExpandingPanel = ReturnType<typeof useExpandingPanel>;

/**
 * The open and closed state of a panel that slides in, such as the side drawer. `progress` runs
 * from 0 (closed) to 1 (open); everything that moves reads from it, so it all stays in step.
 */
export function useExpandingPanel() {
  const progress = useSharedValue(0);
  const [shown, setShown] = useState(false);

  const open = useCallback(
    (onOpened?: () => void) => {
      setShown(true);
      progress.set(
        withTiming(1, OPEN, (finished) => {
          if (finished && onOpened) scheduleOnRN(onOpened);
        }),
      );
    },
    [progress],
  );

  const close = useCallback(() => {
    progress.set(
      withTiming(0, CLOSE, (finished) => {
        if (finished) scheduleOnRN(setShown, false);
      }),
    );
  }, [progress]);

  return { progress, shown, setShown, open, close };
}
