import { StyleSheet } from "react-native";

import { Text } from "@/components/ui/base/text";
import { View } from "@/components/ui/base/view";
import { tile } from "@/theme/shape";
import { withAlpha } from "@/theme/color";
import { space } from "@/theme/space";
import { face, scale } from "@/theme/type";
import { usePalette } from "@/theme/use-palette";

type Props = {
  count: number;
  noun: string;
  done: number;
  total: number;
};

/** What needs you today and how much of the day is done, on the brand fill (`--t-accent-solid`). */
export function FocusCard({ count, noun, done, total }: Props) {
  const palette = usePalette();
  const share = total > 0 ? (done / total) * 100 : 0;
  const quiet = withAlpha(palette.onAccent, 0.75);

  return (
    <View
      accessible
      accessibilityLabel={`${count} ${noun}. ${done} of ${total} done today.`}
      style={[styles.card, { backgroundColor: palette.accent }]}
    >
      <Text style={[styles.headline, { color: palette.onAccent }]}>
        <Text style={[styles.count, { color: palette.onAccent }]}>{count}</Text> {noun}
      </Text>
      <View style={styles.progress}>
        <View style={[styles.track, { backgroundColor: withAlpha(palette.onAccent, 0.25) }]}>
          <View style={[styles.fill, { width: `${share}%`, backgroundColor: palette.onAccent }]} />
        </View>
        <Text variant="caption" style={[styles.reading, { color: quiet }]}>
          {done} of {total} done today
        </Text>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  card: { gap: space[2], padding: space[5], ...tile },
  headline: { ...scale.xl, ...face("medium") },
  count: { ...scale.xxxxl, ...face("bold"), fontVariant: ["tabular-nums"] },
  progress: { gap: space[2], paddingTop: space[3] },
  track: { height: space[1], borderRadius: space[0.5], overflow: "hidden" },
  fill: { height: "100%", borderRadius: space[0.5] },
  reading: { fontVariant: ["tabular-nums"] },
});
