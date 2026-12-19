import { lower, type Terms } from "@/lib/institution/terms";
import { AMOUNT_HEADINGS, admissionField, field, type KindDefinition } from "../fields";

export function duesDefinition(terms: Terms): KindDefinition {
  const idLabel = terms.idNumber;
  return {
    kind: "dues",
    path: "dues",
    maxRows: 2000,
    noun: { one: "Opening balance", many: "Opening balances" },
    intro: `What families owed before you started here, one row for each amount, found by ${lower(idLabel)}. Add the ${lower(terms.person.many)} first.`,
    nameKeys: ["admissionNumber"],
    templateFile: "opening-balances-template.csv",
    fields: [
      admissionField(terms),
      field(
        "name",
        "What it is for",
        ["for", "what for", "description", "particulars", "head", "fee", "name"],
        "Opening balance",
        "Library fine",
      ),
      field("amount", "Amount owed", AMOUNT_HEADINGS, "2500", "50"),
      field("dueDate", "Due date", ["due date", "due", "due on", "date"], "31/03/2026", ""),
    ],
  };
}
