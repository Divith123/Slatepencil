import { lower, type Terms } from "@/lib/institution/terms";
import { field, type KindDefinition } from "../fields";

export function classesDefinition(terms: Terms): KindDefinition {
  const group = terms.group;
  return {
    kind: "classes",
    path: "classes",
    maxRows: 500,
    noun: group,
    intro: `One row for each ${lower(group.one)}, with its ${lower(terms.section.many)} in one cell. A ${lower(group.one)} you already have only gets the ${lower(terms.section.many)} it lacks.`,
    nameKeys: ["name"],
    templateFile: `${lower(group.many)}-template.csv`,
    fields: [
      field(
        "name",
        `${group.one} name`,
        [
          group.one,
          `${group.one} name`,
          "class",
          "class name",
          "grade",
          "year",
          "standard",
          "std",
          "programme",
          "course",
          "batch",
          "name",
        ],
        terms.groupSample,
        "Class 6",
      ),
      ...(terms.hasStages
        ? [
            field(
              "stage",
              "Stage",
              ["stage", "level", "wing", "phase", "school stage"],
              "Primary",
              "Middle",
            ),
          ]
        : []),
      field(
        "sections",
        terms.section.many,
        [
          terms.section.many,
          terms.section.one,
          "sections",
          "section",
          "divisions",
          "division",
          "div",
        ],
        terms.sectionExample,
        "A, B",
      ),
      field(
        "capacity",
        `Places in each ${lower(terms.section.one)}`,
        ["places", "capacity", "seats", "strength", "limit", "max students"],
        "40",
        "",
      ),
    ],
  };
}
