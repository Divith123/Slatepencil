import { StyleSheet } from "react-native";

import { ProgressBar } from "@/components/ui/display/progress-bar";
import { Text } from "@/components/ui/base/text";
import { View } from "@/components/ui/base/view";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

type Measure = {
  label: string;
  percent: number;
  reading: string;
};

type Props = {
  measures: readonly Measure[];
};

export function GlanceCard({ measures }: Props) {
  const palette = usePalette();

  return (
    <View style={[styles.row, { borderColor: palette.border }]}>
      {measures.map((measure) => (
        <View
          key={measure.label}
          accessible
          accessibilityLabel={`${measure.label}: ${Math.round(measure.percent)} percent. ${measure.reading}.`}
          style={styles.measure}
        >
          <Text variant="caption" tone="secondary">
            {measure.label}
          </Text>
          <Text variant="metric">{Math.round(measure.percent)}%</Text>
          <ProgressBar percent={measure.percent} label={measure.label} />
          <Text variant="caption" tone="tertiary" numberOfLines={1}>
            {measure.reading}
          </Text>
        </View>
      ))}
    </View>
  );
}

const styles = StyleSheet.create({
  row: {
    flexDirection: "row",
    gap: space[6],
    paddingVertical: space[4],
    borderTopWidth: StyleSheet.hairlineWidth,
    borderBottomWidth: StyleSheet.hairlineWidth,
  },
  measure: { flex: 1, gap: space[1.5] },
});
