import type {
  ClientDto,
  DeliveryDto,
  IssuedKeyDto,
  IssuedSecretDto,
  WebhookDto,
} from "@/lib/domain/integrations";

import { apiArea } from "@/lib/api/client";

const send = apiArea("/v1/integrations", "Integrations could not be reached.");

const json = (body: unknown) => JSON.stringify(body);
const id = encodeURIComponent;
const read = async <T>(response: Response): Promise<T> => (await response.json()) as T;

export interface KeyFields {
  name: string;
  description: string;
  scopes: string[];
  /** The last day it works, `YYYY-MM-DD`; null for no end. */
  expiresOn: string | null;
  ownerId: string | null;
}

export interface HookFields {
  name: string;
  url: string;
  events: string[];
  ownerId: string | null;
}

export async function createKey(fields: KeyFields): Promise<IssuedKeyDto> {
  return read(await send("/clients", { method: "POST", body: json(fields) }));
}

export async function saveKey(keyId: string, fields: Partial<KeyFields>): Promise<ClientDto> {
  const answer = await read<{ client: ClientDto }>(
    await send(`/clients/${id(keyId)}`, { method: "PATCH", body: json(fields) }),
  );
  return answer.client;
}

export async function rotateKey(keyId: string, expiresOn?: string | null): Promise<IssuedKeyDto> {
  const body = expiresOn === undefined ? {} : { expiresOn };
  return read(await send(`/clients/${id(keyId)}/rotate`, { method: "POST", body: json(body) }));
}

export async function revokeKey(keyId: string): Promise<ClientDto> {
  const answer = await read<{ client: ClientDto }>(
    await send(`/clients/${id(keyId)}/revoke`, { method: "POST" }),
  );
  return answer.client;
}

export async function createHook(fields: HookFields): Promise<IssuedSecretDto> {
  return read(await send("/webhooks", { method: "POST", body: json(fields) }));
}

export async function saveHook(hookId: string, fields: Partial<HookFields>): Promise<WebhookDto> {
  const answer = await read<{ webhook: WebhookDto }>(
    await send(`/webhooks/${id(hookId)}`, { method: "PATCH", body: json(fields) }),
  );
  return answer.webhook;
}

export async function rotateSecret(hookId: string): Promise<IssuedSecretDto> {
  return read(await send(`/webhooks/${id(hookId)}/rotate-secret`, { method: "POST" }));
}

export async function switchHook(hookId: string, on: boolean): Promise<WebhookDto> {
  const answer = await read<{ webhook: WebhookDto }>(
    await send(`/webhooks/${id(hookId)}/${on ? "resume" : "pause"}`, { method: "POST" }),
  );
  return answer.webhook;
}

export async function removeHook(hookId: string): Promise<void> {
  await send(`/webhooks/${id(hookId)}`, { method: "DELETE" });
}

export async function testHook(hookId: string): Promise<DeliveryDto> {
  const answer = await read<{ delivery: DeliveryDto }>(
    await send(`/webhooks/${id(hookId)}/test`, { method: "POST" }),
  );
  return answer.delivery;
}

export async function resendDelivery(hookId: string, deliveryId: string): Promise<DeliveryDto> {
  const answer = await read<{ delivery: DeliveryDto }>(
    await send(`/webhooks/${id(hookId)}/deliveries/${id(deliveryId)}/resend`, { method: "POST" }),
  );
  return answer.delivery;
}

export async function fetchDeliveries(
  hookId: string,
  query: { status: string; offset: number },
): Promise<{ deliveries: DeliveryDto[]; total: number }> {
  const params = new URLSearchParams({ limit: "25", offset: String(query.offset) });
  if (query.status !== "") params.set("status", query.status);
  return read(await send(`/webhooks/${id(hookId)}/deliveries?${params}`));
}
