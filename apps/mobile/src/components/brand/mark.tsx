import { Image, type ImageStyle, StyleSheet, type StyleProp } from "react-native";

const MARK = require("../../../assets/images/brand-mark.png");

/** The Slatepencil logo, the pencil cup. It is a picture, so the same one serves both colour schemes. */
export function BrandMark({
  style,
  accessibilityLabel,
}: {
  style?: StyleProp<ImageStyle>;
  accessibilityLabel?: string;
}) {
  return (
    <Image
      source={MARK}
      resizeMode="contain"
      accessible
      accessibilityLabel={accessibilityLabel}
      style={[styles.mark, style]}
    />
  );
}

const styles = StyleSheet.create({ mark: { width: 32, height: 32 } });
