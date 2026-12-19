import { usePathname, useRouter } from "expo-router";
import { useEffect } from "react";
import { BackHandler, StyleSheet, useWindowDimensions } from "react-native";
import { GestureDetector, GestureHandlerRootView } from "react-native-gesture-handler";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";

import { useDrawerDrag } from "@/components/layout/hooks/use-drawer-drag";
import type { ExpandingPanel } from "@/components/layout/hooks/use-expanding-panel";
import { PersonAvatar } from "@/components/people/person-avatar";
import { Pressable } from "@/components/ui/base/pressable";
import { Text } from "@/components/ui/base/text";
import { View } from "@/components/ui/base/view";
import { filledIcons, Icon, icons } from "@/icons";
import type { Tab } from "@/navigation/tabs";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

/** Material keeps a drawer 56dp short of the far edge so the page stays visible behind it. */
const EDGE_GAP = 56;
const MAX_WIDTH = 320;

type Props = {
  drawer: ExpandingPanel;
  profile: { name: string; role: string };
  tabs: readonly Tab[];
};

/** The menu behind the hamburger. It closes on a tap outside, a drag left, or the back button. */
export function SideDrawer({ drawer, profile, tabs }: Props) {
  const { progress, shown, close } = drawer;
  const palette = usePalette();
  const insets = useSafeAreaInsets();
  const { navigate } = useRouter();
  const pathname = usePathname();
  const { width: screen } = useWindowDimensions();
  const width = Math.min(screen - EDGE_GAP, MAX_WIDTH);
  const drag = useDrawerDrag(drawer, width);

  useEffect(() => {
    if (!shown) return;
    const subscription = BackHandler.addEventListener("hardwareBackPress", () => {
      close();
      return true;
    });
    return () => subscription.remove();
  }, [shown, close]);

  const scrim = useAnimatedStyle(() => ({ opacity: progress.get() }));
  const slide = useAnimatedStyle(() => ({
    transform: [{ translateX: (progress.get() - 1) * width }],
  }));

  if (!shown) return null;

  return (
    <GestureHandlerRootView style={StyleSheet.absoluteFill}>
      <Animated.View style={[StyleSheet.absoluteFill, { backgroundColor: palette.overlay }, scrim]}>
        <Pressable
          accessibilityLabel="Close menu"
          onPress={close}
          style={StyleSheet.absoluteFill}
        />
      </Animated.View>

      <GestureDetector gesture={drag}>
        <Animated.View
          accessibilityViewIsModal
          style={[
            styles.panel,
            {
              width,
              backgroundColor: palette.background,
              paddingTop: insets.top + space[4],
              paddingBottom: insets.bottom + space[4],
            },
            slide,
          ]}
        >
          <View style={styles.profile}>
            <PersonAvatar name={profile.name} size={space[12] + space[2]} />
            <View>
              <Text weight="bold">{profile.name}</Text>
              <Text tone="secondary">{profile.role}</Text>
            </View>
          </View>

          <View style={[styles.rule, { backgroundColor: palette.border }]} />

          {tabs.map((tab) => {
            const selected = tab.href === pathname;
            return (
              <Pressable
                key={tab.key}
                accessibilityRole="button"
                accessibilityState={{ selected }}
                onPress={() => {
                  close();
                  navigate(tab.href);
                }}
                style={({ pressed }) => [styles.item, pressed && styles.pressed]}
              >
                <Icon
                  icon={(selected ? filledIcons : icons)[tab.icon]}
                  size={24}
                  color={selected ? palette.accent : palette.ink}
                />
                <Text weight={selected ? "bold" : "regular"} tone={selected ? "accent" : "primary"}>
                  {tab.label}
                </Text>
              </Pressable>
            );
          })}
        </Animated.View>
      </GestureDetector>
    </GestureHandlerRootView>
  );
}

const styles = StyleSheet.create({
  panel: { position: "absolute", top: 0, bottom: 0, left: 0 },
  pressed: { opacity: 0.6 },
  profile: { gap: space[3], paddingHorizontal: space[5], paddingBottom: space[4] },
  rule: { height: StyleSheet.hairlineWidth, marginHorizontal: space[5], marginBottom: space[2] },
  item: {
    flexDirection: "row",
    alignItems: "center",
    gap: space[4],
    minHeight: space[12],
    paddingHorizontal: space[5],
  },
});
