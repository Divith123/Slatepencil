import { FlashList } from "@/components/ui/lists/flash-list";
import { StyleSheet } from "react-native";
import { Pressable } from "@/components/ui/base/pressable";
import { View } from "@/components/ui/base/view";

import type { ChoiceProps } from "@/components/ui/controls/choice-props";
import { Text } from "@/components/ui/base/text";
import { pill } from "@/theme/shape";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

/** A chip's height: `--t-spacing-10`, a 20-point line with 10 above and below it. */
const CHIP_HEIGHT = space[10];

function Gap() {
  return <View style={styles.gap} />;
}

export function FilterChips<Value extends string>({
  label,
  options,
  value,
  onChange,
}: ChoiceProps<Value>) {
  const palette = usePalette();

  return (
    <FlashList
      horizontal
      accessibilityLabel={label}
      data={options}
      extraData={value}
      keyExtractor={(option) => option.value}
      showsHorizontalScrollIndicator={false}
      ItemSeparatorComponent={Gap}
      contentContainerStyle={styles.row}
      style={styles.scroll}
      renderItem={({ item: option }) => {
        const selected = option.value === value;
        return (
          <Pressable
            accessibilityRole="button"
            accessibilityState={{ selected }}
            onPress={() => onChange(option.value)}
            style={[styles.chip, { backgroundColor: selected ? palette.accent : palette.tile }]}
          >
            <Text
              variant="body"
              weight="bold"
              style={{ color: selected ? palette.onAccent : palette.inkSecondary }}
            >
              {option.label}
            </Text>
          </Pressable>
        );
      }}
    />
  );
}

const styles = StyleSheet.create({
  // Lets the chips run to the screen edge while the page keeps its padding.
  scroll: { height: CHIP_HEIGHT, flexGrow: 0, marginHorizontal: -space[4] },
  row: { paddingHorizontal: space[4] },
  gap: { width: space[2] },
  chip: { height: CHIP_HEIGHT, justifyContent: "center", paddingHorizontal: space[4], ...pill },
});
