import { StyleSheet } from "react-native";
import { Pressable } from "@/components/ui/base/pressable";
import { View } from "@/components/ui/base/view";

import type { ChoiceProps } from "@/components/ui/controls/choice-props";
import { Text } from "@/components/ui/base/text";
import { pill } from "@/theme/shape";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

export function SegmentedTabs<Value extends string>({
  label,
  options,
  value,
  onChange,
}: ChoiceProps<Value>) {
  const palette = usePalette();

  return (
    <View
      accessibilityRole="tablist"
      accessibilityLabel={label}
      style={[styles.track, { backgroundColor: palette.tile }]}
    >
      {options.map((option) => {
        const selected = option.value === value;
        return (
          <Pressable
            key={option.value}
            accessibilityRole="tab"
            accessibilityState={{ selected }}
            accessibilityLabel={
              option.count === undefined ? option.label : `${option.label}, ${option.count}`
            }
            onPress={() => onChange(option.value)}
            style={[
              styles.tab,
              selected && { backgroundColor: palette.background, borderColor: palette.border },
            ]}
          >
            <Text
              weight={selected ? "bold" : "medium"}
              tone={selected ? "primary" : "secondary"}
              numberOfLines={1}
            >
              {option.label}
            </Text>
            {option.count === undefined ? null : (
              <Text
                variant="caption"
                weight="bold"
                tone={selected ? "accent" : "tertiary"}
                style={styles.count}
              >
                {option.count}
              </Text>
            )}
          </Pressable>
        );
      })}
    </View>
  );
}

const styles = StyleSheet.create({
  track: { flexDirection: "row", padding: space[1], ...pill },
  tab: {
    flex: 1,
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "center",
    gap: space[1],
    // 44 points tall, the least a finger should be asked to hit.
    paddingVertical: space[3],
    borderWidth: StyleSheet.hairlineWidth,
    borderColor: "transparent",
    ...pill,
  },
  count: { fontVariant: ["tabular-nums"] },
});
