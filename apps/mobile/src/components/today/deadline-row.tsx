import { StyleSheet } from "react-native";

import { Text } from "@/components/ui/base/text";
import { View } from "@/components/ui/base/view";
import { tile } from "@/theme/shape";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

type Props = {
  title: string;
  day: string;
  month: string;
  away: string;
};

export function DeadlineRow({ title, day, month, away }: Props) {
  const palette = usePalette();

  return (
    <View accessible accessibilityLabel={`${title}, ${day} ${month}, ${away}`} style={styles.row}>
      <View style={[styles.date, { borderColor: palette.border }]}>
        <Text weight="bold" style={styles.day}>
          {day}
        </Text>
        <Text variant="caption" tone="secondary">
          {month}
        </Text>
      </View>
      <View style={styles.text}>
        <Text weight="medium">{title}</Text>
        <Text tone="secondary">{away}</Text>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: space[3] },
  date: {
    width: space[12],
    height: space[12],
    alignItems: "center",
    justifyContent: "center",
    borderWidth: StyleSheet.hairlineWidth,
    ...tile,
  },
  day: { fontVariant: ["tabular-nums"] },
  text: { flex: 1, gap: space[0.5] },
});
