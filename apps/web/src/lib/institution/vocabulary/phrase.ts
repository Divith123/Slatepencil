import type { Labels, Noun, Nouns, Terms } from "./types.js";

/**
 * Product copy is written once, with concepts in braces, and said in each institution's words:
 *
 *   "That {person} was not found."        → "That learner was not found."
 *   "Add {a section} to each {group}."    → "Add a batch to each course."
 *   "{Person.many} owing"                 → "Students owing"
 *   "No {person} has the {idNumber} 12."  → "No student has the roll no. 12."
 *
 * A capital first letter capitalises the word; `.many` takes the plural; `a ` or `A ` in front
 * (`an ` too) adds the right article, whichever was written. `{{` and `}}` are a literal brace. Any other name in braces is a mistake
 * and throws, so a typo is caught by the first test that renders the sentence.
 */
export function phrase(text: string, terms: Terms): string {
  return text.replace(
    PLACEHOLDER,
    (whole, escaped: string | undefined, body: string | undefined) => {
      if (escaped) return escaped[0] as string;
      return render(body as string, terms, whole);
    },
  );
}

const PLACEHOLDER = /(\{\{|\}\})|\{([^{}]+)\}/g;

const NOUNS: readonly (keyof Nouns)[] = [
  "person",
  "group",
  "section",
  "guardian",
  "staff",
  "subject",
  "lead",
  "notice",
  "period",
  "parent",
  "institution",
  "head",
  "exam",
  "academicYear",
  "term",
  "reportCard",
];
const LABELS: readonly (keyof Labels)[] = ["idNumber", "joined", "joinDate", "admissions", "leads"];

/** Every name a template may use, for tools that check templates without rendering them. */
export const CONCEPTS: readonly string[] = [...NOUNS, ...LABELS];

function render(body: string, terms: Terms, whole: string): string {
  const match = /^(?:(an?|An?) )?([A-Za-z]+)(\.many)?$/.exec(body);
  if (!match) throw new Error(`Not a concept: ${whole}`);
  const [, article, rawKey = "", many] = match;
  const capital = rawKey[0] !== rawKey[0]?.toLowerCase();
  const key = rawKey[0]?.toLowerCase() + rawKey.slice(1);
  const word = wordOf(key, Boolean(many), terms, whole);
  const shaped = capital && !article ? word : lower(word);
  if (!article) return shaped;
  const said = `${articleFor(shaped)} ${shaped}`;
  return article[0] === "A" ? said[0]?.toUpperCase() + said.slice(1) : said;
}

function wordOf(key: string, many: boolean, terms: Terms, whole: string): string {
  if ((NOUNS as readonly string[]).includes(key)) {
    const noun = terms[key as keyof Nouns] as Noun;
    return many ? noun.many : noun.one;
  }
  if (!many && (LABELS as readonly string[]).includes(key)) return terms[key as keyof Labels];
  throw new Error(`Not a concept: ${whole}`);
}

/** "a" or "an" by how the word sounds: "an academic advisor", "a university", "a one-day course". */
export function articleFor(word: string): "a" | "an" {
  return /^[aeiou]/i.test(word) && !/^(uni|use|eu|one|onc)/i.test(word) ? "an" : "a";
}

/** A word for the middle of a sentence: "Class teacher" → "class teacher"; "Student ID" keeps "ID". */
export function lower(word: string): string {
  return word
    .split(" ")
    .map((part) => (/^[A-Z0-9.]{2,}$/.test(part) ? part : part.toLowerCase()))
    .join(" ");
}

/** A count with its noun, in the middle of a sentence: "1 student", "12 programmes". */
export const counted = (count: number, word: Noun): string =>
  `${count.toLocaleString("en-US")} ${lower(count === 1 ? word.one : word.many)}`;

/** A noun in lower case after its article, for the middle of a sentence: "an academic advisor". */
export const withArticle = (word: string): string => `${articleFor(lower(word))} ${lower(word)}`;

/** A phrase template whose values were put in safely: only `template` makes one. */
export type Template = string & { readonly __template: unique symbol };

/**
 * A template with values put into it, each kept as it was typed: a name with a brace in it is never
 * read as a concept. Use it to build a template from parts: `template\`removed ${name} as {a guardian}\``.
 * What is saved to be said later (a timeline line) must be a `Template`, so no value goes in raw.
 */
export function template(strings: TemplateStringsArray, ...values: readonly unknown[]): Template {
  return strings.reduce(
    (built, part, index) =>
      built + part + (index < values.length ? escapeBraces(String(values[index])) : ""),
    "",
  ) as Template;
}

/** Text a person typed, made safe to put into a template. */
export const escapeBraces = (text: string): string =>
  text.replace(/[{}]/g, (brace) => brace + brace);
