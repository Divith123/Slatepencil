import { useContext, useState } from "react";

import { Button } from "@repo/ui";

import { ApplicantFooterContext } from "../../admissions/_components/applicant/applicant-panel";
import { LogContactDialog } from "./log-contact-dialog";

/**
 * One action the inbox brings to every record: note that the family was reached. It lands on the
 * record itself, so the rest of the admissions screens see it without knowing this panel came
 * from the leads view.
 */
export function LeadActions() {
  const scope = useContext(ApplicantFooterContext);
  const [logging, setLogging] = useState(false);

  // Only ever rendered inside the panel footer, which always provides the record.
  if (!scope) return null;
  const { record, applicant } = scope;

  return (
    <>
      <Button size="sm" variant="outline" onClick={() => setLogging(true)}>
        Log contact
      </Button>
      <LogContactDialog
        open={logging}
        applicantId={applicant.id}
        onLogged={() => void record.refresh()}
        onClose={() => setLogging(false)}
      />
    </>
  );
}
