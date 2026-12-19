import { useEffect, useState } from "react";

import { useToast } from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  cancelStaffInvitation,
  fetchStaffMember,
  inviteStaff,
  updateStaff,
  type StaffInput,
} from "./staff-api";
import type { StaffMember } from "./types";

/**
 * One staff member as the panel and the page both show them: loaded, with every change that can
 * be made to them, and whether they can sign in. Whoever shows the list learns of a change through
 * `onChanged`.
 */
export function useStaffRecord(staffId: string, onChanged?: (member: StaffMember) => void) {
  const [member, setMember] = useState<StaffMember | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const fail = useFailureToast();
  const { enqueueToast } = useToast();

  useEffect(() => {
    let current = true;
    setMember(null);
    setFailed(null);
    fetchStaffMember(staffId)
      .then((loaded) => {
        if (current) setMember(loaded);
      })
      .catch((failure: unknown) => {
        if (current) {
          setFailed(
            failure instanceof Error ? failure.message : "The staff member could not be loaded.",
          );
        }
      });
    return () => {
      current = false;
    };
  }, [staffId]);

  async function apply(action: () => Promise<StaffMember>) {
    const next = await action();
    setMember(next);
    onChanged?.(next);
    return next;
  }

  return {
    member,
    failed,
    fail,
    change: (changes: StaffInput) =>
      apply(() => updateStaff(staffId, changes)).then(() => undefined),
    async invite(role: string) {
      const next = await apply(() => inviteStaff(staffId, role));
      enqueueToast({
        variant: "success",
        children: `Invitation sent to ${next.email}`,
        duration: 4000,
      });
    },
    async cancelInvitation() {
      await apply(() => cancelStaffInvitation(staffId));
    },
  };
}

export type StaffRecord = ReturnType<typeof useStaffRecord>;
