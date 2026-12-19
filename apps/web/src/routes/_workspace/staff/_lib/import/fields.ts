import type { ImportField } from "@/routes/_components/import/spreadsheet-import-panel";

/** The details of a staff member a spreadsheet column can fill. */
export type StaffImportKey =
  | "fullName"
  | "firstName"
  | "lastName"
  | "employeeId"
  | "category"
  | "designation"
  | "department"
  | "gender"
  | "dateOfBirth"
  | "joinedOn"
  | "phone"
  | "email"
  | "address"
  | "qualification"
  | "status";

export interface StaffImportField extends ImportField {
  key: StaffImportKey;
  /** A value for the template and the preview. */
  example: string;
}

export const STAFF_IMPORT_FIELDS: readonly StaffImportField[] = [
  {
    key: "fullName",
    label: "Full name",
    synonyms: [
      "name",
      "full name",
      "staff name",
      "employee name",
      "name of employee",
      "name of staff",
      "teacher name",
      "faculty name",
      "lecturer name",
    ],
    example: "Meera Iyer",
  },
  {
    key: "firstName",
    label: "First name",
    synonyms: ["first name", "firstname", "given name", "fname", "forename"],
    example: "Meera",
  },
  {
    key: "lastName",
    label: "Last name",
    synonyms: ["last name", "lastname", "surname", "family name", "lname"],
    example: "Iyer",
  },
  {
    key: "employeeId",
    label: "Employee ID",
    synonyms: [
      "employee id",
      "emp id",
      "employee number",
      "employee no",
      "emp no",
      "emp code",
      "staff id",
      "staff number",
      "staff no",
      "staff code",
      "payroll number",
      "faculty id",
    ],
    example: "T-014",
  },
  {
    key: "category",
    label: "Type of work",
    synonyms: [
      "type of work",
      "category",
      "staff type",
      "staff category",
      "employee type",
      "job type",
      "type",
      "teaching or non teaching",
    ],
    example: "Teacher",
  },
  {
    key: "designation",
    label: "Designation",
    synonyms: ["designation", "job title", "title", "position", "post", "role"],
    example: "Head of department",
  },
  {
    key: "department",
    label: "Department",
    synonyms: ["department", "dept", "division", "wing"],
    example: "Science",
  },
  {
    key: "gender",
    label: "Gender",
    synonyms: ["gender", "sex"],
    example: "Female",
  },
  {
    key: "dateOfBirth",
    label: "Date of birth",
    synonyms: ["date of birth", "dob", "birth date", "birthday", "born"],
    example: "17/09/1985",
  },
  {
    key: "joinedOn",
    label: "Joining date",
    synonyms: [
      "joining date",
      "date of joining",
      "doj",
      "joined",
      "joined on",
      "date joined",
      "hire date",
      "date of hire",
      "start date",
    ],
    example: "01/06/2018",
  },
  {
    key: "phone",
    label: "Phone",
    synonyms: [
      "phone",
      "phone number",
      "mobile",
      "mobile no",
      "mobile number",
      "contact",
      "contact no",
      "contact number",
      "cell",
      "whatsapp",
    ],
    example: "98765 43210",
  },
  {
    key: "email",
    label: "Email",
    synonyms: ["email", "e mail", "email id", "email address", "mail", "official email"],
    example: "meera@example.com",
  },
  {
    key: "address",
    label: "Address",
    synonyms: ["address", "residence", "home address", "postal address"],
    example: "4 Hill Street",
  },
  {
    key: "qualification",
    label: "Qualification",
    synonyms: ["qualification", "qualifications", "education", "degree", "highest qualification"],
    example: "M.Sc., B.Ed.",
  },
  {
    key: "status",
    label: "Status",
    synonyms: ["status", "employment status", "working status", "employee status"],
    example: "Active",
  },
];
