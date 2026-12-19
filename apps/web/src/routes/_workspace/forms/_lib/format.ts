import {
  FORM_KINDS,
  type FormKind,
  type FormStatus,
  type RecipientState,
} from "@/lib/domain/forms";

type TagColor = "green" | "amber" | "red" | "sky" | "gray";

export const FORM_STATUS: Record<FormStatus, { label: string; color: TagColor }> = {
  draft: { label: "Draft", color: "gray" },
  open: { label: "Taking answers", color: "green" },
  closed: { label: "Closed", color: "amber" },
};

export const RECIPIENT_STATE: Record<RecipientState, { label: string; color: TagColor }> = {
  waiting: { label: "Waiting", color: "amber" },
  answered: { label: "Answered", color: "green" },
  given: { label: "Agreed", color: "green" },
  declined: { label: "Declined", color: "red" },
  withdrawn: { label: "Taken back", color: "gray" },
  renew: { label: "To ask again", color: "sky" },
  erased: { label: "Answers erased", color: "gray" },
};

export const kindLabel = (kind: FormKind): string =>
  FORM_KINDS.find((one) => one.id === kind)?.label ?? kind;
