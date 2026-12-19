import { usePathname, useRouter } from "expo-router";
import { Platform, StyleSheet } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";

import { Pressable } from "@/components/ui/base/pressable";
import { Text } from "@/components/ui/base/text";
import { View } from "@/components/ui/base/view";
import { filledIcons, Icon, icons } from "@/icons";
import type { Tab } from "@/navigation/tabs";
import { pill } from "@/theme/shape";
import { space } from "@/theme/space";
import { scale } from "@/theme/type";
import { usePalette } from "@/theme/use-palette";

const ANDROID = Platform.OS === "android";

/**
 * Content height without the home indicator's inset. iOS: the system tab bar, 49pt. Android: the
 * Material 3 navigation bar, 80dp, with a 64 x 32dp indicator behind the open icon.
 */
const CONTENT = ANDROID ? 80 : 49;
const ICON = 24;
const INDICATOR = { width: 64, height: 32 };

type Props = { tabs: readonly Tab[] };

export function TabBar({ tabs }: Props) {
  const palette = usePalette();
  const insets = useSafeAreaInsets();
  const { navigate } = useRouter();
  const pathname = usePathname();

  return (
    <View
      accessibilityRole="tablist"
      style={[
        styles.bar,
        {
          backgroundColor: palette.background,
          borderTopColor: palette.border,
          paddingBottom: insets.bottom,
        },
      ]}
    >
      {tabs.map((tab) => {
        const selected = tab.href === pathname;
        const color = selected ? palette.accent : palette.inkSecondary;
        return (
          <Pressable
            key={tab.key}
            accessibilityRole="tab"
            accessibilityState={{ selected }}
            accessibilityLabel={tab.label}
            onPress={() => navigate(tab.href)}
            style={styles.item}
          >
            <View
              style={[
                styles.indicator,
                ANDROID && selected && { backgroundColor: palette.accentSoft },
              ]}
            >
              <Icon icon={(selected ? filledIcons : icons)[tab.icon]} size={ICON} color={color} />
            </View>
            <Text
              numberOfLines={1}
              weight={selected ? "bold" : "medium"}
              style={[styles.label, { color }]}
            >
              {tab.label}
            </Text>
          </Pressable>
        );
      })}
    </View>
  );
}

const styles = StyleSheet.create({
  bar: { flexDirection: "row", borderTopWidth: StyleSheet.hairlineWidth },
  item: {
    flex: 1,
    height: CONTENT,
    alignItems: "center",
    justifyContent: "center",
    gap: ANDROID ? space[1] : space[0.5],
  },
  indicator: {
    width: ANDROID ? INDICATOR.width : undefined,
    height: ANDROID ? INDICATOR.height : ICON,
    alignItems: "center",
    justifyContent: "center",
    ...pill,
  },
  label: { ...scale.sm, textAlign: "center" },
});
