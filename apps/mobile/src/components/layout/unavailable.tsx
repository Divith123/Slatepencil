import { StyleSheet } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";

import { Text } from "@/components/ui/base/text";
import { View } from "@/components/ui/base/view";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

type Props = { title: string };

/** What a tab shows until its screen is built. */
export function Unavailable({ title }: Props) {
  const palette = usePalette();
  const insets = useSafeAreaInsets();

  return (
    <View style={[styles.screen, { backgroundColor: palette.background, paddingTop: insets.top }]}>
      <Text variant="title" accessibilityRole="header">
        {title}
      </Text>
      <Text tone="secondary">This screen is not available yet.</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, gap: space[2], paddingHorizontal: space[4], paddingBottom: space[6] },
});
