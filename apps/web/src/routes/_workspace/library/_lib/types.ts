/** What kind of book it is, for the filter on the shelf. */
export type BookCategory = "textbook" | "reference" | "fiction" | "non-fiction" | "competition";

/** What each category is called on the screen. */
export const CATEGORY_LABELS: Record<BookCategory, string> = {
  textbook: "Textbook",
  reference: "Reference",
  fiction: "Fiction",
  "non-fiction": "Non-fiction",
  competition: "Competition",
};

/** One title on the shelf, as the list and the panel show it. */
export interface Book {
  id: string;
  title: string;
  author: string;
  isbn: string;
  category: BookCategory;
  copiesTotal: number;
  copiesAvailable: number;
  position: number;
}

/** What a copy with a family is doing: out on time, late, or back on the shelf. */
export type LoanStatus = "issued" | "overdue" | "returned";

/** What each loan status is called and coloured on the screen. */
export const LOAN_STATUS_LABELS: Record<LoanStatus, string> = {
  issued: "Out",
  overdue: "Late",
  returned: "Back",
};

export const LOAN_STATUS_COLORS: Record<LoanStatus, "pink" | "red" | "green"> = {
  issued: "pink",
  overdue: "red",
  returned: "green",
};

/** One copy of a book with a family. */
export interface Loan {
  id: string;
  bookId: string;
  bookTitle: string;
  borrowerKind: "student" | "staff";
  studentId: string | null;
  staffId: string | null;
  /** The borrower's name, whether a student or a member of staff. */
  studentName: string;
  /** Admission number of a student, employee ID of a staff member. */
  admissionNumber: string;
  /** Class of a student, designation of a staff member. */
  className: string;
  issuedOn: string;
  dueOn: string;
  returnedOn: string | null;
  renewals: number;
  fineAmount: number;
  status: LoanStatus;
}

/** How the library lends. `custom` is false while the defaults of the institution's type apply. */
export interface LibraryRules {
  loanDays: number;
  finePerDay: number;
  maxLoans: number;
  maxRenewals: number;
  custom: boolean;
}

/** A person a copy may go to, as the desk finds them. */
export interface Borrower {
  id: string;
  kind: "student" | "staff";
  name: string;
  detail: string;
}
