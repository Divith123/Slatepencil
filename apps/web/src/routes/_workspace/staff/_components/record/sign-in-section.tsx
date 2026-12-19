import { useState } from "react";
import { Link } from "@/lib/nav";

import { Button, Field, IconMail, Text } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useRemoval } from "@/routes/_components/records/use-removal";
import { DEFAULT_ROLE } from "../../_lib/format";
import type { InviteRole, StaffMember } from "../../_lib/types";
import { AccessTag } from "../access-tag";
import { useBusy } from "@/lib/ui/busy";

/** The role to offer first: the one the person was invited with, else the usual one for their work. */
function firstRole(member: StaffMember, roles: readonly InviteRole[]): string {
  const asked = member.access.state === "none" ? DEFAULT_ROLE[member.category] : member.access.role;
  return roles.find((role) => role.id === asked)?.id ?? roles[0]?.id ?? "";
}

/**
 * Whether the person can sign in to the app and with what role, and the way to give them that:
 * pick a role, send the mail. Staff do not need to go to the members screen to be let in. The
 * sign-in tab heads it.
 */
export function SignInSection({
  member,
  roles,
  canInvite,
  onInvite,
  onCancel,
  onError,
}: {
  member: StaffMember;
  /** The roles that can be given; empty when the viewer may not invite. */
  roles: readonly InviteRole[];
  canInvite: boolean;
  onInvite: (role: string) => Promise<void>;
  onCancel: () => Promise<void>;
  onError: (failure: unknown) => void;
}) {
  const [choosing, setChoosing] = useState(false);
  const [role, setRole] = useState(() => firstRole(member, roles));
  const [busy, runBusy] = useBusy();
  const cancelling = useRemoval<StaffMember>({ remove: onCancel, onRemoved: () => {} });
  const { access } = member;
  const chosen = roles.find((candidate) => candidate.id === role);

  async function send() {
    await runBusy(async () => {
      try {
        await onInvite(role);
        setChoosing(false);
      } catch (failure) {
        onError(failure);
      }
    });
  }

  function startChoosing() {
    setRole(firstRole(member, roles));
    setChoosing(true);
  }

  return (
    <div
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3"}
    >
      <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
        {access.state === "none" ? (
          <Text color="tertiary">Cannot sign in yet</Text>
        ) : (
          <AccessTag access={access} />
        )}
      </div>

      {access.state === "member" ? (
        <Text color="tertiary">
          They sign in with {member.email}.{" "}
          {canInvite ? (
            <>
              Change their role in <Link href="/settings/members">Members</Link>.
            </>
          ) : null}
        </Text>
      ) : null}
      {access.state === "invited" ? (
        <Text color="tertiary">
          {access.expired
            ? `The link sent to ${member.email} has expired.`
            : `A link was sent to ${member.email}. They choose a password when they open it.`}
        </Text>
      ) : null}
      {access.state === "none" && member.email === "" ? (
        <Text color="tertiary">Add an email address to invite them to sign in.</Text>
      ) : null}

      {canInvite && access.state !== "member" && member.email !== "" ? (
        choosing ? (
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
            <Field.Root>
              <Field.Label>What can they do?</Field.Label>
              <OptionSelect
                label="Role"
                value={role}
                options={roles.map((candidate) => ({
                  value: candidate.id,
                  label: candidate.label,
                }))}
                onChange={(next) => next && setRole(next)}
              />
            </Field.Root>
            {chosen ? <Text color="tertiary">{chosen.description}</Text> : null}
            <div className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2"}>
              <Button size="sm" variant="outline" onClick={() => setChoosing(false)}>
                Cancel
              </Button>
              <Button
                size="sm"
                variant="solid"
                color="accent"
                loading={busy}
                startIcon={<IconMail size="var(--t-icon-size-sm)" />}
                onClick={() => void send()}
              >
                {access.state === "invited" ? "Send again" : "Send invitation"}
              </Button>
            </div>
          </div>
        ) : (
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
            }
          >
            <Button
              size="sm"
              variant="outline"
              startIcon={<IconMail size="var(--t-icon-size-sm)" />}
              onClick={startChoosing}
            >
              {access.state === "invited" ? "Send again" : "Invite to sign in"}
            </Button>
            {access.state === "invited" ? (
              <Button
                size="sm"
                variant="outline"
                color="danger"
                onClick={() => cancelling.ask(member)}
              >
                Cancel invitation
              </Button>
            ) : null}
          </div>
        )
      ) : null}
      <ConfirmDialog
        {...cancelling.dialog(
          "Cancel this invitation?",
          (item) =>
            `The link sent to ${item.email} will stop working. You can invite them again later.`,
          "Cancel invitation",
        )}
      />
    </div>
  );
}
