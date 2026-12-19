import type { ReactElement, Ref } from "react";
import { createAnimatedComponent, type useAnimatedScrollHandler } from "react-native-reanimated";

import {
  FlashList,
  type FlashListProps,
  type FlashListRef,
} from "@/components/ui/lists/flash-list";

type Props<Item> = Omit<FlashListProps<Item>, "onScroll"> & {
  /** A Reanimated scroll handler, so scrolling is followed on the UI thread. */
  onScroll: ReturnType<typeof useAnimatedScrollHandler>;
  ref?: Ref<FlashListRef<Item>>;
};

/** A `FlashList` that takes a Reanimated scroll handler. Reanimated's wrapper loses the row type, so it is put back here. */
export const AnimatedFlashList = createAnimatedComponent(FlashList) as unknown as <Item>(
  props: Props<Item>,
) => ReactElement;
