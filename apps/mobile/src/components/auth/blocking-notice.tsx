import { StyleSheet } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";

import { Button } from "@/components/ui/controls/button";
import { Text } from "@/components/ui/base/text";
import { View } from "@/components/ui/base/view";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

/** A screen that stops the app: used when secure storage is missing, and when no institution is found. */
export function BlockingNotice({
  title,
  body,
  action,
}: {
  title: string;
  body: string;
  action?: { label: string; onPress: () => void };
}) {
  const palette = usePalette();
  const insets = useSafeAreaInsets();
  return (
    <View
      style={[
        styles.screen,
        { backgroundColor: palette.background, paddingTop: insets.top + space[6] },
      ]}
    >
      <Text variant="title" accessibilityRole="header">
        {title}
      </Text>
      <Text tone="secondary">{body}</Text>
      {action ? <Button label={action.label} onPress={action.onPress} variant="light" /> : null}
    </View>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, gap: space[3], paddingHorizontal: space[4] },
});
