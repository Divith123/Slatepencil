import { lower, type Terms } from "@/lib/institution/terms";
import { admissionField, field, type KindDefinition } from "../fields";

export function guardiansDefinition(terms: Terms): KindDefinition {
  const idLabel = terms.idNumber;
  return {
    kind: "guardians",
    path: "guardians",
    maxRows: 4000,
    noun: terms.guardian,
    intro: `For ${lower(terms.person.many)} you have already added, found by ${lower(idLabel)}: the second parent, a grandparent, anyone to call. Anyone already on record is left as they are.`,
    nameKeys: ["name"],
    templateFile: `${lower(terms.guardian.many)}-template.csv`,
    fields: [
      admissionField(terms),
      field(
        "name",
        `${terms.guardian.one} name`,
        ["guardian name", "parent name", "name", "mother name", "father name", "contact name"],
        "Ravi Shah",
        "Sunita Patel",
      ),
      field(
        "relation",
        "Relation",
        ["relation", "relationship", "relation to student"],
        "Father",
        "Mother",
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
        "9123456780",
        "",
      ),
      field("email", "Email", ["email", "email address", "e-mail", "mail"], "ravi@example.com", ""),
    ],
  };
}
