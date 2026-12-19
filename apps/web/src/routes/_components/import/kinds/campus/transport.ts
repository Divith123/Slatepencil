import { lower, type Terms } from "@/lib/institution/terms";
import { admissionField, field, type KindDefinition } from "../fields";

export function transportDefinition(terms: Terms): KindDefinition {
  return {
    kind: "transport",
    path: "transport",
    maxRows: 2000,
    noun: { one: "Seat", many: "Seats" },
    intro: `Who sits where on the bus, one row for each seat. Add the ${lower(terms.person.many)} and the routes first.`,
    nameKeys: ["admissionNumber"],
    templateFile: "transport-seats-template.csv",
    fields: [
      admissionField(terms),
      field("routeCode", "Route code", ["route", "route code", "bus route", "code"], "R1", "R2"),
      field(
        "stopName",
        "Stop",
        ["stop", "stop name", "pickup point", "boarding point"],
        "Main Gate",
        "Bus Stand",
      ),
    ],
  };
}
