import { useState, type MouseEvent } from "react";

import { LEGAL_DOCS, type LegalDocKey } from "../../_lib/legal-docs";
import { Button, Checkbox, Dialog, Heading, Link, Text } from "@repo/ui";

export interface LegalAgreementProps {
  lead: string;
}

export function LegalAgreement({ lead }: LegalAgreementProps) {
  const { openDoc, dialog } = useLegalDialog();

  return (
    <>
      {lead}{" "}
      <Link href="#terms" underline="always" aria-haspopup="dialog" onClick={openDoc("terms")}>
        Terms of Service
      </Link>{" "}
      and{" "}
      <Link href="#privacy" underline="always" aria-haspopup="dialog" onClick={openDoc("privacy")}>
        Privacy Policy
      </Link>
      .{dialog}
    </>
  );
}

export interface ConsentCheckboxProps {
  lead: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}

export function ConsentCheckbox({ lead, checked, onChange }: ConsentCheckboxProps) {
  const { openDoc, dialog } = useLegalDialog();

  return (
    <>
      {/* The links sit beside the box, not inside it: a control cannot hold other controls, and
          screen readers lose the links when it does. The box is named for the whole sentence. */}
      <div className={"slatepencil-d_flex slatepencil-ai_flex-start slatepencil-gap_1"}>
        <Checkbox
          size="md"
          variant="soft"
          className={"slatepencil-ms_-1.5"}
          aria-label={`${lead} Terms of Service and Privacy Policy`}
          checked={checked}
          onCheckedChange={onChange}
        />
        <Text color="secondary" className={"slatepencil-pt_1"}>
          {lead}{" "}
          <Link href="#terms" underline="always" aria-haspopup="dialog" onClick={openDoc("terms")}>
            Terms of Service
          </Link>{" "}
          and{" "}
          <Link
            href="#privacy"
            underline="always"
            aria-haspopup="dialog"
            onClick={openDoc("privacy")}
          >
            Privacy Policy
          </Link>
          .
        </Text>
      </div>
      {dialog}
    </>
  );
}

function useLegalDialog() {
  const [doc, setDoc] = useState<LegalDocKey | null>(null);

  const openDoc = (key: LegalDocKey) => (event: MouseEvent<HTMLAnchorElement>) => {
    event.preventDefault();
    setDoc(key);
  };

  return { openDoc, dialog: doc ? <LegalDialog doc={doc} onClose={() => setDoc(null)} /> : null };
}

function LegalDialog({ doc, onClose }: { doc: LegalDocKey; onClose: () => void }) {
  const content = LEGAL_DOCS[doc];

  return (
    <Dialog.Root open onOpenChange={(next) => !next && onClose()} disablePointerDismissal>
      <Dialog.Popup size="md" className={"slatepencil-max-w_calc(100vw_-_32px)"}>
        <Dialog.Header>
          <Dialog.Title>{content.title}</Dialog.Title>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-max-h_45vh slatepencil-ov-y_auto slatepencil-ovs-b_contain"}>
            <Text color="secondary" className={"slatepencil-d_block"}>
              {content.updated}
            </Text>
            {content.sections.map((section) => (
              <div key={section.heading} className={"slatepencil-mt_4"}>
                <Heading level={5}>{section.heading}</Heading>
                <Text color="secondary" className={"slatepencil-d_block"}>
                  {section.body}
                </Text>
              </div>
            ))}
          </div>

          <div className={"slatepencil-mt_4 slatepencil-d_flex slatepencil-jc_flex-end"}>
            <Button type="button" variant="solid" color="accent" onClick={onClose}>
              Close
            </Button>
          </div>
        </Dialog.Body>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
