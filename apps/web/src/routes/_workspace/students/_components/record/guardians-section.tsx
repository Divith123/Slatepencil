import { cx } from "@repo/ui/class-names";
import { useState, type FormEvent } from "react";

import {
  Button,
  Field,
  IconCircleOff,
  IconEdit,
  IconMail,
  IconPlus,
  IconTrash,
  IconUserStar,
  Input,
  OverflowingTextWithTooltip,
  Select,
  Tag,
  Text,
} from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { RowActionsMenu } from "@/routes/_components/lists/controls/row-actions-menu";
import { useRemoval } from "@/routes/_components/records/use-removal";
import type { PortalStatus } from "../../_lib/portal-api";
import type { GuardianInput } from "../../_lib/students-api";
import type { Guardian } from "../../_lib/types";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import { useBusy } from "@/lib/ui/busy";
import { RELATION_LABELS, type GuardianRelation } from "@/lib/directory/students";

const RELATIONS = Object.keys(RELATION_LABELS) as GuardianRelation[];

function GuardianForm({
  initial,
  onSave,
  onCancel,
}: {
  initial?: Guardian;
  onSave: (input: GuardianInput) => Promise<void>;
  onCancel: () => void;
}) {
  const terms = useTerms();
  const [name, setName] = useState(initial?.name ?? "");
  const [relation, setRelation] = useState<GuardianRelation>(initial?.relation ?? "father");
  const [phone, setPhone] = useState(initial?.phone ?? "");
  const [email, setEmail] = useState(initial?.email ?? "");
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();

  async function submit(event: FormEvent) {
    event.preventDefault();
    if (name.trim() === "") return;
    await runBusy(async () => {
      setError(null);
      try {
        await onSave({ name: name.trim(), relation, phone: phone.trim(), email: email.trim() });
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That did not work. Try again.");
      }
    });
  }

  return (
    <form
      onSubmit={submit}
      noValidate
      className={
        "slatepencil-mx_3 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light slatepencil-p_3"
      }
    >
      <Field.Root invalid={Boolean(error)}>
        <Input
          size="sm"
          autoComplete="off"
          aria-label={`${terms.guardian.one} name`}
          placeholder="Name"
          value={name}
          onValueChange={(next) => {
            setName(next);
            if (error) setError(null);
          }}
        />
        {error ? (
          <Field.Error match role="alert">
            {error}
          </Field.Error>
        ) : null}
      </Field.Root>
      <Select.Root
        value={relation}
        items={RELATIONS.map((value) => ({ value, label: RELATION_LABELS[value] }))}
        onValueChange={(value) => setRelation(value as GuardianRelation)}
      >
        <Select.Trigger size="sm" aria-label="Relation">
          <Select.Value />
        </Select.Trigger>
        <Select.Popup>
          {RELATIONS.map((value) => (
            <Select.Item key={value} value={value}>
              {RELATION_LABELS[value]}
            </Select.Item>
          ))}
        </Select.Popup>
      </Select.Root>
      <Input
        size="sm"
        type="tel"
        autoComplete="off"
        aria-label={`${terms.guardian.one} phone`}
        placeholder="Phone"
        value={phone}
        onValueChange={setPhone}
      />
      <Input
        size="sm"
        type="email"
        autoComplete="off"
        aria-label={`${terms.guardian.one} email`}
        placeholder="Email"
        value={email}
        onValueChange={setEmail}
      />
      <div
        className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2 slatepencil-pt_1"}
      >
        <Button type="button" size="sm" disabled={busy} onClick={onCancel}>
          Cancel
        </Button>
        <Button
          type="submit"
          size="sm"
          variant="solid"
          color="accent"
          loading={busy}
          disabled={name.trim() === ""}
        >
          {initial ? "Save" : `Add ${lower(terms.guardian.one)}`}
        </Button>
      </div>
    </form>
  );
}

const PORTAL_TAGS: Record<
  Exclude<PortalStatus, "none">,
  { label: string; color: "green" | "pink" | "amber" }
> = {
  active: { label: "Has portal access", color: "green" },
  invited: { label: "Invited to portal", color: "pink" },
  expired: { label: "Invitation expired", color: "amber" },
};

function GuardianRow({
  guardian,
  portal,
  canEdit,
  onEdit,
  onMakePrimary,
  onInvite,
  onRevoke,
  onRemove,
}: {
  guardian: Guardian;
  portal: PortalStatus;
  canEdit: boolean;
  onEdit: () => void;
  onMakePrimary: () => void;
  onInvite: () => void;
  onRevoke: () => void;
  onRemove: () => void;
}) {
  const terms = useTerms();
  const contact = [guardian.phone, guardian.email].filter(Boolean).join(" · ");
  return (
    <div
      className={cx(
        "group",
        "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-px_3 slatepencil-py_1 [@media_(hover:_hover)]:[&:hover]:slatepencil-bg-c_background.transparent.lighter focusWithin:slatepencil-bg-c_background.transparent.lighter",
      )}
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-gap_0.5"
        }
      >
        <div
          className={
            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-ai_center slatepencil-gap_2"
          }
        >
          <Text render={<span className={"slatepencil-min-w_0px"} />} weight="medium">
            <OverflowingTextWithTooltip text={guardian.name} />
          </Text>
          <Tag color="gray" weight="medium" overflow="keep">
            {RELATION_LABELS[guardian.relation]}
          </Tag>
          {guardian.isPrimary ? (
            <Tag color="pink" weight="medium" overflow="keep">
              First contact
            </Tag>
          ) : null}
          {portal !== "none" ? (
            <Tag color={PORTAL_TAGS[portal].color} weight="medium" overflow="keep">
              {PORTAL_TAGS[portal].label}
            </Tag>
          ) : null}
        </div>
        {contact ? (
          <Text color="tertiary" render={<div className={"slatepencil-min-w_0px"} />}>
            <OverflowingTextWithTooltip text={contact} />
          </Text>
        ) : null}
      </div>
      {canEdit ? (
        <RowActionsMenu
          label={`Options for ${guardian.name}`}
          actions={[
            {
              id: "edit",
              label: "Edit",
              icon: <IconEdit size="var(--t-icon-size-md)" />,
              onSelect: onEdit,
            },
            ...(guardian.email && portal !== "active"
              ? [
                  {
                    id: "invite",
                    label:
                      portal === "none"
                        ? `Invite to ${lower(terms.parent.one)} portal`
                        : "Send the invitation again",
                    icon: <IconMail size="var(--t-icon-size-md)" />,
                    onSelect: onInvite,
                  },
                ]
              : []),
            ...(portal === "none"
              ? []
              : [
                  {
                    id: "revoke",
                    label: portal === "active" ? "Remove portal access" : "Withdraw the invitation",
                    danger: true,
                    icon: <IconCircleOff size="var(--t-icon-size-md)" />,
                    onSelect: onRevoke,
                  },
                ]),
            ...(guardian.isPrimary
              ? []
              : [
                  {
                    id: "primary",
                    label: "Make first contact",
                    icon: <IconUserStar size="var(--t-icon-size-md)" />,
                    onSelect: onMakePrimary,
                  },
                ]),
            {
              id: "remove",
              label: "Remove",
              danger: true,
              icon: <IconTrash size="var(--t-icon-size-md)" />,
              onSelect: onRemove,
            },
          ]}
        />
      ) : null}
    </div>
  );
}

/** The adults responsible for the open student, with how to reach them. The tab heads it. */
export function GuardiansSection({
  guardians,
  portal,
  canEdit,
  onAdd,
  onUpdate,
  onRemove,
  onInvite,
  onRevoke,
  onError,
}: {
  guardians: Guardian[];
  /** Where each guardian stands with the parent portal, by guardian id. */
  portal: Record<string, PortalStatus>;
  canEdit: boolean;
  onAdd: (input: GuardianInput) => Promise<void>;
  onUpdate: (id: string, input: GuardianInput) => Promise<void>;
  onRemove: (id: string) => Promise<void>;
  onInvite: (id: string) => Promise<void>;
  onRevoke: (id: string) => Promise<void>;
  /** Hears why a change made from a menu, rather than a form, did not go through. */
  onError: (failure: unknown) => void;
}) {
  const terms = useTerms();
  const [adding, setAdding] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const revoking = useRemoval<Guardian>({
    remove: (item) => onRevoke(item.id),
    onRemoved: () => {},
  });

  if (guardians.length === 0 && !adding && !canEdit) {
    return (
      <EmptyList
        mascot="granny"
        title={`No ${lower(terms.guardian.many)} yet`}
        description={`The adults responsible for this ${lower(terms.person.one)} are kept here with how to reach them.`}
      />
    );
  }

  return (
    <div
      className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
    >
      {canEdit && !adding && guardians.length > 0 ? (
        <div className={"slatepencil-d_flex slatepencil-jc_flex-end"}>
          <Button
            size="sm"
            startIcon={<IconPlus size="var(--t-icon-size-md)" />}
            onClick={() => setAdding(true)}
          >
            {`New ${lower(terms.guardian.one)}`}
          </Button>
        </div>
      ) : null}
      {adding ? (
        <GuardianForm
          onCancel={() => setAdding(false)}
          onSave={async (input) => {
            await onAdd(input);
            setAdding(false);
          }}
        />
      ) : null}
      <div className={"slatepencil-d_flex slatepencil-flex-d_column"}>
        {guardians.map((guardian) =>
          editingId === guardian.id ? (
            <GuardianForm
              key={guardian.id}
              initial={guardian}
              onCancel={() => setEditingId(null)}
              onSave={async (input) => {
                await onUpdate(guardian.id, input);
                setEditingId(null);
              }}
            />
          ) : (
            <GuardianRow
              key={guardian.id}
              guardian={guardian}
              canEdit={canEdit}
              onEdit={() => setEditingId(guardian.id)}
              portal={portal[guardian.id] ?? "none"}
              onMakePrimary={() => onUpdate(guardian.id, { isPrimary: true }).catch(onError)}
              onInvite={() => onInvite(guardian.id).catch(onError)}
              onRevoke={() => revoking.ask(guardian)}
              onRemove={() => onRemove(guardian.id).catch(onError)}
            />
          ),
        )}
        {guardians.length === 0 && !adding && canEdit ? (
          <Text color="tertiary">{`No ${lower(terms.guardian.many)} yet`}</Text>
        ) : null}
      </div>
      <ConfirmDialog
        {...revoking.dialog(
          "Remove portal access?",
          (item) =>
            portal[item.id] === "active"
              ? `${item.name} will no longer be able to open the portal with ${item.email}. This also removes it for any other child they have here. You can invite them again later.`
              : `The invitation sent to ${item.email} will stop working.`,
          "Remove access",
        )}
      />
    </div>
  );
}
