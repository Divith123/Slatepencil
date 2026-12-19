import { type Terms } from "@/lib/institution/terms";
import { field, type KindDefinition } from "../fields";

export function enquiriesDefinition(terms: Terms): KindDefinition {
  const group = terms.group;
  return {
    kind: "enquiries",
    path: "applicants",
    maxRows: 2000,
    noun: { one: "Enquiry", many: "Enquiries" },
    intro: `Families you have been talking to. Offers and enrolments are made here, so bring them in as applied and move them.`,
    nameKeys: ["fullName", "firstName"],
    templateFile: "enquiries-template.csv",
    fields: [
      field(
        "fullName",
        "Full name",
        ["name", "full name", "child name", "student name", "applicant name", "candidate"],
        "Ishaan Mehta",
        "Tara Nair",
      ),
      field("firstName", "First name", ["first name", "firstname", "given name"], "", ""),
      field("lastName", "Last name", ["last name", "lastname", "surname", "family name"], "", ""),
      field(
        "guardianName",
        `${terms.guardian.one} name`,
        ["guardian name", "parent name", "parent", "father name", "mother name", "contact name"],
        "Neha Mehta",
        "Anil Nair",
      ),
      field(
        "phone",
        "Phone",
        [
          "phone",
          "mobile",
          "mobile number",
          "phone number",
          "contact number",
          "contact no",
          "whatsapp",
        ],
        "9000000001",
        "9000000002",
      ),
      field("email", "Email", ["email", "email address", "e-mail"], "", "anil@example.com"),
      field(
        "className",
        `${group.one} applied for`,
        [
          "class applied for",
          "applying for",
          "class",
          "grade",
          "programme",
          "course",
          "seeking admission",
        ],
        terms.groupSample,
        "Class 6",
      ),
      field("gender", "Gender", ["gender", "sex"], "Male", "Female"),
      field(
        "dateOfBirth",
        "Date of birth",
        ["date of birth", "dob", "birth date", "birthday"],
        "",
        "",
      ),
      field("address", "Address", ["address", "residence", "locality", "area"], "", ""),
      field(
        "source",
        "How they heard",
        ["source", "how they heard", "heard about us", "lead source", "referred by", "channel"],
        "Walk-in",
        "Phone",
      ),
      field("stage", "Stage", ["stage", "status", "state"], "Enquiry", "Applied"),
      field(
        "enquiredOn",
        "Enquired on",
        ["enquired on", "enquiry date", "date of enquiry", "inquiry date", "enquiry on"],
        "02/03/2026",
        "",
      ),
      field(
        "reason",
        "Reason, if declined",
        ["reason", "reason declined", "why", "remarks", "notes"],
        "",
        "",
      ),
    ],
  };
}
