import { field, type KindDefinition } from "../fields";

export function booksDefinition(): KindDefinition {
  return {
    kind: "books",
    path: "books",
    maxRows: 300,
    noun: { one: "Book", many: "Books" },
    intro:
      "One row for each title on the shelf. Titles you already hold only get their copies topped up.",
    nameKeys: ["title"],
    templateFile: "books-template.csv",
    fields: [
      field(
        "title",
        "Title",
        ["title", "book", "book title", "name"],
        "The Jungle Book",
        "Malgudi Days",
      ),
      field("author", "Author", ["author", "writer", "by"], "Rudyard Kipling", "R. K. Narayan"),
      field("isbn", "ISBN", ["isbn", "isbn number", "isbn-13", "isbn-10"], "978-0141-182-1", ""),
      field("category", "Category", ["category", "type", "kind", "shelf"], "Fiction", "Textbook"),
      field("copies", "Copies", ["copies", "count", "number of copies", "stock"], "12", "8"),
    ],
  };
}
