import { useEffect, useState } from "react";

import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  addPaper,
  fetchExam,
  publishExam,
  removePapers,
  unpublishExam,
  updateExam,
  updatePaper,
  type ExamChanges,
  type PaperInput,
} from "./exams-api";
import type { ExamDetail } from "./types";

/**
 * One exam as its page shows it: loaded, with every change that can be made to it. The server
 * decides what is allowed; a refusal comes back as a message and is shown, never worked around.
 */
export function useExam(examId: string) {
  const [exam, setExam] = useState<ExamDetail | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const fail = useFailureToast();

  useEffect(() => {
    let current = true;
    setExam(null);
    setFailed(null);
    fetchExam(examId)
      .then((loaded) => {
        if (current) setExam(loaded);
      })
      .catch((failure: unknown) => {
        if (current)
          setFailed(failure instanceof Error ? failure.message : "It could not be loaded.");
      });
    return () => {
      current = false;
    };
  }, [examId]);

  async function apply(action: () => Promise<ExamDetail>) {
    setExam(await action());
  }

  return {
    exam,
    failed,
    fail,
    /** After marks change: asks again how far the marking has got. A failure here can wait. */
    refresh: () => apply(() => fetchExam(examId)).catch(() => undefined),
    change: (changes: ExamChanges) => apply(() => updateExam(examId, changes)),
    publish: () => apply(() => publishExam(examId)),
    unpublish: () => apply(() => unpublishExam(examId)),
    addPaper: (input: PaperInput) => apply(() => addPaper(examId, input)),
    changePaper: (paperId: string, input: PaperInput) =>
      apply(() => updatePaper(examId, paperId, input)),
    removePapers: (paperIds: readonly string[]) => apply(() => removePapers(examId, paperIds)),
  };
}

export type ExamRecord = ReturnType<typeof useExam>;
