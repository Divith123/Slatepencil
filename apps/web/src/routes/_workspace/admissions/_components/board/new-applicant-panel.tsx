import { useEffect, useState } from "react";
import { Link } from "@/lib/nav";

import { Button, InlineBanner, Input, Form } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useFormState } from "@/routes/_components/forms/use-form-state";
import { useTerms } from "@/lib/institution/terms-context";
import { createApplicant, fetchLeadMatches } from "../../_lib/admissions-api";
import { SOURCES, SOURCE_LABELS, STAGE_LABELS } from "../../_lib/format";
import type { Applicant, LeadMatch } from "../../_lib/types";
import { useFormatDate } from "@/lib/time/date-format-context";
import type { SchoolClass } from "@/lib/directory/classes";

/** A form for a new enquiry, in the panel: a name and a way to reach the family are the minimum. */
export function NewApplicantPanel({
  classes,
  onCreated,
  onClose,
}: {
  classes: SchoolClass[];
  onCreated: (applicant: Applicant) => void;
  onClose: () => void;
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const [firstName, setFirstName] = useState("");
  const [lastName, setLastName] = useState("");
  const [guardianName, setGuardianName] = useState("");
  const [phone, setPhone] = useState("");
  const [email, setEmail] = useState("");
  const [classId, setClassId] = useState<string | null>(null);
  const [source, setSource] = useState<string | null>("walk-in");
  const [matches, setMatches] = useState<LeadMatch[]>([]);
  const { busy, runBusy, error, setError, firstRef } = useFormState();

  // Families are asked for by their number or address, once typing pauses. The answer is a hint
  // beside the form, never a block: someone may still record a second enquiry on purpose.
  useEffect(() => {
    if (phone.trim() === "" && email.trim() === "") {
      setMatches([]);
      return;
    }
    const asked = new AbortController();
    const timer = setTimeout(() => {
      fetchLeadMatches(phone, email, asked.signal)
        .then((found) => {
          if (!asked.signal.aborted) setMatches(found);
        })
        .catch(() => {
          if (!asked.signal.aborted) setMatches([]);
        });
    }, 400);
    return () => {
      clearTimeout(timer);
      asked.abort();
    };
  }, [phone, email]);

  async function submit() {
    if (firstName.trim() === "") return;
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(
          await createApplicant({
            firstName,
            lastName,
            guardianName,
            phone,
            email,
            classId,
            source: source ?? "walk-in",
          }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The enquiry could not be recorded.");
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title="New enquiry"
      submitLabel="Record enquiry"
      busy={busy}
      submitDisabled={firstName.trim() === ""}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      {matches.length > 0 ? (
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-pb_2"
          }
        >
          <InlineBanner status="warning" layout="compact" placement="embedded">
            This contact detail may already belong to a family on file.
          </InlineBanner>
          <ul
            className={
              "slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-gap_1 slatepencil-pl_0"
            }
          >
            {matches.map((match) => (
              <li key={match.id}>
                <Button variant="link" render={<Link href={`/admissions/${match.id}`} />}>
                  {`${match.name} · ${STAGE_LABELS[match.stage]} · ${formatDate(match.enquiredOn)}`}
                </Button>
              </li>
            ))}
          </ul>
        </div>
      ) : null}
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Form.Item field="applicant-firstName" label="First name">
          <Input
            ref={firstRef}
            aria-label="First name"
            value={firstName}
            onValueChange={setFirstName}
            maxLength={80}
          />
        </Form.Item>
        <Form.Item field="applicant-lastName" label="Last name">
          <Input
            aria-label="Last name"
            value={lastName}
            onValueChange={setLastName}
            maxLength={80}
          />
        </Form.Item>
        <Form.Item field="applicant-guardianName" label={`${terms.guardian.one} name`}>
          <Input
            aria-label={`${terms.guardian.one} name`}
            value={guardianName}
            onValueChange={setGuardianName}
            maxLength={120}
          />
        </Form.Item>
        <Form.Item field="applicant-phone" label="Phone">
          <Input
            aria-label="Phone"
            type="tel"
            inputMode="tel"
            value={phone}
            onValueChange={setPhone}
          />
        </Form.Item>
        <Form.Item field="applicant-email" label="Email">
          <Input
            aria-label="Email"
            type="email"
            inputMode="email"
            value={email}
            onValueChange={setEmail}
          />
        </Form.Item>
        <Form.Item field="applicant-classId" label={`${terms.group.one} applied for`}>
          <OptionSelect
            label={`${terms.group.one} applied for`}
            value={classId}
            noneLabel={`Not chosen yet`}
            options={classes.map((item) => ({ value: item.id, label: item.name }))}
            onChange={setClassId}
          />
        </Form.Item>
        <Form.Item field="applicant-source" label="How they found us">
          <OptionSelect
            label="How they found us"
            value={source}
            options={SOURCES.map((value) => ({ value, label: SOURCE_LABELS[value] }))}
            onChange={setSource}
          />
        </Form.Item>
      </div>
    </FormPanel>
  );
}
