import { readFromApi } from "@/lib/api/read";
import type {
  CanteenEventDto,
  CanteenTodayDto,
  DietDto,
  EnrolmentDto,
  ItemDto,
  OrderDto,
  PlanDto,
  ReconciliationDto,
  WalletDto,
} from "@/lib/domain/canteen";

const FIRST_PAGE = 100;

const EMPTY_TODAY: CanteenTodayDto = {
  day: "",
  orders: 0,
  takings: 0,
  blocked: 0,
  topups: 0,
  recent: [],
};

/** What is on sale today, for the counter. */
export const loadMenuToday = () =>
  readFromApi<{ day: string; items: ItemDto[] }>(
    "/v1/canteen/menu",
    (payload) => ({
      day: String(payload.day ?? ""),
      items: (payload.items as ItemDto[]) ?? [],
    }),
    { day: "", items: [] },
  );

/** The day's figures and the last few orders. */
export const loadToday = () =>
  readFromApi<CanteenTodayDto>(
    "/v1/canteen/today",
    (payload) => payload as unknown as CanteenTodayDto,
    EMPTY_TODAY,
  );

export const loadOrders = () =>
  readFromApi<{ day: string; orders: OrderDto[]; total: number }>(
    `/v1/canteen/orders?limit=${FIRST_PAGE}`,
    (payload) => ({
      day: String(payload.day ?? ""),
      orders: (payload.orders as OrderDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { day: "", orders: [], total: 0 },
  );

export const loadWallets = () =>
  readFromApi<{ wallets: WalletDto[]; total: number; held: number }>(
    `/v1/canteen/wallets?limit=${FIRST_PAGE}`,
    (payload) => ({
      wallets: (payload.wallets as WalletDto[]) ?? [],
      total: Number(payload.total) || 0,
      held: Number(payload.held) || 0,
    }),
    { wallets: [], total: 0, held: 0 },
  );

export const loadEnrolments = () =>
  readFromApi<{ enrolments: EnrolmentDto[]; total: number }>(
    `/v1/canteen/enrolments?limit=${FIRST_PAGE}`,
    (payload) => ({
      enrolments: (payload.enrolments as EnrolmentDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { enrolments: [], total: 0 },
  );

export const loadItems = () =>
  readFromApi<ItemDto[]>("/v1/menus/items", (payload) => (payload.items as ItemDto[]) ?? [], []);

export const loadPlans = () =>
  readFromApi<PlanDto[]>("/v1/menus/plans", (payload) => (payload.plans as PlanDto[]) ?? [], []);

export const loadDiets = () =>
  readFromApi<{ diets: DietDto[]; total: number }>(
    `/v1/diets?limit=${FIRST_PAGE}`,
    (payload) => ({
      diets: (payload.diets as DietDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { diets: [], total: 0 },
  );

const EMPTY_BOOKS: ReconciliationDto = {
  day: "",
  movements: [],
  topupsByMethod: [],
  held: 0,
  wallets: 0,
  problems: [],
};

export const loadBooks = () =>
  readFromApi<ReconciliationDto>(
    "/v1/wallets/reconciliation",
    (payload) => payload as unknown as ReconciliationDto,
    EMPTY_BOOKS,
  );

export const loadLog = () =>
  readFromApi<{ events: CanteenEventDto[]; total: number }>(
    "/v1/wallets/log?limit=50",
    (payload) => ({
      events: (payload.events as CanteenEventDto[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { events: [], total: 0 },
  );
