import { useState } from "react";

import { DatePicker, Input, Form } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { useFormState } from "@/routes/_components/forms/use-form-state";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { createStudent } from "../../_lib/students-api";
import type { Student } from "../../_lib/types";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";
import type { SchoolClass } from "@/lib/directory/classes";
import { GENDER_LABELS, type Gender } from "@/lib/directory/students";

const GENDERS = Object.keys(GENDER_LABELS) as Gender[];

/** A form for a new student, in the panel: the name is required, the rest can wait. */
export function NewStudentPanel({
  classes,
  onCreated,
  onClose,
}: {
  classes: SchoolClass[];
  onCreated: (student: Student) => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const terms = useTerms();
  const [firstName, setFirstName] = useState("");
  const [lastName, setLastName] = useState("");
  const [admissionNumber, setAdmissionNumber] = useState("");
  const [gender, setGender] = useState<string | null>(null);
  const [dateOfBirth, setDateOfBirth] = useState<string | null>(null);
  const [classId, setClassId] = useState<string | null>(null);
  const [sectionId, setSectionId] = useState<string | null>(null);
  const { busy, runBusy, error, setError, firstRef } = useFormState();

  const sections = classes.find((item) => item.id === classId)?.sections ?? [];

  async function submit() {
    if (firstName.trim() === "") return;
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(
          await createStudent({
            firstName,
            lastName,
            admissionNumber,
            gender,
            dateOfBirth,
            classId,
            sectionId,
          }),
        );
      } catch (failure) {
        setError(
          failure instanceof Error
            ? failure.message
            : `The ${lower(terms.person.one)} could not be added.`,
        );
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title={`New ${lower(terms.person.one)}`}
      submitLabel={`Add ${lower(terms.person.one)}`}
      busy={busy}
      submitDisabled={firstName.trim() === ""}
      onSubmit={submit}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Form.Item
          field="student-firstName"
          label="First name"
          validateStatus={error ? "error" : undefined}
          help={error}
        >
          <Input
            ref={firstRef}

            autoComplete="off"
            aria-label="First name"
            value={firstName}
            onValueChange={(next) => {
              setFirstName(next);
              if (error) setError(null);
            }}
          />
        </Form.Item>
        <Form.Item field="student-lastName" label="Last name">
          <Input
            autoComplete="off"
            aria-label="Last name"
            value={lastName}
            onValueChange={setLastName}
          />
        </Form.Item>
        <Form.Item field="student-admissionNumber" label={terms.idNumber}>
          <Input
            autoComplete="off"
            aria-label={terms.idNumber}
            value={admissionNumber}
            onValueChange={setAdmissionNumber}
          />
        </Form.Item>
        <Form.Item field="student-gender" label="Gender">
          <OptionSelect
            label="Gender"
            value={gender}
            noneLabel="Not set"
            options={GENDERS.map((value) => ({ value, label: GENDER_LABELS[value] }))}
            onChange={setGender}
          />
        </Form.Item>
        <Form.Item field="student-dateOfBirth" label="Date of birth">
          <DatePicker
            dateFormat={dateOrder}
            aria-label="Date of birth"
            placeholder={datePlaceholder}
            value={dateOfBirth}
            onChange={setDateOfBirth}
          />
        </Form.Item>
        <Form.Item field="student-classId" label={terms.group.one}>
          <OptionSelect
            label={terms.group.one}
            value={classId}
            noneLabel={`No ${lower(terms.group.one)}`}
            options={classes.map((item) => ({ value: item.id, label: item.name }))}
            onChange={(next) => {
              setClassId(next);
              setSectionId(null);
            }}
          />
        </Form.Item>
        <Form.Item field="student-sectionId" label={terms.section.one}>
          <OptionSelect
            label={terms.section.one}
            value={sectionId}
            noneLabel={`No ${lower(terms.section.one)}`}
            disabled={classId === null}
            options={sections.map((section) => ({ value: section.id, label: section.name }))}
            onChange={setSectionId}
          />
        </Form.Item>
      </div>
    </FormPanel>
  );
}
