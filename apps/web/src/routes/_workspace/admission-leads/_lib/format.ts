/** How a family can be reached, on the dialog that logs one contact with them. */
export const CHANNELS = ["phone", "email", "whatsapp", "visit", "other"] as const;

export type LeadChannel = (typeof CHANNELS)[number];

export const CHANNEL_LABELS: Record<LeadChannel, string> = {
  phone: "Phone call",
  email: "Email",
  whatsapp: "WhatsApp",
  visit: "Visit",
  other: "Other",
};
