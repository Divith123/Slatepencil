import { useState } from "react";
import { StyleSheet } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";

import { BrandMark } from "@/components/brand/mark";
import { useExpandingPanel } from "@/components/layout/hooks/use-expanding-panel";
import { SideDrawer } from "@/components/layout/side-drawer";
import { DeadlineRow } from "@/components/today/deadline-row";
import { FocusCard } from "@/components/today/focus-card";
import { GlanceCard } from "@/components/today/glance-card";
import { TaskRow } from "@/components/today/task-row";
import { FlashList } from "@/components/ui/lists/flash-list";
import { Pressable } from "@/components/ui/base/pressable";
import { SegmentedTabs } from "@/components/ui/controls/segmented-tabs";
import { Text } from "@/components/ui/base/text";
import { View } from "@/components/ui/base/view";
import { Icon, icons } from "@/icons";
import {
  daysBetween,
  formatDay,
  formatLakh,
  formatLongDay,
  formatShortDate,
  formatTime,
  greeting,
} from "@/lib/format";
import { bucketOf, type Bucket, type Deadline, type TodayTask } from "@/features/today/model";
import { useToday } from "@/features/today/use-today";
import { useSession } from "@/session/session";
import { OWNER_TABS } from "@/navigation/tabs";
import type { TagColor } from "@/theme/palette";
import { space } from "@/theme/space";
import { scale } from "@/theme/type";
import { usePalette } from "@/theme/use-palette";

const BUCKETS: readonly { value: Bucket; label: string }[] = [
  { value: "needs", label: "Needs me" },
  { value: "soon", label: "Due soon" },
  { value: "waiting", label: "Waiting" },
  { value: "done", label: "Done" },
];

type Row =
  | { type: "filters"; key: string }
  | { type: "task"; key: string; task: TodayTask; last: boolean }
  | { type: "empty"; key: string; text: string }
  | { type: "coming"; key: string }
  | { type: "deadline"; key: string; deadline: Deadline };

function standing(task: TodayTask, today: string): { status: string; color: TagColor } {
  if (task.state === "done") return { status: "Done", color: "green" };
  if (task.state === "waiting") return { status: `Waiting on ${task.waitingOn}`, color: "gray" };
  if (task.dueOn === null) return { status: "No due date", color: "gray" };
  const late = daysBetween(task.dueOn, today);
  if (late > 0)
    return { status: `Overdue by ${late} ${late === 1 ? "day" : "days"}`, color: "red" };
  if (late === 0) return { status: "Due today", color: "amber" };
  return { status: `Due ${formatDay(task.dueOn)}`, color: "gray" };
}

function away(days: number): string {
  if (days === 0) return "Today";
  if (days === 1) return "Tomorrow";
  return `In ${days} days`;
}

const percentOf = (value: number, of: number) => (of > 0 ? (value / of) * 100 : 0);

const keyOf = (row: Row) => row.key;
const typeOf = (row: Row) => row.type;

/** Today (`mob.home.today`), the first tab (MOBILE-PAGES.md §3.3, family `T`). */
export default function Today() {
  const insets = useSafeAreaInsets();
  const palette = usePalette();
  const menu = useExpandingPanel();
  const { open: openMenu } = menu;
  const session = useSession();
  const today = useToday();
  const [bucket, setBucket] = useState<Bucket>("needs");
  const [openId, setOpenId] = useState<string | null>(null);

  const [opened] = useState(() => new Date());
  const readAt = today.data?.readAt ?? opened;
  const data = today.data ?? {
    today: readAt.toISOString().slice(0, 10),
    readAt,
    collected: null,
    registers: null,
    tasks: [],
    deadlines: [],
  };
  const person = session.state.status === "ready" ? session.state : null;
  const profile = { name: person?.person.name ?? "", role: person?.role ?? "" };
  const institution = { name: person?.institution ?? "" };
  const counts = Object.fromEntries(
    BUCKETS.map(({ value }) => [
      value,
      data.tasks.filter((task) => bucketOf(task, data.today) === value).length,
    ]),
  ) as Record<Bucket, number>;
  const options = BUCKETS.map(({ value, label }) => ({ value, label, count: counts[value] }));
  const shown = data.tasks.filter((task) => bucketOf(task, data.today) === bucket);

  const rows: Row[] = [
    { type: "filters", key: "filters" },
    ...(shown.length > 0
      ? shown.map((task, index): Row => ({
          type: "task",
          key: task.id,
          task,
          last: index === shown.length - 1,
        }))
      : [{ type: "empty", key: "empty", text: "Nothing here." } satisfies Row]),
    ...(data.deadlines.length > 0
      ? [
          { type: "coming", key: "coming" } satisfies Row,
          ...data.deadlines.map((deadline): Row => ({
            type: "deadline",
            key: deadline.id,
            deadline,
          })),
        ]
      : []),
  ];

  const refresh = async () => {
    await Promise.all([today.refetch(), session.sync("manual")]);
  };

  const measures = [
    ...(data.collected
      ? [
          {
            label: "Fees collected",
            percent: percentOf(data.collected.value, data.collected.of),
            reading: `₹${formatLakh(data.collected.value)} of ₹${formatLakh(data.collected.of)}`,
          },
        ]
      : []),
    ...(data.registers
      ? [
          {
            label: "Registers taken",
            percent: percentOf(data.registers.value, data.registers.of),
            reading: `${data.registers.value} of ${data.registers.of} today`,
          },
        ]
      : []),
  ];

  const header = (
    <View style={styles.intro}>
      <View style={styles.greeting}>
        <Text variant="caption" tone="tertiary">
          {formatLongDay(readAt)} · Updated {formatTime(data.readAt)}
        </Text>
        <Text accessibilityRole="header" style={styles.salutation}>
          <Text tone="secondary" style={styles.salutation}>
            {greeting(readAt)},{"\n"}
          </Text>
          <Text weight="bold" style={styles.salutation}>
            {profile.name.split(" ")[0]}
          </Text>
        </Text>
        <View style={styles.context}>
          <Text tone="secondary" numberOfLines={1} style={styles.contextText}>
            {institution.name}
          </Text>
        </View>
      </View>

      <FocusCard
        count={counts.needs}
        noun={counts.needs === 1 ? "thing needs you" : "things need you"}
        done={counts.done}
        total={counts.needs + counts.done}
      />

      {measures.length > 0 ? <GlanceCard measures={measures} /> : null}

      <Text variant="heading" accessibilityRole="header" style={styles.sectionTitle}>
        Your work
      </Text>
    </View>
  );

  const renderItem = ({ item }: { item: Row }) => {
    switch (item.type) {
      case "filters":
        return (
          <View style={[styles.sticky, { backgroundColor: palette.background }]}>
            <SegmentedTabs label="Tasks" options={options} value={bucket} onChange={setBucket} />
          </View>
        );
      case "task": {
        const { status, color } = standing(item.task, data.today);
        return (
          <View style={styles.row}>
            <TaskRow
              title={item.task.title}
              preview={item.task.preview}
              module={item.task.module}
              status={status}
              statusColor={color}
              details={item.task.details}
              expanded={openId === item.task.id}
              last={item.last}
              onToggle={() => setOpenId(openId === item.task.id ? null : item.task.id)}
            />
          </View>
        );
      }
      case "empty":
        return (
          <View style={styles.row}>
            <Text tone="secondary" style={styles.empty}>
              {item.text}
            </Text>
          </View>
        );
      case "coming":
        return (
          <View style={[styles.row, styles.comingHeader]}>
            <Text variant="heading" accessibilityRole="header">
              Coming up
            </Text>
          </View>
        );
      case "deadline": {
        const [day = "", month = ""] = formatShortDate(item.deadline.dueOn).split(" ");
        return (
          <View style={[styles.row, styles.deadline]}>
            <DeadlineRow
              title={item.deadline.title}
              day={day}
              month={month}
              away={away(daysBetween(data.today, item.deadline.dueOn))}
            />
          </View>
        );
      }
    }
  };

  return (
    <View style={[styles.screen, { backgroundColor: palette.background, paddingTop: insets.top }]}>
      <View style={styles.bar}>
        <Pressable
          accessibilityRole="button"
          accessibilityLabel="Open menu"
          accessibilityState={{ expanded: menu.shown }}
          hitSlop={8}
          onPress={() => openMenu()}
          style={({ pressed }) => pressed && styles.pressed}
        >
          <Icon icon={icons.hamburger} size={24} color={palette.ink} />
        </Pressable>
        <BrandMark style={styles.logo} accessibilityLabel="Slatepencil" />
        <View style={styles.balance} />
      </View>

      <FlashList
        data={rows}
        extraData={`${bucket}|${openId}|${today.dataUpdatedAt}`}
        keyExtractor={keyOf}
        getItemType={typeOf}
        renderItem={renderItem}
        ListHeaderComponent={header}
        stickyHeaderIndices={[0]}
        refreshing={today.isRefetching}
        onRefresh={refresh}
        showsVerticalScrollIndicator={false}
        contentContainerStyle={styles.content}
      />

      <SideDrawer drawer={menu} profile={profile} tabs={OWNER_TABS} />
    </View>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1 },
  pressed: { opacity: 0.6 },
  bar: {
    height: space[12],
    paddingHorizontal: space[4],
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
  },
  logo: { width: 32, height: 32 },
  balance: { width: space[6] },
  content: { paddingBottom: space[8] },
  intro: { gap: space[5], paddingHorizontal: space[4], paddingTop: space[4] },
  greeting: { gap: space[2] },
  salutation: { ...scale.xxxl },
  context: { flexDirection: "row", alignItems: "center", gap: space[1.5] },
  contextText: { flexShrink: 1 },
  sectionTitle: { paddingTop: space[2] },
  sticky: { paddingHorizontal: space[4], paddingVertical: space[2] },
  row: { paddingHorizontal: space[4] },
  empty: { textAlign: "center", paddingVertical: space[8] },
  comingHeader: { paddingTop: space[8], paddingBottom: space[4] },
  deadline: { paddingBottom: space[4] },
});
