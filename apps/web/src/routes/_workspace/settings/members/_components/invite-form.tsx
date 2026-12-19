import { EMAIL_RE } from "@/lib/forms/email";
import { useState, type FormEvent } from "react";
import { useRouter } from "@/lib/nav";

import {
  Button,
  Field,
  IconLock,
  IconSend,
  Input,
  Select,
  useToast,
  type IconComponent,
} from "@repo/ui";

import { inviteMembers } from "../_lib/members-api";
import { roleIcon } from "../_lib/role-icons";
import { useBusy } from "@/lib/ui/busy";
import type { Role } from "@/lib/directory/members";

const DEFAULT_ROLE_VALUE = "default";

interface RoleOption {
  value: string;
  label: string;
  icon: IconComponent;
}

/** What the person gets when no role is chosen; the API names the actual role. */
const DEFAULT_OPTION: RoleOption = {
  value: DEFAULT_ROLE_VALUE,
  label: "Default role",
  icon: IconLock,
};

function splitEmails(value: string): string[] {
  return value
    .split(/[,;\s]+/)
    .map((email) => email.trim())
    .filter(Boolean);
}

function findInvalid(value: string): string | null {
  const invalid = splitEmails(value).filter((email) => !EMAIL_RE.test(email));
  if (invalid.length === 0) return null;
  return `${invalid.length > 1 ? "Invalid emails" : "Invalid email"}: ${invalid.join(", ")}`;
}

export function InviteForm({ roles }: { roles: Role[] }) {
  const router = useRouter();
  const { enqueueToast } = useToast();
  const [emails, setEmails] = useState("");
  const [role, setRole] = useState(DEFAULT_ROLE_VALUE);
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();

  const options: RoleOption[] = [
    DEFAULT_OPTION,
    ...roles
      .filter((candidate) => candidate.assignable)
      .map((candidate) => ({
        value: candidate.id,
        label: candidate.label,
        icon: roleIcon(candidate.icon),
      })),
  ];
  const chosen = options.find((option) => option.value === role) ?? DEFAULT_OPTION;

  async function submit(event: FormEvent) {
    event.preventDefault();
    const invalid = findInvalid(emails);
    if (invalid) {
      setError(invalid);
      return;
    }
    await runBusy(async () => {
      try {
        const result = await inviteMembers(
          splitEmails(emails),
          role === DEFAULT_ROLE_VALUE ? "" : role,
        );
        if (result.sent.length > 0) {
          enqueueToast({
            variant: "success",
            children: `${result.sent.length} ${result.sent.length === 1 ? "invitation" : "invitations"} sent`,
            duration: 2000,
          });
        }
        if (result.skipped.length > 0) {
          enqueueToast({
            variant: "warning",
            children: result.skipped.map((entry) => `${entry.email}: ${entry.reason}`).join(" "),
            duration: 5000,
          });
        }
        setEmails("");
        setError(null);
        router.refresh();
      } catch (failure) {
        enqueueToast({
          variant: "error",
          children:
            failure instanceof Error ? failure.message : "The invitations could not be sent.",
          duration: 5000,
        });
      }
    });
  }

  return (
    <form onSubmit={submit} noValidate>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_row slatepencil-ai_flex-start slatepencil-gap_2 slatepencil-pb_3 mdDown:slatepencil-flex-wrap_wrap"
        }
      >
        <Field.Root
          invalid={Boolean(error)}
          className={"slatepencil-min-w_0px slatepencil-flex_1 mdDown:slatepencil-flex-b_100%"}
        >
          <Input
            type="text"
            inputMode="email"
            autoComplete="off"
            aria-label="Email addresses"
            placeholder="asha@example.org, ravi@example.org"
            value={emails}
            onValueChange={(value) => {
              setEmails(value);
              if (error) setError(null);
            }}
          />
          {error ? (
            <Field.Error match role="alert">
              {error}
            </Field.Error>
          ) : null}
        </Field.Root>
        <div
          className={
            "slatepencil-w_130px slatepencil-min-w_130px mdDown:slatepencil-w_auto mdDown:slatepencil-min-w_0px mdDown:slatepencil-flex_1"
          }
        >
          <Select.Root
            value={role}
            onValueChange={(value) => setRole(String(value))}
            items={options}
          >
            <Select.Trigger aria-label="Role">
              <Select.Value>
                <span
                  className={
                    "slatepencil-d_flex slatepencil-min-w_0px slatepencil-ai_center slatepencil-gap_1"
                  }
                >
                  <chosen.icon size="var(--t-icon-size-md)" aria-hidden />
                  {chosen.label}
                </span>
              </Select.Value>
            </Select.Trigger>
            <Select.Popup>
              {options.map((option) => (
                <Select.Item
                  key={option.value}
                  value={option.value}
                  startIcon={<option.icon size="var(--t-icon-size-md)" />}
                >
                  {option.label}
                </Select.Item>
              ))}
            </Select.Popup>
          </Select.Root>
        </div>
        <Button
          type="submit"
          variant="solid"
          color="accent"
          loading={busy}
          disabled={splitEmails(emails).length === 0}
          startIcon={<IconSend />}
        >
          Invite
        </Button>
      </div>
    </form>
  );
}
