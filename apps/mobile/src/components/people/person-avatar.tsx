import BoringAvatar from "boring-avatars";
import { StyleSheet } from "react-native";
import { View } from "@/components/ui/base/view";
import { usePalette } from "@/theme/use-palette";

export function PersonAvatar({ name, size = 48 }: { name: string; size?: number }) {
  const palette = usePalette();
  return (
    <View
      accessibilityElementsHidden
      importantForAccessibility="no-hide-descendants"
      style={[
        styles.avatar,
        { width: size, height: size, borderRadius: size / 2, borderCurve: "continuous" },
      ]}
    >
      <BoringAvatar
        name={name}
        variant="beam"
        size={size}
        colors={[
          palette.accent,
          palette.tags.pink.text,
          palette.tags.green.text,
          palette.tags.amber.text,
          palette.tags.red.text,
        ]}
      />
    </View>
  );
}

const styles = StyleSheet.create({ avatar: { overflow: "hidden" } });
