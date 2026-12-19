import { StyleSheet } from "react-native";
import { View } from "@/components/ui/base/view";

import { Text } from "@/components/ui/base/text";
import { pill } from "@/theme/shape";
import type { TagColor } from "@/theme/palette";
import { usePalette } from "@/theme/use-palette";

export function Tag({ color, children }: { color: TagColor; children: string }) {
  const tone = usePalette().tags[color];

  return (
    <View style={[styles.tag, { backgroundColor: tone.background }]}>
      <Text variant="caption" weight="bold" numberOfLines={1} style={{ color: tone.text }}>
        {children}
      </Text>
    </View>
  );
}

const styles = StyleSheet.create({
  tag: { alignSelf: "flex-start", paddingHorizontal: 8, paddingVertical: 4, ...pill },
});
