import { apiArea, queryText as query } from "@/lib/api/client";
import type {
  Allergen,
  CanteenEventDto,
  CanteenEventKind,
  CanteenTodayDto,
  Diet,
  DietDto,
  EnrolmentDto,
  EnrolmentState,
  ItemDto,
  LedgerEntryDto,
  LedgerKind,
  OrderDto,
  OrderResultDto,
  PlanDto,
  PupilDto,
  ReconciliationDto,
  Slot,
  TopupMethod,
  TopupResultDto,
  WalletDto,
} from "@/lib/domain/canteen";

const canteen = apiArea("/v1/canteen", "The canteen could not be reached.");
const menus = apiArea("/v1/menus", "The menu could not be reached.");
const wallets = apiArea("/v1/wallets", "The wallets could not be reached.");
const diets = apiArea("/v1/diets", "The diet records could not be reached.");

const send = (method: "POST" | "PUT", body: unknown): RequestInit => ({
  method,
  body: JSON.stringify(body),
});
const id = encodeURIComponent;

const read = async <T>(reply: Response): Promise<T> => (await reply.json()) as T;

/* ------------------------------------------------------------------------------ the counter */

export const fetchToday = async (signal?: AbortSignal) =>
  read<CanteenTodayDto>(await canteen("/today", signal && { signal }));

export async function findPupils(q: string, signal?: AbortSignal): Promise<PupilDto[]> {
  const reply = await canteen(`/pupils${query({ q: q.trim() })}`, { signal });
  return (await read<{ pupils: PupilDto[] }>(reply)).pupils;
}

export const fetchMenuToday = async (signal?: AbortSignal) =>
  read<{ day: string; items: ItemDto[] }>(await canteen("/menu", signal && { signal }));

export interface OrderPayload {
  studentId: string;
  lines: { itemId: string; qty: number }[];
  clientRequestId: string;
}

export const placeOrder = async (payload: OrderPayload) =>
  read<OrderResultDto>(await canteen("/orders", send("POST", payload)));

export interface OrdersPage {
  day: string;
  orders: OrderDto[];
  total: number;
}

export async function fetchOrders(
  filters: { day?: string; status?: "paid" | "refunded" | "" },
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<OrdersPage> {
  const reply = await canteen(
    `/orders${query({ ...filters, offset, limit })}`,
    signal && { signal },
  );
  return read<OrdersPage>(reply);
}

export interface TopupPayload {
  studentId: string;
  amount: number;
  method: TopupMethod;
  reference?: string;
  note?: string;
  clientRequestId: string;
}

export const topUp = async (payload: TopupPayload) =>
  read<TopupResultDto>(await canteen("/topups", send("POST", payload)));

export async function fetchWallets(
  q: string,
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<{ wallets: WalletDto[]; total: number; held: number }> {
  const reply = await canteen(`/wallets${query({ q, offset, limit })}`, signal && { signal });
  return read(reply);
}

export async function fetchLedger(
  filters: { studentId?: string; day?: string; kind?: LedgerKind | "" },
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<{ entries: LedgerEntryDto[]; total: number }> {
  const reply = await canteen(
    `/ledger${query({ ...filters, offset, limit })}`,
    signal && { signal },
  );
  return read(reply);
}

export async function fetchEnrolments(
  filters: { state?: EnrolmentState | ""; studentId?: string },
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<{ enrolments: EnrolmentDto[]; total: number }> {
  const reply = await canteen(
    `/enrolments${query({ ...filters, offset, limit })}`,
    signal && { signal },
  );
  return read(reply);
}

export const enrol = async (payload: {
  studentId: string;
  planId: string;
  fromDay: string;
  toDay: string;
}) => read<EnrolmentDto>(await canteen("/enrolments", send("POST", payload)));

/* ---------------------------------------------------------------------------- the menu setup */

export interface ItemPayload {
  name: string;
  slot: Slot;
  price: number;
  allergens: Allergen[];
  diets: Diet[];
  checked: boolean;
  planMeal: boolean;
  available: boolean;
  weekdays?: number;
  stock?: number;
}

export async function fetchItems(retired: boolean, signal?: AbortSignal): Promise<ItemDto[]> {
  const reply = await menus(`/items${query({ retired: retired ? "true" : undefined })}`, {
    signal,
  });
  return (await read<{ items: ItemDto[] }>(reply)).items;
}

export const addItem = async (payload: ItemPayload) =>
  read<ItemDto>(await menus("/items", send("POST", payload)));

export const saveItem = async (itemId: string, payload: ItemPayload) =>
  read<ItemDto>(await menus(`/items/${id(itemId)}`, send("PUT", payload)));

export const setItemRetired = async (itemId: string, retired: boolean) =>
  read<ItemDto>(
    await menus(`/items/${id(itemId)}/${retired ? "retire" : "restore"}`, send("POST", {})),
  );

export interface PlanPayload {
  name: string;
  slot: Slot;
  price: number;
  weekdays?: number;
}

export async function fetchPlans(retired: boolean, signal?: AbortSignal): Promise<PlanDto[]> {
  const reply = await menus(`/plans${query({ retired: retired ? "true" : undefined })}`, {
    signal,
  });
  return (await read<{ plans: PlanDto[] }>(reply)).plans;
}

export const addPlan = async (payload: PlanPayload) =>
  read<PlanDto>(await menus("/plans", send("POST", payload)));

export const savePlan = async (planId: string, payload: PlanPayload) =>
  read<PlanDto>(await menus(`/plans/${id(planId)}`, send("PUT", payload)));

export const setPlanRetired = async (planId: string, retired: boolean) =>
  read<PlanDto>(
    await menus(`/plans/${id(planId)}/${retired ? "retire" : "restore"}`, send("POST", {})),
  );

/* ------------------------------------------------------------------------------ money and books */

export const refundOrder = async (orderId: string, payload: { reason: string; restock: boolean }) =>
  read<OrderDto>(await wallets(`/orders/${id(orderId)}/refund`, send("POST", payload)));

export const adjustWallet = async (payload: { studentId: string; delta: number; reason: string }) =>
  read<{ balance: number }>(await wallets("/adjustments", send("POST", payload)));

export const setLimit = async (studentId: string, limit: number | null) =>
  read<{ dailyLimit: number | null }>(
    await wallets(`/${id(studentId)}/limit`, send("PUT", limit === null ? {} : { limit })),
  );

export const cancelPlan = async (enrolmentId: string) =>
  read<EnrolmentDto>(await wallets(`/enrolments/${id(enrolmentId)}/cancel`, send("POST", {})));

export const fetchBooks = async (day: string | undefined, signal?: AbortSignal) =>
  read<ReconciliationDto>(await wallets(`/reconciliation${query({ day })}`, signal && { signal }));

export async function fetchLog(
  kind: CanteenEventKind | "",
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<{ events: CanteenEventDto[]; total: number }> {
  const reply = await wallets(`/log${query({ kind, offset, limit })}`, signal && { signal });
  return read(reply);
}

/* ----------------------------------------------------------------------------- diet records */

export async function fetchDiets(
  q: string,
  offset: number,
  limit: number,
  signal?: AbortSignal,
): Promise<{ diets: DietDto[]; total: number }> {
  const reply = await diets(`${query({ q, offset, limit })}`, signal && { signal });
  return read(reply);
}

export const saveDiet = async (
  studentId: string,
  payload: { allergens: Allergen[]; diets: Diet[]; note: string },
) => read<DietDto>(await diets(`/${id(studentId)}`, send("PUT", payload)));
