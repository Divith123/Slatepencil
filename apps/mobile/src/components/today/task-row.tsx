import { StyleSheet } from "react-native";

import { Pressable } from "@/components/ui/base/pressable";
import { Tag } from "@/components/ui/display/tag";
import { Text } from "@/components/ui/base/text";
import { View } from "@/components/ui/base/view";
import { Icon, icons } from "@/icons";
import type { TagColor } from "@/theme/palette";
import { tile } from "@/theme/shape";
import { space } from "@/theme/space";
import { usePalette } from "@/theme/use-palette";

type TaskModuleName = "fees" | "attendance" | "notices" | "staff" | "admissions";

const MODULES: Record<
  TaskModuleName,
  { label: string; icon: keyof typeof icons; color: TagColor }
> = {
  fees: { label: "Fees", icon: "fees", color: "green" },
  attendance: { label: "Attendance", icon: "attendance", color: "amber" },
  notices: { label: "Notices", icon: "notices", color: "pink" },
  staff: { label: "Staff", icon: "team", color: "gray" },
  admissions: { label: "Admissions", icon: "students", color: "green" },
};

type Props = {
  title: string;
  preview: string;
  module: TaskModuleName;
  status: string;
  statusColor: TagColor;
  details: readonly { label: string; value: string }[];
  expanded: boolean;
  last: boolean;
  onToggle: () => void;
};

/** One task on Today. A row with details opens out in place; the owning screens are not built yet. */
export function TaskRow({
  title,
  preview,
  module,
  status,
  statusColor,
  details,
  expanded,
  last,
  onToggle,
}: Props) {
  const palette = usePalette();
  const meta = MODULES[module];
  const tone = palette.tags[meta.color];
  const openable = details.length > 0;

  return (
    <View
      style={
        !last && { borderBottomWidth: StyleSheet.hairlineWidth, borderBottomColor: palette.border }
      }
    >
      <Pressable
        accessibilityRole="button"
        accessibilityLabel={`${title}. ${status}.`}
        accessibilityState={{ expanded: openable ? expanded : undefined }}
        disabled={!openable}
        onPress={onToggle}
        style={({ pressed }) => [styles.row, pressed && styles.pressed]}
      >
        <View style={[styles.mark, { backgroundColor: tone.background }]}>
          <Icon icon={icons[meta.icon]} size={20} color={tone.text} />
        </View>
        <View style={styles.text}>
          <Text weight="bold" numberOfLines={expanded ? undefined : 1}>
            {title}
          </Text>
          <Text tone="secondary" numberOfLines={expanded ? undefined : 2}>
            {preview}
          </Text>
          <View style={styles.meta}>
            <Tag color={statusColor}>{status}</Tag>
          </View>
        </View>
        {openable ? (
          <Icon icon={expanded ? icons.up : icons.down} size={20} color={palette.inkTertiary} />
        ) : null}
      </Pressable>

      {expanded && openable ? (
        <View style={[styles.details, { backgroundColor: palette.tile }]}>
          {details.map((detail) => (
            <View key={detail.label} style={styles.detail}>
              <Text tone="secondary">{detail.label}</Text>
              <Text weight="medium" style={styles.value}>
                {detail.value}
              </Text>
            </View>
          ))}
        </View>
      ) : null}
    </View>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "flex-start", gap: space[3], paddingVertical: space[4] },
  pressed: { opacity: 0.6 },
  mark: {
    width: space[10],
    height: space[10],
    alignItems: "center",
    justifyContent: "center",
    ...tile,
  },
  text: { flex: 1, gap: space[1] },
  meta: { flexDirection: "row", alignItems: "center", gap: space[2], paddingTop: space[1] },
  details: { gap: space[2], padding: space[4], marginBottom: space[4], ...tile },
  detail: { flexDirection: "row", justifyContent: "space-between", gap: space[3] },
  value: { flexShrink: 1, textAlign: "right" },
});
