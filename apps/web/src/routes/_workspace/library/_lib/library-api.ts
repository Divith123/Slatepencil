import { apiArea } from "@/lib/api/client";
import { pageQuery, type Page } from "@/lib/lists/paged-list";
import { type Book, type Borrower, type LibraryRules, type Loan } from "./types";

const send = apiArea("/v1/library", "The library could not be reached.");

export const PAGE_SIZE = 100;

export interface BookPayload {
  title?: string;
  author?: string;
  isbn?: string;
  category?: string;
  copiesTotal?: number;
}

export interface BookQuery {
  q: string;
  category: string;
}

export async function fetchBooks(
  query: BookQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<Book>> {
  const { q, category } = query;
  const response = await send(`/books?${pageQuery({ q, category }, PAGE_SIZE, offset)}`, {
    signal,
  });
  const page = (await response.json()) as { books: Book[]; total: number };
  return { items: page.books, total: page.total };
}

export async function fetchBook(id: string): Promise<Book> {
  return (await (await send(`/books/${encodeURIComponent(id)}`)).json()) as Book;
}

export async function createBook(payload: BookPayload): Promise<Book> {
  return (await (
    await send("/books", { method: "POST", body: JSON.stringify(payload) })
  ).json()) as Book;
}

export async function updateBook(id: string, payload: BookPayload): Promise<Book> {
  return (await (
    await send(`/books/${encodeURIComponent(id)}`, {
      method: "PATCH",
      body: JSON.stringify(payload),
    })
  ).json()) as Book;
}

export async function deleteBook(id: string): Promise<void> {
  await send("/books/delete", { method: "POST", body: JSON.stringify({ id }) });
}

export interface LoanQuery {
  q: string;
  status: string;
}

export async function fetchLoans(
  query: LoanQuery,
  offset: number,
  signal?: AbortSignal,
): Promise<Page<Loan>> {
  const { q, status } = query;
  const response = await send(`/loans?${pageQuery({ q, status }, PAGE_SIZE, offset)}`, { signal });
  const page = (await response.json()) as { loans: Loan[]; total: number };
  return { items: page.loans, total: page.total };
}

export async function issueLoan(
  bookId: string,
  borrower: { studentId: string } | { staffId: string },
): Promise<Loan> {
  return (await (
    await send("/loans", {
      method: "POST",
      body: JSON.stringify({ bookId, ...borrower }),
    })
  ).json()) as Loan;
}

export async function renewLoan(id: string): Promise<Loan> {
  return (await (
    await send(`/loans/${encodeURIComponent(id)}/renew`, { method: "POST" })
  ).json()) as Loan;
}

export async function fetchBorrowers(
  kind: "student" | "staff",
  q: string,
  signal?: AbortSignal,
): Promise<Borrower[]> {
  const query = new URLSearchParams({ kind, q: q.trim() });
  const response = await send(`/borrowers?${query}`, { signal });
  return ((await response.json()) as { borrowers: Borrower[] }).borrowers;
}

export async function fetchRules(): Promise<LibraryRules> {
  return (await (await send("/rules")).json()) as LibraryRules;
}

export async function saveRules(rules: Omit<LibraryRules, "custom">): Promise<LibraryRules> {
  return (await (
    await send("/rules", { method: "PATCH", body: JSON.stringify(rules) })
  ).json()) as LibraryRules;
}

export async function returnLoan(id: string): Promise<Loan> {
  return (await (
    await send(`/loans/${encodeURIComponent(id)}/return`, { method: "POST" })
  ).json()) as Loan;
}

/** The copies of one book that are out now, soonest due first. */
export async function fetchOpenLoans(bookId: string): Promise<Loan[]> {
  const query = new URLSearchParams({ bookId, limit: "200" });
  const page = (await (await send(`/loans?${query}`)).json()) as { loans: Loan[] };
  return page.loans
    .filter((one) => one.returnedOn === null)
    .toSorted((first, second) => first.dueOn.localeCompare(second.dueOn));
}
