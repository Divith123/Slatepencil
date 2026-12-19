import { TextInput as NativeInput, type TextInputProps } from "react-native";

import { face, metrics } from "@/theme/type";

export function TextInput({ style, ...props }: TextInputProps) {
  const sample = props.secureTextEntry ? props.placeholder : props.value || props.placeholder;
  return <NativeInput {...props} style={[metrics("body"), style, face("regular", sample)]} />;
}
