import { useTerms } from "@/lib/institution/terms-context";
import type { NoticeAudience } from "./types";

/** The names of who a notice is for, in this institution's words: guardians are "emergency contacts" at a university. */
export function useAudienceLabels(): Record<NoticeAudience, string> {
  const terms = useTerms();
  return { all: "Everyone", guardians: terms.guardian.many, staff: "Staff" };
}
