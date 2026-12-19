import { useEffect, useState } from "react";
import type { CertificateDetailDto, CertificateTemplateDto } from "@/lib/domain/certificates";
import { requestLabel, type RequestDetailDto } from "@/lib/domain/requests";
import { Field, InlineBanner, Input, Link, Text, Textarea } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { StudentField } from "@/routes/_components/forms/fields/student-field";
import { useBusy } from "@/lib/ui/busy";
import { fetchStudent } from "../../students/_lib/students-api";
import { summaryOf } from "../../students/_lib/types";
import { prepareCertificate } from "../_lib/certificates-api";
import { kindLabel } from "../_lib/presentation";
import type { StudentSummary } from "@/lib/directory/students";

/**
 * Prepares a draft: the template, the person it is for, and the words the person preparing it
 * adds. Nothing is numbered or fixed yet; that happens when someone who signs issues it.
 */
export function PreparePanel({
  templates,
  request,
  studentId,
  canManageTemplates,
  onPrepared,
  onClose,
}: {
  templates: CertificateTemplateDto[];
  /** The request it answers, when the register was opened from one. */
  request: RequestDetailDto | null;
  /** The person it is for, when the register was opened from their record or a request. */
  studentId: string | null;
  canManageTemplates: boolean;
  onPrepared: (certificate: CertificateDetailDto) => void;
  onClose: () => void;
}) {
  const [templateId, setTemplateId] = useState<string | null>(
    templates.length === 1 ? (templates[0]?.id ?? null) : null,
  );
  const [picked, setPicked] = useState<StudentSummary | null>(null);
  const [purpose, setPurpose] = useState("");
  const [remarks, setRemarks] = useState("");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!studentId) return;
    let current = true;
    fetchStudent(studentId)
      .then((found) => {
        if (current) setPicked(summaryOf(found));
      })
      .catch(() => undefined);
    return () => {
      current = false;
    };
  }, [studentId]);

  async function save() {
    if (!templateId || !picked) return;
    await runBusy(async () => {
      setError(null);
      try {
        onPrepared(
          await prepareCertificate({
            templateId,
            studentId: picked.id,
            requestId: request?.id,
            purpose,
            remarks,
          }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The draft could not be prepared.");
      }
    });
  }

  return (
    <FormPanel
      title="Prepare certificate"
      submitLabel="Prepare draft"
      busy={busy}
      submitDisabled={templateId === null || picked === null}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        {request ? (
          <Text color="secondary">{`For ${requestLabel(request.number)}: ${request.subject}`}</Text>
        ) : null}
        {templates.length === 0 ? (
          <InlineBanner status="warning" placement="embedded">
            {canManageTemplates ? (
              <>
                There is no template to prepare from yet.{" "}
                <Link href="/settings/certificates">Add one in Settings</Link>
              </>
            ) : (
              "There is no template to prepare from yet. An administrator adds them in Settings."
            )}
          </InlineBanner>
        ) : null}
        <Field.Root>
          <Field.Label htmlFor="certificate-template">Template</Field.Label>
          <OptionSelect
            id="certificate-template"
            value={templateId}
            placeholder="Choose a template"
            options={templates.map((one) => ({
              value: one.id,
              label: `${one.name} (${kindLabel(one.kind).toLowerCase()})`,
            }))}
            onChange={setTemplateId}
          />
        </Field.Root>
        <StudentField id="certificate-student" value={picked} onChange={setPicked} />
        <Field.Root>
          <Field.Label htmlFor="certificate-purpose">Purpose or reason</Field.Label>
          <Input
            id="certificate-purpose"
            value={purpose}
            onValueChange={setPurpose}
            maxLength={300}
            autoComplete="off"
          />
          <Field.Description>
            What it is needed for, or for a transfer certificate the reason for leaving.
          </Field.Description>
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="certificate-remarks">Remarks</Field.Label>
          <Textarea
            id="certificate-remarks"
            value={remarks}
            onValueChange={setRemarks}
            resize="auto"
            maxRows={8}
            maxLength={2000}
          />
          <Field.Description>Printed as written, or left out when empty.</Field.Description>
        </Field.Root>
      </div>
    </FormPanel>
  );
}
