import { useEffect, useState } from "react";

import {
  QUESTION_LIMITS,
  type BlueprintDto,
  type ExamPaperChoiceDto,
  type PaperDrawDto,
} from "@/lib/domain/questions";
import { Button, Dialog, Field, Input, Text } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useFormatDate } from "@/lib/time/date-format-context";
import { usePhrase } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { drawPaper, fetchExamPapers } from "../../_lib/blueprints/blueprints-api";

/**
 * Draws a paper from an approved blueprint. It can be made for one paper of an {exam}, which links
 * the two; the same seed over the same bank draws the same paper, so a draw can be repeated.
 */
export function DrawDialog({
  blueprint,
  open,
  onDrawn,
  onClose,
}: {
  blueprint: BlueprintDto;
  open: boolean;
  onDrawn: (paper: PaperDrawDto) => void;
  onClose: () => void;
}) {
  const say = usePhrase();
  const formatDate = useFormatDate();
  const [busy, runBusy] = useBusy();
  const [name, setName] = useState("");
  const [seed, setSeed] = useState("");
  const [paperId, setPaperId] = useState<string | null>(null);
  const [choices, setChoices] = useState<ExamPaperChoiceDto[]>([]);
  const [error, setError] = useState<string | null>(null);

  // Each opening starts empty and reads the exam papers it may be drawn for.
  useEffect(() => {
    if (!open) return;
    setName("");
    setSeed("");
    setPaperId(null);
    setError(null);
    let current = true;
    fetchExamPapers(blueprint.id)
      .then((papers) => current && setChoices(papers))
      .catch(() => current && setChoices([]));
    return () => {
      current = false;
    };
  }, [open, blueprint.id]);

  const draw = () =>
    runBusy(async () => {
      setError(null);
      try {
        onDrawn(
          await drawPaper(blueprint.id, {
            name: name.trim(),
            ...(seed.trim() === "" ? {} : { seed: seed.trim() }),
            ...(paperId === null ? {} : { paperId }),
          }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The paper could not be drawn.");
      }
    });

  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && !busy && onClose()}>
      <Dialog.Popup size="md">
        <Dialog.Header>
          <Dialog.Title>Draw a paper</Dialog.Title>
          <Dialog.Description>
            {`${blueprint.questions} ${blueprint.questions === 1 ? "question is" : "questions are"} taken from the approved ones by the rules of ${blueprint.name}.`}
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <Field.Root>
            <Field.Label htmlFor="draw-name">Name of the paper</Field.Label>
            <Input
              id="draw-name"
              value={name}
              maxLength={QUESTION_LIMITS.name}
              autoComplete="off"
              placeholder="e.g. Term 1, set A"
              onValueChange={setName}
            />
          </Field.Root>
          <OptionSelect
            label={say("For {an exam}")}
            value={paperId}
            noneLabel={say("Not for {an exam} yet")}
            placeholder={say("Not for {an exam} yet")}
            options={choices.map((one) => ({
              value: one.paperId,
              label: `${one.examName}, ${one.className}${one.examDate ? `, ${formatDate(one.examDate)}` : ""}${one.drawn > 0 ? ` (${one.drawn} drawn)` : ""}`,
            }))}
            onChange={setPaperId}
          />
          <Field.Root>
            <Field.Label htmlFor="draw-seed">Seed</Field.Label>
            <Input
              id="draw-seed"
              value={seed}
              maxLength={60}
              autoComplete="off"
              placeholder="Chosen for you"
              onValueChange={setSeed}
            />
            <Field.Description>
              Use the same seed again to draw the same paper from the same bank.
            </Field.Description>
          </Field.Root>
          {error ? (
            <Text color="danger" role="alert">
              {error}
            </Text>
          ) : null}
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button
            variant="solid"
            color="accent"
            loading={busy}
            disabled={name.trim() === ""}
            onClick={() => void draw()}
          >
            Draw paper
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
