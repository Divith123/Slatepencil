import { lower, type Terms } from "@/lib/institution/terms";
import { field, first, second, type KindDefinition } from "../fields";

export function subjectsDefinition(terms: Terms): KindDefinition {
  return {
    kind: "subjects",
    path: "subjects",
    maxRows: 300,
    noun: terms.subject,
    intro: `One row for each ${lower(terms.subject.one)}. Ones you already teach are left as they are.`,
    nameKeys: ["name"],
    templateFile: `${lower(terms.subject.many)}-template.csv`,
    fields: [
      field(
        "name",
        `${terms.subject.one} name`,
        [
          terms.subject.one,
          `${terms.subject.one} name`,
          "subject",
          "subject name",
          "course",
          "module",
          "name",
        ],
        first(terms.subjectExample),
        second(terms.subjectExample),
      ),
      field(
        "code",
        "Short code",
        ["code", "short code", "subject code", "abbreviation", "short name"],
        "",
        "",
      ),
    ],
  };
}
