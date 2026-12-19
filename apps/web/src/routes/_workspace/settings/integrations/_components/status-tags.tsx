import type { ClientStatus, DeliveryStatus, EndpointStatus } from "@/lib/domain/integrations";
import { Tag } from "@repo/ui";

type TagColor = "green" | "amber" | "red" | "sky" | "gray";

const CLIENT: Record<ClientStatus, { color: TagColor; label: string }> = {
  active: { color: "green", label: "Active" },
  expired: { color: "amber", label: "Ended" },
  revoked: { color: "gray", label: "Revoked" },
};

const ENDPOINT: Record<EndpointStatus, { color: TagColor; label: string }> = {
  active: { color: "green", label: "Sending" },
  paused: { color: "gray", label: "Paused" },
  attention: { color: "red", label: "Stopped" },
};

const DELIVERY: Record<DeliveryStatus, { color: TagColor; label: string }> = {
  pending: { color: "sky", label: "Trying" },
  delivered: { color: "green", label: "Delivered" },
  failed: { color: "red", label: "Failed" },
};

const tag = ({ color, label }: { color: TagColor; label: string }) => (
  <Tag color={color} weight="medium" overflow="keep">
    {label}
  </Tag>
);

export const KeyStatusTag = ({ status }: { status: ClientStatus }) => tag(CLIENT[status]);
export const HookStatusTag = ({ status }: { status: EndpointStatus }) => tag(ENDPOINT[status]);
export const DeliveryStatusTag = ({ status }: { status: DeliveryStatus }) => tag(DELIVERY[status]);
