import { StyleSheet } from "react-native";
import { Pressable } from "@/components/ui/base/pressable";
import { View } from "@/components/ui/base/view";

import { Text } from "@/components/ui/base/text";
import { Icon, icons } from "@/icons";
import { CONTROL, pill } from "@/theme/shape";
import { usePalette } from "@/theme/use-palette";

type Props = {
  label: string;
  onPress: () => void;
  variant?: "solid" | "light";
  icon?: keyof typeof icons;
};

export function Button({ label, onPress, variant = "solid", icon }: Props) {
  const palette = usePalette();
  const solid = variant === "solid";
  const color = solid ? palette.onAccent : palette.ink;

  return (
    <Pressable
      accessibilityRole="button"
      onPress={onPress}
      style={({ pressed }) => [
        styles.button,
        { backgroundColor: solid ? palette.accent : palette.tile },
        pressed && styles.pressed,
      ]}
    >
      <View style={styles.content}>
        {icon ? <Icon icon={icons[icon]} size={20} color={color} /> : null}
        <Text variant="body" weight="bold" style={{ color }}>
          {label}
        </Text>
      </View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  button: {
    minHeight: CONTROL,
    alignItems: "center",
    justifyContent: "center",
    paddingHorizontal: 24,
    ...pill,
  },
  content: { flexDirection: "row", alignItems: "center", gap: 8 },
  pressed: { opacity: 0.75 },
});
