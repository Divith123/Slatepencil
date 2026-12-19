import type { ConversationStatus, DeliveryStage } from "@/lib/domain/messages";

type TagColor = "green" | "amber" | "red" | "sky" | "gray";

export const CONVERSATION_STATUS: Record<ConversationStatus, { label: string; color: TagColor }> = {
  open: { label: "Open", color: "green" },
  closed: { label: "Closed", color: "gray" },
};

export const STAGE_COLOR: Record<DeliveryStage, TagColor> = {
  failed: "red",
  sent: "gray",
  accepted: "sky",
  delivered: "amber",
  read: "green",
  acknowledged: "green",
};
