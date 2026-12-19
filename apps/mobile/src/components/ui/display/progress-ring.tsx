import { useEffect, type ReactNode } from "react";
import { StyleSheet } from "react-native";
import {
  createAnimatedComponent,
  Easing,
  ReduceMotion,
  useAnimatedProps,
  useSharedValue,
  withTiming,
} from "react-native-reanimated";
import Svg, { Circle } from "react-native-svg";

import { View } from "@/components/ui/base/view";
import { usePalette } from "@/theme/use-palette";

const AnimatedCircle = createAnimatedComponent(Circle);

type Props = {
  percent: number;
  label: string;
  size?: number;
  /** What sits in the middle of the ring, such as the percentage. */
  children?: ReactNode;
};

const STROKE = 6;
/** `--t-animation-duration-xxlong`, with an out easing: something arriving. */
const DRAW = { duration: 600, easing: Easing.out(Easing.cubic), reduceMotion: ReduceMotion.System };

/** A circular progress mark that draws itself in. The share is state; the arc is derived from it. */
export function ProgressRing({ percent, label, size = 56, children }: Props) {
  const palette = usePalette();
  const radius = (size - STROKE) / 2;
  const circumference = 2 * Math.PI * radius;
  const share = useSharedValue(0);

  useEffect(() => {
    share.set(withTiming(Math.min(Math.max(percent, 0), 100) / 100, DRAW));
  }, [percent, share]);

  const arc = useAnimatedProps(() => ({ strokeDashoffset: circumference * (1 - share.get()) }));

  return (
    <View
      accessible
      accessibilityRole="progressbar"
      accessibilityLabel={label}
      accessibilityValue={{ min: 0, max: 100, now: Math.round(percent) }}
      style={{ width: size, height: size }}
    >
      <Svg width={size} height={size} style={styles.rotated}>
        <Circle
          cx={size / 2}
          cy={size / 2}
          r={radius}
          stroke={palette.border}
          strokeWidth={STROKE}
          fill="none"
        />
        <AnimatedCircle
          cx={size / 2}
          cy={size / 2}
          r={radius}
          stroke={palette.accent}
          strokeWidth={STROKE}
          strokeLinecap="round"
          strokeDasharray={circumference}
          fill="none"
          animatedProps={arc}
        />
      </Svg>
      <View style={styles.center}>{children}</View>
    </View>
  );
}

const styles = StyleSheet.create({
  rotated: { transform: [{ rotate: "-90deg" }] },
  center: { ...StyleSheet.absoluteFill, alignItems: "center", justifyContent: "center" },
});
