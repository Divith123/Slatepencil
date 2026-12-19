import { useState } from "react";
import { useRouter } from "@/lib/nav";

import {
  Button,
  Field,
  IconArrowUpRight,
  IconInfoCircle,
  IconLock,
  Input,
  Section,
  Select,
  Text,
  useToast,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { usePageTitle } from "@/lib/shell/page-title";
import { RolePermissions } from "../../_components/role-permissions";
import { TabbedPage } from "../../_components/tabbed-page";
import { changeMemberRole, removeMember } from "../_lib/members-api";
import { roleIcon } from "../_lib/role-icons";
import { useBusy } from "@/lib/ui/busy";
import type { Member, Role } from "@/lib/directory/members";

const OWNER_ROLE = "owner";

const TABS = [
  { id: "infos", label: "Infos", icon: IconInfoCircle },
  { id: "permissions", label: "Permissions", icon: IconLock },
];

/** Why the person's role or membership cannot be changed from here, or null when it can. */
function lockedReason(member: Member): string | null {
  if (member.role === OWNER_ROLE) return "The owner's role cannot be changed or removed.";
  if (member.isCurrentUser) return "You cannot change or remove your own membership.";
  return null;
}

export function MemberView({
  member,
  roles,
  initialTab,
}: {
  member: Member;
  roles: Role[];
  initialTab?: string;
}) {
  usePageTitle(member.name);
  const router = useRouter();
  const { enqueueToast } = useToast();
  const [pendingRole, setPendingRole] = useState<Role | null>(null);
  const [removing, setRemoving] = useState(false);
  const [busy, runBusy] = useBusy();

  const current = roles.find((role) => role.id === member.role);
  const locked = lockedReason(member);
  const CurrentIcon = roleIcon(current?.icon ?? "staff");
  // The owner role is shown for the owner but can never be picked for anyone else.
  const choices = roles.filter((role) => role.assignable || role.id === member.role);

  async function run(action: () => Promise<void>, success: string, after?: () => void) {
    await runBusy(async () => {
      try {
        await action();
        enqueueToast({ variant: "success", children: success, duration: 2000 });
        after?.();
        router.refresh();
      } catch (failure) {
        enqueueToast({
          variant: "error",
          children: failure instanceof Error ? failure.message : "That did not work. Try again.",
          duration: 5000,
        });
      }
    });
  }

  return (
    <>
      <TabbedPage label="Member details" tabs={TABS} initialTab={initialTab}>
        {(tab) =>
          tab === "permissions" ? (
            <Section.Root>
              <Section.Header
                title="Role"
                description="Customize what this user can view and perform"
              />
              <div
                className={
                  "slatepencil-mb_8 slatepencil-d_flex slatepencil-ai_flex-end slatepencil-gap_2"
                }
              >
                <div className={"slatepencil-flex_1"}>
                  <Select.Root
                    value={member.role}
                    items={choices.map((role) => ({ value: role.id, label: role.label }))}
                    disabled={Boolean(locked)}
                    onValueChange={(value) => {
                      const next = roles.find((role) => role.id === value);
                      if (next && next.id !== member.role) setPendingRole(next);
                    }}
                  >
                    <Select.Trigger aria-label="Role">
                      <Select.Value>
                        <span
                          className={
                            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-ai_center slatepencil-gap_1"
                          }
                        >
                          <CurrentIcon size="var(--t-icon-size-md)" aria-hidden />
                          {current?.label ?? member.role}
                        </span>
                      </Select.Value>
                    </Select.Trigger>
                    <Select.Popup>
                      {choices.map((role) => {
                        const Icon = roleIcon(role.icon);
                        return (
                          <Select.Item
                            key={role.id}
                            value={role.id}
                            startIcon={<Icon size="var(--t-icon-size-md)" />}
                          >
                            {role.label}
                          </Select.Item>
                        );
                      })}
                    </Select.Popup>
                  </Select.Root>
                </div>
                <Button startIcon={<IconArrowUpRight />} href={`/settings/roles/${member.role}`}>
                  Open in Roles
                </Button>
              </div>
              {locked ? (
                <Text color="tertiary" className={"slatepencil-mb_4 slatepencil-d_block"}>
                  {locked}
                </Text>
              ) : null}
              {current ? <RolePermissions role={current} /> : null}
            </Section.Root>
          ) : (
            <>
              <Section.Root>
                <Section.Header
                  title="Name"
                  description="As it will be displayed in the workspace"
                />
                <Field.Root>
                  <Input aria-label="Name" value={member.name} readOnly disabled />
                </Field.Root>
              </Section.Root>
              <Section.Root>
                <Section.Header title="Email" description="The email associated to this account" />
                <Field.Root>
                  <Input aria-label="Email" value={member.email} readOnly disabled />
                </Field.Root>
              </Section.Root>
              <Section.Root>
                <Section.Header
                  title="Admin"
                  description="Take this person out of the workspace. Their account stays, and they can be invited again"
                />
                <div className={"slatepencil-d_flex slatepencil-gap_2"}>
                  <Button
                    size="sm"
                    variant="outline"
                    color="danger"
                    disabled={Boolean(locked)}
                    onClick={() => setRemoving(true)}
                  >
                    Remove member
                  </Button>
                </div>
                {locked ? (
                  <Text color="tertiary" className={"slatepencil-mt_2 slatepencil-d_block"}>
                    {locked}
                  </Text>
                ) : null}
              </Section.Root>
            </>
          )
        }
      </TabbedPage>

      <ConfirmDialog
        open={removing}
        title="Remove member from workspace"
        body={`${member.name} will lose access to this workspace straight away. Their account stays, and you can invite them again later.`}
        confirmLabel="Remove member"
        tone="danger"
        busy={busy}
        onCancel={() => setRemoving(false)}
        onConfirm={() =>
          void run(
            () => removeMember(member.id),
            "Member removed from workspace",
            () => {
              setRemoving(false);
              router.replace("/settings/members");
            },
          )
        }
      />
      <ConfirmDialog
        open={pendingRole !== null}
        title="Confirm role update"
        body={`Are you sure you want to update the role of this user from "${current?.label ?? member.role}" to "${pendingRole?.label ?? ""}"?`}
        confirmLabel="Update role"
        busy={busy}
        onCancel={() => setPendingRole(null)}
        onConfirm={() => {
          const next = pendingRole;
          if (!next) return;
          void run(
            () => changeMemberRole(member.id, next.id),
            "Role updated successfully",
            () => setPendingRole(null),
          );
        }}
      />
    </>
  );
}
