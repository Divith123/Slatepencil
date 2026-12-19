import type {
  AuditDto,
  ClientDto,
  DeliveryDto,
  IntegrationsOverviewDto,
  WebhookDto,
} from "@/lib/domain/integrations";

import { readFromApi } from "@/lib/api/read";

const NO_OVERVIEW: IntegrationsOverviewDto = {
  apiBase: "",
  allowInsecure: false,
  clients: 0,
  activeClients: 0,
  endpoints: 0,
  needAttention: 0,
  delivered7d: 0,
  failed7d: 0,
  successRate: null,
};

export const loadOverview = () =>
  readFromApi<IntegrationsOverviewDto>(
    "/v1/integrations/overview",
    (payload) => payload as unknown as IntegrationsOverviewDto,
    NO_OVERVIEW,
  );

export const loadClients = () =>
  readFromApi<ClientDto[]>(
    "/v1/integrations/clients",
    (payload) => (payload.clients as ClientDto[]) ?? [],
    [],
  );

export const loadWebhooks = () =>
  readFromApi<WebhookDto[]>(
    "/v1/integrations/webhooks",
    (payload) => (payload.webhooks as WebhookDto[]) ?? [],
    [],
  );

export const loadWebhook = (id: string) =>
  readFromApi<WebhookDto | null>(
    `/v1/integrations/webhooks/${encodeURIComponent(id)}`,
    (payload) => (payload.webhook as WebhookDto) ?? null,
    null,
  );

export const loadDeliveries = (id: string) =>
  readFromApi<{ deliveries: DeliveryDto[]; total: number }>(
    `/v1/integrations/webhooks/${encodeURIComponent(id)}/deliveries?limit=25`,
    (payload) => ({
      deliveries: (payload.deliveries as DeliveryDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { deliveries: [], total: 0 },
  );

export const loadAudit = () =>
  readFromApi<AuditDto[]>(
    "/v1/integrations/audit",
    (payload) => (payload.entries as AuditDto[]) ?? [],
    [],
  );
