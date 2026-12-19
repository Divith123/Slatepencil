import { useMemo } from "react";

import { IconCalendar, IconKey, IconShield, IconTag, IconUser, Tag, Text } from "@repo/ui";

import { describeWindow, type PickupPermissionDto } from "@/lib/domain/gate";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useTerms } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";

/** A permission or a bar, and whether it holds right now. */
export function PermissionTag({ permission }: { permission: PickupPermissionDto }) {
  if (permission.revokedAt) {
    return (
      <Tag color="gray" weight="medium">
        {permission.effect === "deny" ? "Bar lifted" : "Withdrawn"}
      </Tag>
    );
  }
  if (permission.effect === "deny") {
    return (
      <Tag color="red" weight="medium">
        {permission.holdsNow ? "Barred" : "Barred, not now"}
      </Tag>
    );
  }
  return (
    <Tag color={permission.holdsNow ? "green" : "amber"} weight="medium">
      {permission.holdsNow ? "May collect" : "Allowed, not now"}
    </Tag>
  );
}

/** Who may, and who may not, collect each child, with when. Bars come first for each child. */
export function PermissionsTable({
  permissions,
  total,
  pending,
  openId,
  onOpen,
  onEndReached,
}: {
  permissions: PickupPermissionDto[];
  total: number;
  pending: boolean;
  openId: string | null;
  onOpen: (id: string) => void;
  onEndReached: () => void;
}) {
  const terms = useTerms();
  const formatDate = useFormatDate();
  const columns = useMemo<GridColumn<PickupPermissionDto>[]>(
    () => [
      {
        id: "child",
        label: terms.person.one,
        icon: <IconUser />,
        width: 200,
        primary: true,
        render: (one) => <Text weight="medium">{one.studentName}</Text>,
      },
      {
        id: "number",
        label: "Number",
        icon: <IconTag />,
        width: 100,
        tone: "secondary",
        render: (one) => <Text color="secondary">{one.admissionNumber || "—"}</Text>,
      },
      {
        id: "person",
        label: "Person",
        icon: <IconShield />,
        width: 180,
        render: (one) => (
          <Text>{one.relation ? `${one.personName} (${one.relation})` : one.personName}</Text>
        ),
      },
      {
        id: "state",
        label: "Now",
        icon: <IconKey />,
        width: 170,
        render: (one) => <PermissionTag permission={one} />,
      },
      {
        id: "when",
        label: "When",
        icon: <IconCalendar />,
        width: 260,
        tone: "secondary",
        render: (one) => (
          <Text color="secondary">{describeWindow(one, (day) => formatDate(day)) || "Always"}</Text>
        ),
      },
    ],
    [terms, formatDate],
  );

  return (
    <DataGrid
      label="Who may collect"
      storageKey="gate-permissions"
      columns={columns}
      rows={permissions}
      rowName={(one) => `${one.studentName}, ${one.personName}`}
      openId={openId}
      onOpen={onOpen}
      onEndReached={onEndReached}
      pending={pending}
      total={total}
      noun={total === 1 ? "permission" : "permissions"}
    />
  );
}
