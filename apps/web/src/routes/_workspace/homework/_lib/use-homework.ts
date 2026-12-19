import { useEffect, useState } from "react";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { deleteHomework, fetchHomeworkOne, saveMarks, type MarkInput } from "./homework-api";
import type { HomeworkDetail } from "./types";

/**
 * One assignment as its page shows it: loaded, with every change that can be made to it. The
 * server decides what is allowed; a refusal comes back as a message and is shown, never worked
 * around.
 */
export function useHomework(homeworkId: string) {
  const [homework, setHomework] = useState<HomeworkDetail | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const fail = useFailureToast();

  useEffect(() => {
    let current = true;
    setHomework(null);
    setFailed(null);
    fetchHomeworkOne(homeworkId)
      .then((loaded) => {
        if (current) setHomework(loaded);
      })
      .catch((failure: unknown) => {
        if (current)
          setFailed(failure instanceof Error ? failure.message : "It could not be loaded.");
      });
    return () => {
      current = false;
    };
  }, [homeworkId]);

  async function apply(action: () => Promise<HomeworkDetail>) {
    setHomework(await action());
  }

  return {
    homework,
    failed,
    fail,
    /** After marks are saved: the register and its progress come back as the server has them. */
    save: (marks: readonly MarkInput[]) => apply(() => saveMarks(homeworkId, marks)),
    remove: () => deleteHomework(homeworkId),
  };
}
