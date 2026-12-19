import { StyleSheet } from "react-native";
import { Pressable } from "@/components/ui/base/pressable";
import { View } from "@/components/ui/base/view";

import { Text } from "@/components/ui/base/text";
import { tile } from "@/theme/shape";
import { scale } from "@/theme/type";
import type { TagColor } from "@/theme/palette";
import { usePalette } from "@/theme/use-palette";

type Props = {
  label: string;
  value: string;
  hint?: string;
  tone: TagColor;
  onPress?: () => void;
};

/** A figure that matters, large on a soft colour. */
export function SummaryTile({ label, value, hint, tone, onPress }: Props) {
  const colors = usePalette().tags[tone];
  const content = (
    <>
      <Text variant="body" weight="bold" style={{ color: colors.text }}>
        {label}
      </Text>
      <Text
        weight="bold"
        numberOfLines={1}
        adjustsFontSizeToFit
        minimumFontScale={0.7}
        style={[styles.value, { color: colors.text }]}
      >
        {value}
      </Text>
      {hint ? (
        <Text variant="caption" numberOfLines={1} style={{ color: colors.text }}>
          {hint}
        </Text>
      ) : null}
    </>
  );

  if (!onPress) {
    return <View style={[styles.tile, { backgroundColor: colors.background }]}>{content}</View>;
  }

  return (
    <Pressable
      accessibilityRole="button"
      onPress={onPress}
      style={({ pressed }) => [
        styles.tile,
        { backgroundColor: colors.background },
        pressed && styles.pressed,
      ]}
    >
      {content}
    </Pressable>
  );
}

const styles = StyleSheet.create({
  tile: { flex: 1, gap: 2, padding: 16, ...tile },
  value: scale.xxl,
  pressed: { opacity: 0.7 },
});
