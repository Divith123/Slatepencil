import { field, type KindDefinition } from "../fields";

export function membersDefinition(): KindDefinition {
  return {
    kind: "members",
    path: "members",
    maxRows: 200,
    noun: { one: "Person", many: "People" },
    intro:
      "People to invite to work in the product. Each gets an email with a link to join. Anyone already a member is left alone.",
    nameKeys: ["email"],
    templateFile: "people-template.csv",
    fields: [
      field(
        "email",
        "Email",
        ["email", "email address", "e-mail", "mail", "official email"],
        "meera@example.com",
        "rohan@example.com",
      ),
      field(
        "role",
        "Role",
        ["role", "access", "permission", "designation", "type"],
        "Teacher",
        "Front desk",
      ),
    ],
  };
}
