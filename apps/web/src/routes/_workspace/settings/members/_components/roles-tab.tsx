import { useMemo, useState } from "react";
import { useRouter } from "@/lib/nav";

import {
  Avatar,
  AvatarGroup,
  IconAlignLeft,
  IconComment,
  IconLock,
  IconUsers,
  OverflowingTextWithTooltip,
  SearchInput,
  Section,
  Text,
  VisuallyHidden,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { roleIcon } from "../_lib/role-icons";
import type { Role } from "@/lib/directory/members";

const MAX_VISIBLE_AVATARS = 5;

const ROLE_SORT = {
  name: (role: Role) => role.label,
  assigned: (role: Role) => role.memberCount,
};

const COLUMNS: GridColumn<Role>[] = [
  {
    id: "name",
    label: "Name",
    icon: <IconAlignLeft />,
    width: 190,
    primary: true,
    sortKey: "name",
    render: (role) => {
      const Icon = roleIcon(role.icon);
      return (
        <span className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_1"}>
          <Icon size="var(--t-icon-size-md)" aria-hidden />
          {role.label}
          <IconLock size="var(--t-icon-size-sm)" color="var(--t-font-color-light)" aria-hidden />
          <VisuallyHidden>Built-in role</VisuallyHidden>
        </span>
      );
    },
  },
  {
    id: "assigned",
    label: "Assigned to",
    icon: <IconUsers />,
    width: 160,
    sortKey: "assigned",
    render: (role) => (
      <AvatarGroup
        maxVisible={MAX_VISIBLE_AVATARS}
        overflowCount={Math.max(0, role.memberCount - role.members.length)}
        avatars={role.members.map((member) => (
          <Avatar
            key={member.id}
            src={member.image ?? undefined}
            colorSeed={member.id}
            name={member.name}
            shape="circle"
            size="sm"
          />
        ))}
      />
    ),
  },
  {
    id: "description",
    label: "Description",
    icon: <IconComment />,
    width: 340,
    tone: "secondary",
    render: (role) => <OverflowingTextWithTooltip text={role.description} />,
  },
];

export function RolesTab({ roles }: { roles: Role[] }) {
  const router = useRouter();
  const [query, setQuery] = useState("");
  const needle = query.trim().toLowerCase();
  const found = useMemo(
    () => roles.filter((role) => role.label.toLowerCase().includes(needle)),
    [roles, needle],
  );
  const { rows, sorting } = useLocalSort(found, ROLE_SORT, "name");

  return (
    <Section.Root>
      <Section.Header title="All roles" description="Assign roles to specify access permissions" />
      <div className={"slatepencil-mb_2 slatepencil-d_flex slatepencil-w_100% slatepencil-gap_2"}>
        <div className={"slatepencil-flex_1"}>
          <SearchInput
            aria-label="Search a role"
            placeholder="Search a role..."
            value={query}
            onValueChange={setQuery}
          />
        </div>
      </div>
      <DataGrid
        label="Roles"
        storageKey="settings-roles"
        columns={COLUMNS}
        rows={rows}
        rowName={(role) => role.label}
        onOpen={(id) => router.push(`/settings/roles/${id}`)}
        total={rows.length}
        noun={rows.length === 1 ? "role" : "roles"}
        {...sorting}
      />
      {rows.length === 0 ? (
        <Text color="tertiary" render={<div className={"slatepencil-px_2 slatepencil-py_3"} />}>
          No roles found
        </Text>
      ) : null}
    </Section.Root>
  );
}
