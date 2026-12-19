import { useEffect, useState } from "react";
import { StyleSheet } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";

import { Button } from "@/components/ui/controls/button";
import { Text } from "@/components/ui/base/text";
import { View } from "@/components/ui/base/view";
import { STATE_COPY, type CapabilityState } from "@/native/lifecycle";
import { locationState } from "@/native/location";
import { lastSyncedAt, observeOperations, type OperationView } from "@/data";
import { formatDay, formatTime, toIso } from "@/lib/format";
import { useSession } from "@/session/session";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

/** Who is signed in, what is still waiting to be sent, and when the device last heard from the server. */
export default function Me() {
  const session = useSession();
  const palette = usePalette();
  const insets = useSafeAreaInsets();
  const [pending, setPending] = useState<OperationView[]>([]);
  const [synced, setSynced] = useState<number | null>(null);
  const [location, setLocation] = useState<CapabilityState | null>(null);

  useEffect(() => observeOperations(setPending), []);
  useEffect(() => {
    void locationState()
      .then(setLocation)
      .catch(() => setLocation(null));
  }, []);
  useEffect(() => {
    void lastSyncedAt()
      .then(setSynced)
      .catch(() => setSynced(null));
  }, [session.lastResult]);

  if (session.state.status !== "ready") return null;
  const { person, institution } = session.state;
  const waiting = pending.filter(
    (op) => op.state === "queued" || op.state === "transmitting" || op.state === "draft",
  );
  const unsure = pending.filter((op) => op.state === "uncertain");
  const stopped = pending.filter((op) => op.state === "rejected" || op.state === "conflict");
  const when =
    synced === null
      ? "Not yet"
      : `${formatDay(toIso(new Date(synced)))}, ${formatTime(new Date(synced))}`;

  return (
    <View
      style={[
        styles.screen,
        { backgroundColor: palette.background, paddingTop: insets.top + space[4] },
      ]}
    >
      <Text variant="title" accessibilityRole="header">
        {person.name}
      </Text>
      <Text tone="secondary">
        {person.email} · {institution}
      </Text>
      <View style={styles.block}>
        <Text variant="heading">Sync</Text>
        <Text tone="secondary">Last synced: {when}</Text>
        {session.lastResult?.offline ? (
          <Text tone="secondary">
            You are offline. Changes are kept on this device and sent when you reconnect.
          </Text>
        ) : null}
        {waiting.length > 0 ? (
          <Text>
            {waiting.length} change{waiting.length === 1 ? "" : "s"} waiting to be sent. Not
            confirmed by the school yet.
          </Text>
        ) : null}
        {unsure.length > 0 ? (
          <Text>
            {unsure.length} change{unsure.length === 1 ? "" : "s"} sent without an answer. They will
            be checked before anything is sent again.
          </Text>
        ) : null}
        {stopped.length > 0 ? (
          <Text>
            {stopped.length} change{stopped.length === 1 ? " was" : "s were"} not accepted by the
            school.
          </Text>
        ) : null}
        <Button label="Sync now" variant="light" onPress={() => void session.sync("manual")} />
      </View>
      {location ? (
        <View style={styles.block}>
          <Text variant="heading">Location</Text>
          <Text tone="secondary">{STATE_COPY[location]}</Text>
        </View>
      ) : null}
      <Button label="Sign out" onPress={() => void session.signOut()} />
    </View>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, gap: space[3], paddingHorizontal: space[4] },
  block: { gap: space[2], paddingVertical: space[4] },
});
