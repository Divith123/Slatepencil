import { Gesture } from "react-native-gesture-handler";
import { useSharedValue, withTiming } from "react-native-reanimated";
import { scheduleOnRN } from "react-native-worklets";

import { FLICK, OPEN, type ExpandingPanel } from "@/components/layout/hooks/use-expanding-panel";

// React Compiler reads a capitalised call as a component, so the gesture builder gets a plain name.
const { Pan: createPan } = Gesture;

/**
 * Lets a finger drag a left-edge drawer shut. `width` is how far the drawer travels. A leftward
 * flick closes it alone; otherwise it settles to whichever end it is nearer.
 */
export function useDrawerDrag(drawer: ExpandingPanel, width: number) {
  const { progress, close } = drawer;
  const startedAt = useSharedValue(1);

  return createPan()
    .activeOffsetX([-10, 10])
    .failOffsetY([-10, 10])
    .onBegin(() => {
      "worklet";
      startedAt.set(progress.get());
    })
    .onUpdate((event) => {
      "worklet";
      progress.set(Math.min(Math.max(startedAt.get() + event.translationX / width, 0), 1));
    })
    .onEnd((event) => {
      "worklet";
      if (
        event.velocityX < -FLICK ||
        (Math.abs(event.velocityX) <= FLICK && progress.get() < 0.5)
      ) {
        scheduleOnRN(close);
      } else {
        progress.set(withTiming(1, OPEN));
      }
    });
}
