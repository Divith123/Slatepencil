import { useState } from "react";
import { StyleSheet } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";

import { Button } from "@/components/ui/controls/button";
import { Text } from "@/components/ui/base/text";
import { TextInput } from "@/components/ui/controls/text-input";
import { View } from "@/components/ui/base/view";
import { useSession } from "@/session/session";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

/** Signs in with the account the web uses. The session cookie goes to the OS key store. */
export function SignIn() {
  const { signIn } = useSession();
  const palette = usePalette();
  const insets = useSafeAreaInsets();
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [problem, setProblem] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const submit = async () => {
    setBusy(true);
    setProblem(await signIn(email, password));
    setBusy(false);
  };

  const field = [styles.field, { backgroundColor: palette.tile, color: palette.ink }];
  return (
    <View
      style={[
        styles.screen,
        { backgroundColor: palette.background, paddingTop: insets.top + space[6] },
      ]}
    >
      <Text variant="title" accessibilityRole="header">
        Sign in to Slatepencil
      </Text>
      <TextInput
        accessibilityLabel="Email"
        autoCapitalize="none"
        autoComplete="email"
        keyboardType="email-address"
        onChangeText={setEmail}
        placeholder="Email"
        placeholderTextColor={palette.inkTertiary}
        style={field}
        textContentType="username"
        value={email}
      />
      <TextInput
        accessibilityLabel="Password"
        autoComplete="current-password"
        onChangeText={setPassword}
        placeholder="Password"
        placeholderTextColor={palette.inkTertiary}
        secureTextEntry
        style={field}
        textContentType="password"
        value={password}
      />
      {problem ? (
        <Text tone="secondary" accessibilityRole="alert">
          {problem}
        </Text>
      ) : null}
      <Button label={busy ? "Signing in…" : "Sign in"} onPress={() => void submit()} />
    </View>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, gap: space[3], paddingHorizontal: space[4] },
  field: { minHeight: 48, borderRadius: 12, paddingHorizontal: space[3] },
});
