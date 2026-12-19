import { StyleSheet } from "react-native";
import { View } from "@/components/ui/base/view";

import { pill } from "@/theme/shape";
import { usePalette } from "@/theme/use-palette";

export function ProgressBar({ percent, label }: { percent: number; label: string }) {
  const palette = usePalette();

  return (
    <View
      accessibilityRole="progressbar"
      accessibilityLabel={label}
      accessibilityValue={{ min: 0, max: 100, now: Math.round(percent) }}
      style={[styles.track, { backgroundColor: palette.border }]}
    >
      <View style={[styles.bar, { width: `${percent}%`, backgroundColor: palette.accent }]} />
    </View>
  );
}

const styles = StyleSheet.create({
  track: { height: 8, overflow: "hidden", ...pill },
  bar: { height: "100%", ...pill },
});
