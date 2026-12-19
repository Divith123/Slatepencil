import { readFromApi } from "@/lib/api/read";
import { PAGE_SIZE } from "./library-api";
import { type Book, type LibraryRules, type Loan } from "./types";

/** The first page of the books, drawn on the server so the shelf is there at once. */
export const loadBooks = () =>
  readFromApi<{ books: Book[]; total: number }>(
    `/v1/library/books?limit=${PAGE_SIZE}`,
    (payload) => ({
      books: (payload.books as Book[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { books: [], total: 0 },
  );

/** The first page of the loans, drawn on the server so the desk is there at once. */
export const loadLoans = () =>
  readFromApi<{ loans: Loan[]; total: number }>(
    `/v1/library/loans?limit=${PAGE_SIZE}`,
    (payload) => ({
      loans: (payload.loans as Loan[]) ?? [],
      total: Number(payload.total) || 0,
    }),
    { loans: [], total: 0 },
  );

/** How this library lends, drawn on the server. Until it loads, nothing may be renewed. */
export const loadRules = () =>
  readFromApi<LibraryRules>(
    "/v1/library/rules",
    (payload) => ({
      loanDays: Number(payload.loanDays) || 14,
      finePerDay: Number(payload.finePerDay) || 0,
      maxLoans: Number(payload.maxLoans) || 1,
      maxRenewals: Number(payload.maxRenewals) || 0,
      custom: payload.custom === true,
    }),
    { loanDays: 14, finePerDay: 0, maxLoans: 1, maxRenewals: 0, custom: false },
  );
