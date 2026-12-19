import { lower, type Terms } from "@/lib/institution/terms";
import { AMOUNT_HEADINGS, field, type KindDefinition } from "../fields";

export function feesDefinition(terms: Terms): KindDefinition {
  const group = terms.group;
  return {
    kind: "fees",
    path: "fees",
    maxRows: 1000,
    noun: { one: "Fee", many: "Fees" },
    intro: `The fee structure: one row for each fee and the ${lower(group.one)} it is for. Leave the ${lower(group.one)} empty for a fee everyone pays. Add the ${lower(group.many)} first.`,
    nameKeys: ["name"],
    templateFile: "fees-template.csv",
    fields: [
      field(
        "name",
        "Fee name",
        ["fee", "fee name", "fee head", "head", "particulars", "description", "name"],
        terms.feeExample,
        "Bus fee",
      ),
      field("amount", "Amount", AMOUNT_HEADINGS, "1500", "700"),
      field(
        "className",
        group.one,
        [group.one, "class", "class name", "grade", "programme", "course", "applies to", "for"],
        terms.groupSample,
        "",
      ),
      field(
        "dueDate",
        "Due date",
        ["due date", "due", "due on", "last date", "pay by", "date"],
        "01/04/2026",
        "10/04/2026",
      ),
    ],
  };
}
