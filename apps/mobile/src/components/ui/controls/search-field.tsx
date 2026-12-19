import { StyleSheet } from "react-native";
import { TextInput } from "@/components/ui/controls/text-input";
import { View } from "@/components/ui/base/view";

import { Icon, icons } from "@/icons";
import { CONTROL, pill } from "@/theme/shape";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

type Props = {
  label: string;
  value: string;
  onChangeText: (value: string) => void;
};

export function SearchField({ label, value, onChangeText }: Props) {
  const palette = usePalette();

  return (
    <View style={[styles.field, { backgroundColor: palette.tile }]}>
      <Icon icon={icons.search} size={22} color={palette.inkSecondary} />
      <TextInput
        accessibilityLabel={label}
        placeholder={label}
        placeholderTextColor={palette.inkTertiary}
        value={value}
        onChangeText={onChangeText}
        autoCapitalize="none"
        autoCorrect={false}
        returnKeyType="search"
        style={[styles.input, { color: palette.ink }]}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  field: {
    flex: 1,
    flexDirection: "row",
    alignItems: "center",
    gap: space[2],
    minHeight: CONTROL,
    paddingHorizontal: space[4],
    ...pill,
  },
  input: { flex: 1, paddingVertical: space[2] },
});
