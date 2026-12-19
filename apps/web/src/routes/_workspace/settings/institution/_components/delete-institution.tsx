import { useState } from "react";

import { Button, Section } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { TypeToConfirm } from "@/routes/_components/dialogs/type-to-confirm";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { noteWorkspaceChanged } from "@/lib/workspace/switch";
import { deleteInstitution } from "../_lib/institution-api";
import { useBusy } from "@/lib/ui/busy";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";

/**
 * The one thing here that cannot be taken back. It says what goes, and asks for the institution's
 * name to be typed, so it is never one click away from an accident.
 */
export function DeleteInstitution({ name }: { name: string }) {
  const terms = useTerms();
  const fail = useFailureToast();
  const [asking, setAsking] = useState(false);
  const [typed, setTyped] = useState("");
  const [busy, runBusy] = useBusy();

  async function remove() {
    await runBusy(async () => {
      try {
        await deleteInstitution(typed);
        // Pages remember the institution they last drew; without this they would draw the deleted one.
        noteWorkspaceChanged();
        // A full load, so everything is drawn again for whichever institution the person is left with.
        window.location.assign("/dashboard");
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <Section.Root>
      <Section.Header
        title="Delete this institution"
        description={`This removes ${name} and everything in it: its people, fees, attendance, ${lower(terms.modules.timetable)}, ${lower(terms.notice.many)}, files and who has access. It cannot be undone.`}
      />
      <div className={"slatepencil-d_flex slatepencil-gap_2"}>
        <Button
          size="sm"
          type="button"
          variant="outline"
          color="danger"
          onClick={() => {
            setTyped("");
            setAsking(true);
          }}
        >
          Delete {name}
        </Button>
      </div>
      <ConfirmDialog
        open={asking}
        title={`Delete ${name}?`}
        body={
          <TypeToConfirm
            explain="Everything in it goes, for everyone who works there. Type the name to confirm."
            name={name}
            typed={typed}
            onType={setTyped}
            label="Type the institution's name to confirm"
          />
        }
        confirmLabel="Delete for good"
        tone="danger"
        busy={busy}
        confirmDisabled={typed.trim() !== name}
        onConfirm={() => void remove()}
        onCancel={() => setAsking(false)}
      />
    </Section.Root>
  );
}
