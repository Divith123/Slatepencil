import { IconAlignLeft, IconCalendar, IconLock, IconMail } from "@repo/ui";

import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { PersonName } from "@/routes/_components/records/record-table-parts";
import type { Member } from "@/lib/directory/members";

/** What each column sorts by, kept in one place so the table and its tests agree. */
export const MEMBER_SORT = {
  name: (member: Member) => member.name,
  email: (member: Member) => member.email,
  role: (member: Member) => member.roleLabel,
  joined: (member: Member) => member.joinedAt,
};

/**
 * The columns that describe a member of the workspace. The team list shows them all; a role's list
 * of who holds it leaves out the role, since every row would say the same.
 */
export function memberColumns(
  withRole: boolean,
  formatDate: (iso: string | null) => string,
): GridColumn<Member>[] {
  return [
    {
      id: "name",
      label: "Name",
      icon: <IconAlignLeft />,
      width: 215,
      primary: true,
      sortKey: "name",
      render: (member) => <PersonName id={member.id} name={member.name} image={member.image} />,
    },
    {
      id: "email",
      label: "Email",
      icon: <IconMail />,
      width: 270,
      tone: "secondary",
      sortKey: "email",
      render: (member) => member.email,
    },
    ...(withRole
      ? [
          {
            id: "role",
            label: "Role",
            icon: <IconLock />,
            width: 100,
            sortKey: "role",
            render: (member: Member) => member.roleLabel,
          },
          {
            id: "joined",
            label: "Joined",
            icon: <IconCalendar />,
            width: 100,
            tone: "secondary" as const,
            sortKey: "joined",
            render: (member: Member) => formatDate(member.joinedAt),
          },
        ]
      : []),
  ];
}
