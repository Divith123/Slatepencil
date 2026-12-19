import { useState } from "react";

import { Button, DetailSection, IconButton, IconPlus, IconTrash, Input, Text } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { PAPER_LABELS } from "../../_lib/format";
import type { ApplicantRecord } from "../../_lib/use-applicant-record";
import type { Applicant, PaperStatus } from "../../_lib/types";
import { useBusy } from "@/lib/ui/busy";

const OPTIONS = (Object.keys(PAPER_LABELS) as PaperStatus[]).map((value) => ({
  value,
  label: PAPER_LABELS[value],
}));

/**
 * The papers the family has to bring, and whether each has come and been checked. An offer waits
 * until every paper is checked, so this is also where an application is made ready for one.
 */
export function PapersSection({
  record,
  applicant,
  canEdit,
}: {
  record: ApplicantRecord;
  applicant: Applicant;
  canEdit: boolean;
}) {
  const [name, setName] = useState("");
  const [busy, runBusy] = useBusy();
  const papers = applicant.documents ?? [];
  const editable = canEdit && applicant.stage !== "enrolled";

  async function add() {
    await runBusy(async () => {
      try {
        await record.addPaper(name);
        setName("");
      } catch (failure) {
        record.fail(failure);
      }
    });
  }

  const checked = papers.filter((paper) => paper.status === "verified").length;

  return (
    <DetailSection title="Papers">
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-px_3"
        }
      >
        {papers.length === 0 ? (
          <Text color="tertiary">
            {applicant.stage === "enquiry"
              ? "The list of papers appears once an application is made."
              : "No papers are asked for."}
          </Text>
        ) : (
          <>
            <Text color="secondary">{`${checked} of ${papers.length} checked`}</Text>
            <ul
              className={
                "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-gap_1 slatepencil-p_0"
              }
            >
              {papers.map((paper) => (
                <li
                  key={paper.id}
                  className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}
                >
                  <Text className={"slatepencil-min-w_0px slatepencil-flex_1"} render={<span />}>
                    {paper.name}
                  </Text>
                  {editable ? (
                    <>
                      <div className={"slatepencil-w_128px slatepencil-flex-sh_0"}>
                        <OptionSelect
                          size="sm"
                          label={`Status of ${paper.name}`}
                          value={paper.status}
                          options={OPTIONS}
                          onChange={(next) => {
                            if (next)
                              void record.paper(paper.id, next as PaperStatus).catch(record.fail);
                          }}
                        />
                      </div>
                      <IconButton
                        size="sm"
                        variant="ghost"
                        aria-label={`Remove ${paper.name}`}
                        onClick={() => void record.removePaper(paper.id).catch(record.fail)}
                      >
                        <IconTrash />
                      </IconButton>
                    </>
                  ) : (
                    <Text color="tertiary" render={<span />}>
                      {PAPER_LABELS[paper.status]}
                    </Text>
                  )}
                </li>
              ))}
            </ul>
          </>
        )}
        {editable && applicant.stage !== "enquiry" ? (
          <form
            className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}
            onSubmit={(event) => {
              event.preventDefault();
              if (name.trim() !== "") void add();
            }}
          >
            <Input
              aria-label="Add a paper"
              value={name}
              onValueChange={setName}
              placeholder="Add another paper"
              maxLength={80}
            />
            <Button
              type="submit"
              size="sm"
              variant="outline"
              loading={busy}
              disabled={name.trim() === ""}
              startIcon={<IconPlus size="var(--t-icon-size-sm)" />}
            >
              Add
            </Button>
          </form>
        ) : null}
      </div>
    </DetailSection>
  );
}
