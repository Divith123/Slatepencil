import { useEffect, useState } from "react";

import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  addPaper,
  enrollApplicant,
  fetchApplicant,
  moveApplicant,
  removePaper,
  setPaper,
  updateApplicant,
  type ApplicantInput,
} from "./admissions-api";
import type { Applicant, ApplicantStage, PaperStatus } from "./types";

/**
 * One applicant as the panel and the page both show them: loaded, with every change that can be
 * made to them. Whoever shows the list learns of a change through `onChanged`. The server decides
 * what is allowed; a refusal comes back as a message and is shown, never worked around.
 */
export function useApplicantRecord(
  applicantId: string,
  onChanged?: (applicant: Applicant) => void,
) {
  const [applicant, setApplicant] = useState<Applicant | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const fail = useFailureToast();

  useEffect(() => {
    let current = true;
    setApplicant(null);
    setFailed(null);
    fetchApplicant(applicantId)
      .then((loaded) => {
        if (current) setApplicant(loaded);
      })
      .catch((failure: unknown) => {
        if (current) {
          setFailed(
            failure instanceof Error ? failure.message : "The applicant could not be loaded.",
          );
        }
      });
    return () => {
      current = false;
    };
  }, [applicantId]);

  async function apply(action: () => Promise<Applicant>) {
    const next = await action();
    setApplicant(next);
    onChanged?.(next);
    return next;
  }

  return {
    applicant,
    failed,
    fail,
    /** Reads them again after something outside the record changed them, such as a logged contact. */
    refresh: () => apply(() => fetchApplicant(applicantId)).then(() => undefined),
    change: (changes: ApplicantInput) =>
      apply(() => updateApplicant(applicantId, changes)).then(() => undefined),
    move: (to: ApplicantStage, extra?: { reason?: string; sectionId?: string }) =>
      apply(() => moveApplicant(applicantId, to, extra)).then(() => undefined),
    paper: (paperId: string, status: PaperStatus) =>
      apply(() => setPaper(applicantId, paperId, status)).then(() => undefined),
    addPaper: (name: string) => apply(() => addPaper(applicantId, name)).then(() => undefined),
    removePaper: (paperId: string) =>
      apply(() => removePaper(applicantId, paperId)).then(() => undefined),
    /** Makes them a student; resolves to the new student's id. */
    async enroll(admissionNumber: string) {
      const { applicant: enrolled, studentId } = await enrollApplicant(
        applicantId,
        admissionNumber,
      );
      setApplicant(enrolled);
      onChanged?.(enrolled);
      return studentId;
    },
  };
}

export type ApplicantRecord = ReturnType<typeof useApplicantRecord>;
