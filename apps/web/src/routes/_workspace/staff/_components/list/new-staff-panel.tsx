import { useState } from "react";

import { Checkbox, DatePicker, DetailSection, Field, Input, Form, Text } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { useFormState } from "@/routes/_components/forms/use-form-state";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { CATEGORIES, DEFAULT_ROLE, categoryLabel } from "../../_lib/format";
import { createStaff, type Created } from "../../_lib/staff-api";
import type { InviteRole, StaffCategory } from "../../_lib/types";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";

/**
 * A form for a new staff member, in the panel: the name is required, the rest can wait. Someone
 * who may invite can also let them sign in from here, so no one has to go looking for the members screen.
 */
export function NewStaffPanel({
  roles,
  canInvite,
  onCreated,
  onClose,
}: {
  roles: readonly InviteRole[];
  canInvite: boolean;
  onCreated: (created: Created) => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const terms = useTerms();
  const [firstName, setFirstName] = useState("");
  const [lastName, setLastName] = useState("");
  const [category, setCategory] = useState<StaffCategory>("teaching");
  const [designation, setDesignation] = useState("");
  const [department, setDepartment] = useState("");
  const [employeeId, setEmployeeId] = useState("");
  const [phone, setPhone] = useState("");
  const [email, setEmail] = useState("");
  const [joinedOn, setJoinedOn] = useState<string | null>(null);
  const [invite, setInvite] = useState(false);
  const [role, setRole] = useState<string | null>(null);
  const { busy, runBusy, error, setError, firstRef } = useFormState();

  // The role that usually goes with the work, until a different one is chosen.
  const chosenRole =
    roles.find((candidate) => candidate.id === (role ?? DEFAULT_ROLE[category]))?.id ??
    roles[0]?.id ??
    "";
  const described = roles.find((candidate) => candidate.id === chosenRole);
  const needsEmail = invite && email.trim() === "";

  async function submit() {
    if (firstName.trim() === "" || needsEmail) return;
    await runBusy(async () => {
      setError(null);
      try {
        onCreated(
          await createStaff(
            {
              firstName,
              lastName,
              category,
              designation,
              department,
              employeeId,
              phone,
              email,
              joinedOn,
            },
            invite ? { role: chosenRole } : undefined,
          ),
        );
      } catch (failure) {
        setError(
          failure instanceof Error ? failure.message : "The staff member could not be added.",
        );
      }
    });
  }

  return (
    <FormPanel
      formLayout="horizontal"
      title="New staff member"
      submitLabel={invite ? "Add and invite" : "Add staff member"}
      busy={busy}
      submitDisabled={firstName.trim() === "" || needsEmail}
      error={error}
      onSubmit={submit}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"}
      >
        <Form.Item field="staff-firstName" label="First name">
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
        <Form.Item field="staff-lastName" label="Last name">
          <Input
            autoComplete="off"
            aria-label="Last name"
            value={lastName}
            onValueChange={setLastName}
          />
        </Form.Item>
        <Form.Item field="staff-category" label="Type of work">
          <OptionSelect
            label="Type of work"
            value={category}
            options={CATEGORIES.map((value) => ({ value, label: categoryLabel(value, terms) }))}
            onChange={(next) => next && setCategory(next as StaffCategory)}
          />
        </Form.Item>
        <Form.Item field="staff-designation" label="Designation">
          <Input
            autoComplete="off"
            aria-label="Designation"
            placeholder={
              category === "teaching"
                ? `${terms.subjectExample.split(",")[0]?.trim() ?? ""} ${lower(terms.staff.one)}`.trim()
                : "Accountant"
            }
            value={designation}
            onValueChange={setDesignation}
          />
        </Form.Item>
        <Form.Item field="staff-department" label="Department">
          <Input
            autoComplete="off"
            aria-label="Department"
            value={department}
            onValueChange={setDepartment}
          />
        </Form.Item>
        <Form.Item field="staff-employeeId" label="Employee ID">
          <Input
            autoComplete="off"
            aria-label="Employee ID"
            value={employeeId}
            onValueChange={setEmployeeId}
          />
        </Form.Item>
        <Form.Item field="staff-joinedOn" label="Joined on">
          <DatePicker
            dateFormat={dateOrder}
            aria-label="Joining date"
            placeholder={datePlaceholder}
            value={joinedOn}
            onChange={setJoinedOn}
          />
        </Form.Item>
        <Form.Item field="staff-phone" label="Phone">
          <Input
            type="tel"
            autoComplete="off"
            aria-label="Phone"
            value={phone}
            onValueChange={setPhone}
          />
        </Form.Item>
        <Form.Item field="staff-email" label="Email">
          <Input
            type="email"
            autoComplete="off"
            aria-label="Email"
            value={email}
            onValueChange={setEmail}
          />
        </Form.Item>
      </div>

      {canInvite && roles.length > 0 ? (
        <DetailSection title="Sign-in">
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
            }
          >
            <Checkbox checked={invite} onCheckedChange={setInvite}>
              Email them an invitation to sign in
            </Checkbox>
            {invite ? (
              <>
                <Field.Root>
                  <Field.Label>What can they do?</Field.Label>
                  <OptionSelect
                    label="Role"
                    value={chosenRole}
                    options={roles.map((candidate) => ({
                      value: candidate.id,
                      label: candidate.label,
                    }))}
                    onChange={(next) => setRole(next)}
                  />
                </Field.Root>
                {described ? <Text color="tertiary">{described.description}</Text> : null}
                {needsEmail ? (
                  <Text color="danger" role="alert">
                    Add their email address above to send the invitation.
                  </Text>
                ) : null}
              </>
            ) : (
              <Text color="tertiary">You can also do this later from their record.</Text>
            )}
          </div>
        </DetailSection>
      ) : null}
    </FormPanel>
  );
}
