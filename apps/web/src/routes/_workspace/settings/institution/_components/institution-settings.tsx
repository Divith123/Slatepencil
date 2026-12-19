import { useMemo, useState } from "react";
import { useRouter } from "@/lib/nav";

import { Button, CheckboxGroup, Input, Section, SettingsRow, TimePicker, useToast } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { AuthField } from "@/routes/_auth/_components/fields/auth-field";
import { RegistrationFields } from "@/routes/onboarding/_components/shared/fields/registration-fields";
import type {
  ConfigurationForm,
  IdentityForm,
  InstitutionForm,
  LocationForm,
  PeopleForm,
} from "@/routes/onboarding/_components/types";
import { validateStep } from "@/routes/onboarding/_lib/institution/institution-form";
import { SATURDAY_RULES, WEEK_DAYS } from "@/routes/onboarding/_lib/institution/options";
import { restoreForm, updateWorkspace } from "@/routes/onboarding/_lib/institution/workspace-api";
import type { ErrorMap } from "@/routes/onboarding/_lib/institution/validation";
import { describeInstitution } from "@/lib/institution";
import { noteWorkspaceChanged } from "@/lib/workspace/switch";
import { SettingsPage } from "../../_components/settings-page";
import { DeleteInstitution } from "./delete-institution";
import { useBusy } from "@/lib/ui/busy";
import { useTerms } from "@/lib/institution/terms-context";
import { lower, type Terms } from "@/lib/institution/terms";

const DAY_OPTIONS = WEEK_DAYS.map((day) => ({ label: day.label, value: day.id }));

/** The people to contact; the head is named as this institution names its head. */
const contactsFor = (
  terms: Terms,
): { key: keyof PeopleForm; label: string; placeholder: string }[] => [
  { key: "principalName", label: terms.head.one, placeholder: "Dr. Anita Rao" },
  { key: "correspondentName", label: "Correspondent or director", placeholder: "R. Menon" },
  { key: "adminContact", label: "Admin contact", placeholder: "Email or phone" },
  { key: "financeContact", label: "Finance contact", placeholder: "Optional" },
  { key: "phone", label: "Phone number", placeholder: "98765 43210" },
  { key: "email", label: "Email", placeholder: "office@school.edu" },
  { key: "website", label: "Website", placeholder: "school.edu" },
];

const ADDRESS: { key: keyof LocationForm; label: string; placeholder: string }[] = [
  { key: "address", label: "Street address", placeholder: "12 Park Road" },
  { key: "city", label: "City", placeholder: "Pune" },
  { key: "state", label: "State or province", placeholder: "Maharashtra" },
  { key: "pinCode", label: "Postal code", placeholder: "411001" },
];

/** What the wizard checks at its details, address, people and school-day steps, all at once. */
function problemsIn(form: InstitutionForm): ErrorMap {
  const found: ErrorMap = {};
  for (const step of [3, 4, 5, 6]) Object.assign(found, validateStep(step, form).errors);
  return found;
}

/** One line of text with its label and, when it is wrong, the reason. */
function TextField({
  id,
  label,
  value,
  placeholder,
  error,
  required,
  onChange,
}: {
  id: string;
  label: string;
  value: string;
  placeholder: string;
  error?: string;
  required?: boolean;
  onChange: (value: string) => void;
}) {
  return (
    <AuthField id={id} label={label} error={error} required={required}>
      <Input
        id={id}
        value={value}
        onValueChange={onChange}
        placeholder={placeholder}
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? `${id}-error` : undefined}
      />
    </AuthField>
  );
}

/**
 * Where the institution that was set up can be changed after the fact, in the same words and with
 * the same checks as the screens that set it up. Only its owner gets here.
 */
export function InstitutionSettings({ saved }: { saved: Record<string, unknown> }) {
  const router = useRouter();
  const { enqueueToast } = useToast();
  const terms = useTerms();
  const initial = useMemo(() => restoreForm(saved), [saved]);
  const [form, setForm] = useState<InstitutionForm>(initial);
  // Nothing is flagged until a save has been tried; after that the flags follow the fields, so a
  // problem clears the moment it is fixed.
  const [tried, setTried] = useState(false);
  const [busy, runBusy] = useBusy();

  const problems = useMemo(() => problemsIn(form), [form]);
  const shown: ErrorMap = tried ? problems : {};
  const changed = JSON.stringify(form) !== JSON.stringify(initial);
  const { identity, location, people, configuration } = form;

  const editIdentity = (patch: Partial<IdentityForm>) =>
    setForm((previous) => ({ ...previous, identity: { ...previous.identity, ...patch } }));
  const editPeople = (patch: Partial<PeopleForm>) =>
    setForm((previous) => ({ ...previous, people: { ...previous.people, ...patch } }));
  const editLocation = (patch: Partial<LocationForm>) =>
    setForm((previous) => ({ ...previous, location: { ...previous.location, ...patch } }));
  const editWeek = (patch: Partial<ConfigurationForm>) =>
    setForm((previous) => ({
      ...previous,
      configuration: { ...previous.configuration, ...patch },
    }));

  async function save() {
    if (Object.keys(problems).length > 0) {
      setTried(true);
      enqueueToast({
        variant: "error",
        children: "Some details need fixing before they can be saved.",
        duration: 4000,
      });
      return;
    }
    await runBusy(async () => {
      const outcome = await updateWorkspace(form);
      if (outcome.status !== "ok") {
        enqueueToast({
          variant: "error",
          children:
            outcome.status === "failed" ? outcome.message : "Sign in again to save your changes.",
          duration: 5000,
        });
        return;
      }
      // Pages drawn on the server remember the old name for a moment unless told otherwise.
      noteWorkspaceChanged();
      router.refresh();
      enqueueToast({ variant: "success", children: "Saved", duration: 2500 });
    });
  }

  const saturday = configuration.workingWeek.includes("sat");

  return (
    <SettingsPage
      title="Institution"
      description={`${describeInstitution(identity.type ?? undefined, identity.kind)} in ${location.city ? `${location.city}, ` : ""}${location.country}`}
    >
      <Section.Root>
        <Section.Header
          title="Name"
          description={`How it appears across Slatepencil, and on what ${lower(terms.parent.many)} receive.`}
        />
        <TextField
          id="institution-name"
          label="Institution name"
          required
          value={identity.name}
          placeholder={`e.g. Greenwood ${terms.institution.one}`}
          error={shown.name}
          onChange={(name) => editIdentity({ name })}
        />
        <TextField
          id="institution-code"
          label="Institution code"
          required
          value={identity.code}
          placeholder="e.g. ACME-001"
          error={shown.code}
          onChange={(code) => editIdentity({ code })}
        />
      </Section.Root>

      <Section.Root>
        <Section.Header
          title="Registration"
          description="What it is registered as, in the words of its type and country."
        />
        <RegistrationFields
          identity={identity}
          countryCode={location.countryCode}
          errors={shown}
          onChange={editIdentity}
        />
      </Section.Root>

      <Section.Root>
        <Section.Header title="Who to contact" />
        <div
          className={
            "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_4 sm:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr))"
          }
        >
          {contactsFor(terms).map((contact) => (
            <TextField
              key={contact.key}
              id={contact.key}
              label={contact.label}
              required={contact.key === "adminContact"}
              value={people[contact.key]}
              placeholder={contact.placeholder}
              error={shown[contact.key]}
              onChange={(next) => editPeople({ [contact.key]: next })}
            />
          ))}
        </div>
      </Section.Root>

      <Section.Root>
        <Section.Header title="Address" description={`Country: ${location.country}`} />
        <div
          className={
            "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_4 sm:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr))"
          }
        >
          {ADDRESS.map((part) => (
            <TextField
              key={part.key}
              id={part.key}
              label={part.label}
              value={String(location[part.key] ?? "")}
              placeholder={part.placeholder}
              error={shown[part.key]}
              onChange={(next) =>
                // A changed postal code has not been looked up, so what was known about it is gone.
                editLocation(
                  part.key === "pinCode"
                    ? { pinCode: next, postalExists: null }
                    : { [part.key]: next },
                )
              }
            />
          ))}
        </div>
      </Section.Root>

      <Section.Root>
        <Section.Header
          title={`The ${lower(terms.institution.one)} day`}
          description="The days and hours the timetable starts from."
        />
        <AuthField id="workingWeek" label="Working days" error={shown.workingWeek} required>
          <CheckboxGroup
            aria-label="Working days"
            options={DAY_OPTIONS}
            value={configuration.workingWeek}
            onValueChange={(next) =>
              editWeek({ workingWeek: next as ConfigurationForm["workingWeek"] })
            }
          />
        </AuthField>
        {saturday ? (
          <AuthField id="saturdayOff" label="Saturday schedule" error={shown.saturdayOff}>
            <OptionSelect
              id="saturdayOff"
              size="md"
              value={configuration.saturdayOff}
              options={SATURDAY_RULES}
              onChange={(next) =>
                editWeek({ saturdayOff: (next ?? "none") as ConfigurationForm["saturdayOff"] })
              }
            />
          </AuthField>
        ) : null}
        <div
          className={
            "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_4 sm:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr))"
          }
        >
          <AuthField id="startTime" label="Start time" error={shown.startTime} required>
            <TimePicker
              id="startTime"
              value={configuration.startTime}
              onChange={(next) => editWeek({ startTime: next ?? "" })}
              invalid={Boolean(shown.startTime)}
            />
          </AuthField>
          <AuthField id="endTime" label="End time" error={shown.endTime} required>
            <TimePicker
              id="endTime"
              value={configuration.endTime}
              onChange={(next) => editWeek({ endTime: next ?? "" })}
              invalid={Boolean(shown.endTime)}
            />
          </AuthField>
        </div>
      </Section.Root>

      <Section.Root>
        <Section.Header
          title="Absence alerts"
          description={`An email goes to ${lower(terms.guardian.many)} the day their child is marked absent in a register.`}
        />
        <SettingsRow
          checked={configuration.absenceAlerts}
          onCheckedChange={(next) => editWeek({ absenceAlerts: next })}
          description="Only sent once the mark is saved, and only for whole-day registers."
        >
          Email absence alerts
        </SettingsRow>
      </Section.Root>

      <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3"}>
        {changed ? (
          <Button type="button" disabled={busy} onClick={() => setForm(initial)}>
            Undo changes
          </Button>
        ) : null}
        <Button
          type="button"
          variant="solid"
          color="accent"
          loading={busy}
          disabled={!changed}
          onClick={() => void save()}
        >
          Save changes
        </Button>
      </div>

      <DeleteInstitution name={initial.identity.name} />
    </SettingsPage>
  );
}
