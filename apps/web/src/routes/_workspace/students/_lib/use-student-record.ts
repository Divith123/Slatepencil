import { useEffect, useState } from "react";

import { useToast } from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { fetchPortalAccess, inviteGuardian, revokeGuardian, type PortalStatus } from "./portal-api";
import {
  addGuardian,
  fetchStudent,
  removeGuardian,
  updateGuardian,
  updateStudent,
  type GuardianInput,
  type StudentInput,
} from "./students-api";
import { summaryOf, type Student } from "./types";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import type { StudentSummary } from "@/lib/directory/students";

/**
 * One student as the panel and the page both show them: loaded, with their guardians and where each
 * stands with the parent portal, and every change that can be made to them from there. Whoever
 * shows the list learns of a change through `onChanged`.
 */
export function useStudentRecord(studentId: string, onChanged?: (student: StudentSummary) => void) {
  const terms = useTerms();
  const [student, setStudent] = useState<Student | null>(null);
  const [portal, setPortal] = useState<Record<string, PortalStatus>>({});
  const [failed, setFailed] = useState<string | null>(null);
  const fail = useFailureToast();
  const { enqueueToast } = useToast();

  useEffect(() => {
    let current = true;
    setStudent(null);
    setPortal({});
    setFailed(null);
    fetchStudent(studentId)
      .then((loaded) => {
        if (current) setStudent(loaded);
      })
      .catch((failure: unknown) => {
        if (current) {
          setFailed(
            failure instanceof Error
              ? failure.message
              : `The ${lower(terms.person.one)} could not be loaded.`,
          );
        }
      });
    // The portal's state is a side note to the record: if it cannot be read the guardians still show.
    fetchPortalAccess(studentId)
      .then((loaded) => {
        if (current) setPortal(loaded);
      })
      .catch(() => undefined);
    return () => {
      current = false;
    };
  }, [studentId, terms.person.one]);

  async function apply(action: () => Promise<Student>) {
    const next = await action();
    setStudent(next);
    onChanged?.(summaryOf(next));
  }

  const refreshPortal = () => fetchPortalAccess(studentId).then(setPortal);

  /** A guardian's address is what links them to the portal, so any change to guardians may change their access. */
  async function changeGuardians(action: () => Promise<Student>) {
    await apply(action);
    await refreshPortal().catch(() => undefined);
  }

  return {
    student,
    portal,
    failed,
    fail,
    change: (changes: StudentInput) => apply(() => updateStudent(studentId, changes)),
    addGuardian: (input: GuardianInput) => changeGuardians(() => addGuardian(studentId, input)),
    updateGuardian: (id: string, input: GuardianInput) =>
      changeGuardians(() => updateGuardian(id, input)),
    removeGuardian: (id: string) => changeGuardians(() => removeGuardian(id)),
    async invite(guardianId: string) {
      const target = student?.guardians.find((item) => item.id === guardianId);
      await inviteGuardian(guardianId);
      enqueueToast({
        variant: "success",
        children: `Invitation sent to ${target?.email ?? "the guardian"}`,
        duration: 4000,
      });
      await refreshPortal();
    },
    async revoke(guardianId: string) {
      await revokeGuardian(guardianId);
      await refreshPortal();
    },
  };
}

export type StudentRecord = ReturnType<typeof useStudentRecord>;
