import { useMemo, useState } from "react";
import { useRouter } from "@/lib/nav";

import {
  IconButton,
  IconCalendarTime,
  IconLock,
  IconMail,
  IconRefresh,
  IconSettings,
  IconTrash,
  Section,
  Status,
  useToast,
} from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import type { GridColumn } from "@/routes/_components/data-grid/grid-types";
import { useLocalSort } from "@/routes/_components/data-grid/view/local-sort";
import { BulkImportMenu } from "@/routes/_components/import/bulk-import-menu";
import { BulkImportPanel } from "@/routes/_components/import/bulk-import-panel";
import { RecordSidePanel } from "@/routes/_components/records/layout/record-side-panel";
import { usePanelOpening, useRecordPanel } from "@/lib/lists/record-list";
import { resendInvitation, revokeInvitation } from "../_lib/members-api";
import { formatTimeLeft } from "../_lib/format";
import type { Invitation } from "../_lib/types";
import { InviteForm } from "./invite-form";
import type { Role } from "@/lib/directory/members";

const INVITATION_SORT = {
  email: (invitation: Invitation) => invitation.email,
  role: (invitation: Invitation) => invitation.role,
  expires: (invitation: Invitation) => invitation.expiresAt,
};

export function InviteTab({ invitations, roles }: { invitations: Invitation[]; roles: Role[] }) {
  const router = useRouter();
  const { enqueueToast } = useToast();
  const [pending, setPending] = useState<string | null>(null);
  const { panel, setPanel, shown, closePanel } = useRecordPanel<"import">();
  const opening = usePanelOpening(panel !== null);
  const { rows, sorting } = useLocalSort(invitations, INVITATION_SORT, "expires");

  const columns = useMemo<GridColumn<Invitation>[]>(() => {
    const roleLabels = new Map(roles.map((role) => [role.id, role.label]));

    async function run(id: string, action: () => Promise<void>, failure: string) {
      setPending(id);
      try {
        await action();
        router.refresh();
      } catch (error) {
        enqueueToast({
          variant: "error",
          children: error instanceof Error ? error.message : failure,
          duration: 2000,
        });
      } finally {
        setPending(null);
      }
    }

    return [
      {
        id: "email",
        label: "Email",
        icon: <IconMail />,
        width: 300,
        primary: true,
        sortKey: "email",
        render: (invitation) => invitation.email,
      },
      {
        id: "role",
        label: "Role",
        icon: <IconLock />,
        width: 180,
        sortKey: "role",
        render: (invitation) => roleLabels.get(invitation.role) ?? invitation.role,
      },
      {
        id: "expires",
        label: "Expires in",
        icon: <IconCalendarTime />,
        width: 150,
        sortKey: "expires",
        render: (invitation) => (
          <Status color="gray">{formatTimeLeft(invitation.expiresAt)}</Status>
        ),
      },
      {
        id: "actions",
        label: "Actions",
        icon: <IconSettings />,
        width: 110,
        locked: true,
        render: (invitation) => (
          <span
            className={
              "slatepencil-d_flex slatepencil-flex-sh_0 slatepencil-ai_center slatepencil-gap_1"
            }
          >
            <IconButton
              aria-label={`Resend invitation to ${invitation.email}`}
              variant="ghost"
              size="md"
              disabled={pending === invitation.id}
              onClick={() =>
                void run(
                  invitation.id,
                  async () => {
                    await resendInvitation(invitation.id);
                    enqueueToast({
                      variant: "success",
                      children: "Invitation sent again",
                      duration: 2000,
                    });
                  },
                  "Error resending invitation",
                )
              }
            >
              <IconRefresh />
            </IconButton>
            <IconButton
              aria-label={`Remove invitation for ${invitation.email}`}
              variant="ghost"
              size="md"
              disabled={pending === invitation.id}
              onClick={() =>
                void run(
                  invitation.id,
                  () => revokeInvitation(invitation.id),
                  "Error deleting invitation",
                )
              }
            >
              <IconTrash />
            </IconButton>
          </span>
        ),
      },
    ];
  }, [roles, pending, router, enqueueToast]);

  return (
    <Section.Root>
      <Section.Header
        title="Invite by email"
        description="Send an invite email to your team"
        adornment={<BulkImportMenu kind="members" onImport={() => setPanel("import")} />}
      />
      <InviteForm roles={roles} />
      <RecordSidePanel open={panel !== null} label="Invite from a spreadsheet">
        {shown !== null ? (
          <BulkImportPanel
            key={opening}
            kind="members"
            onImported={() => router.refresh()}
            onClose={closePanel}
          />
        ) : null}
      </RecordSidePanel>
      {invitations.length > 0 ? (
        <DataGrid
          label="Pending invitations"
          storageKey="settings-invitations"
          columns={columns}
          rows={rows}
          rowName={(invitation) => invitation.email}
          total={rows.length}
          noun={rows.length === 1 ? "invitation" : "invitations"}
          {...sorting}
        />
      ) : null}
    </Section.Root>
  );
}
