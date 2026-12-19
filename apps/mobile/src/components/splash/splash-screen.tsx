import { useEffect } from "react";
import { StyleSheet, useWindowDimensions } from "react-native";
import { Text } from "@/components/ui/base/text";
import { View } from "@/components/ui/base/view";
import { BrandMark } from "@/components/brand/mark";
import Animated, {
  Easing,
  useAnimatedStyle,
  useSharedValue,
  withTiming,
} from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { scheduleOnRN } from "react-native-worklets";

import { clamp } from "@/lib/clamp";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

/** The mark's share of the screen width on the 402pt design, kept in range for every device. */
const LOGO_RATIO = 0.24;
const HOLD = 850;
/** `--t-animation-duration-xlong` with an out easing: content leaving. */
const FADE = { duration: 400, easing: Easing.out(Easing.cubic) } as const;

/**
 * The brand splash shown while the fonts finish loading, then faded away. The design places the
 * mark just above the middle and the name in the lower third; both are percentages of the safe
 * area so the composition holds on any size. Surface and ink are the web's `background.primary`
 * and `font.color.primary` in the current scheme.
 */
export function SplashScreen({ onHidden }: { onHidden: () => void }) {
  const { width } = useWindowDimensions();
  const insets = useSafeAreaInsets();
  const palette = usePalette();
  const logo = clamp(width * LOGO_RATIO, 84, 132);
  const opacity = useSharedValue(1);

  useEffect(() => {
    const timer = setTimeout(() => {
      opacity.set(
        withTiming(0, FADE, (finished) => {
          if (finished) scheduleOnRN(onHidden);
        }),
      );
    }, HOLD);
    return () => clearTimeout(timer);
  }, [onHidden, opacity]);

  const fade = useAnimatedStyle(() => ({ opacity: opacity.get() }));

  return (
    <Animated.View
      style={[StyleSheet.absoluteFill, styles.root, { backgroundColor: palette.background }, fade]}
    >
      <View
        style={[
          styles.body,
          { marginTop: insets.top, marginBottom: insets.bottom, marginHorizontal: space[4] },
        ]}
        pointerEvents="none"
      >
        <View style={styles.logo}>
          <BrandMark style={{ width: logo, height: logo }} accessibilityLabel="Slatepencil logo" />
        </View>
        <Text variant="display" numberOfLines={1} style={styles.name}>
          Slatepencil
        </Text>
      </View>
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  root: { overflow: "hidden" },
  // Margins, not padding: absolute children measure from the parent's full box, so only a margin
  // keeps the percentages below inside the safe area and the side gutters.
  body: { flex: 1 },
  // Proportional tops keep the mark around 46% and the name around 73% of the safe height.
  // BrandMark applies its style to the inner svg, so the slot, not the mark, takes the position.
  logo: { position: "absolute", top: "40%", left: 0, right: 0, alignItems: "center" },
  name: { position: "absolute", top: "71%", left: 0, right: 0, textAlign: "center" },
});
