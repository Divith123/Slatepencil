import { readdirSync, readFileSync, statSync } from "node:fs";
import ts from "typescript";
import { join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

/**
 * Product text says concepts, never one institution's words. A school says "class", a college
 * "programme", a training centre "batch"; so copy is written with `{group}` (a phrase template, see
 * `phrase` in the portal vocabulary) or with `terms.group`, and the institution's vocabulary
 * says it. This check reads every string a person may read in the portal, and fails on a concept word written out: "That student was not found" instead of
 * "That {person} was not found".
 *
 * What is meant to stay as written (the vocabulary's own data, spreadsheet column synonyms, the
 * names of institution types) is listed in ALLOWED with a reason. A new entry needs one too.
 */

const root = fileURLToPath(new URL("../..", import.meta.url));

const SOURCES = ["apps/web/src"];

/** Words that are concepts: each has a placeholder (`{person}`, `{group}`, `{staff}` and so on). */
const CONCEPT =
  /\b(students?|pupils?|class(?:es)?|sections?|teachers?|guardians?|parents?|exams?|schools?|principals?|notices?|subjects?|report cards?|academic years?|admission numbers?|admission no\.?|roll no\.?)\b/i;

/** Files whose strings are the words themselves, or are matched against what people typed. */
const ALLOWED_FILES = {
  "apps/web/src/lib/institution/":
    "the vocabulary: kinds of institution, its rules and its examples are the words themselves",
  "apps/web/src/routes/_components/import/kinds/":
    "spreadsheet column synonyms, matched against the headings people actually write",
  "apps/web/src/routes/_workspace/students/_lib/import/":
    "spreadsheet column synonyms, matched against the headings people actually write",
  "apps/web/src/routes/_workspace/staff/_lib/import/":
    "spreadsheet column synonyms, matched against the headings people actually write",
  "apps/web/src/routes/_workspace/_lib/nav/contract/spec-trees.ts":
    "a copy of SIDEBAR.md's trees, which the navigation is tested against",
  "apps/web/src/routes/_auth/_lib/legal-docs.ts": "the terms of service, a legal text",
  "apps/web/src/routes/onboarding/_components/shared/fields/education-icons.tsx":
    "names of icons, not text a person reads",
  "apps/web/src/routes/_workspace/settings/integrations/_components/keys/usage-guide.tsx":
    "names the roster API's resources, which are OneRoster's own words",
};

/** Single strings that stay as written, by the file they are in. */
const ALLOWED_TEXT = {
  "apps/web/src/routes/_workspace/_lib/nav/search/search-items.ts": {
    "class teacher": "a search keyword: people type the word they know",
    "report card": "a search keyword: people type the word they know",
    "academic year": "a search keyword: people type the word they know",
  },
  "apps/web/src/routes/_workspace/_lib/nav/areas/people.ts": {
    "Student support": "a section title fixed by SIDEBAR.md for every kind of institution",
  },
  "apps/web/src/routes/_workspace/_lib/nav/areas/finance.ts": {
    "Student finance": "a section title fixed by SIDEBAR.md for every kind of institution",
  },
  "apps/web/src/lib/directory/students.ts": {
    Guardian: "a family relation (father, mother, guardian), not the concept",
  },
  "apps/web/src/routes/onboarding/_components/steps/step-type.tsx": {
    School: "the name of a type of institution, chosen before there are any words",
    "This sets the words we use, like class or programme.": "it names the words themselves",
  },
};

/** Calls whose strings are not read by a person in the product. */
const QUIET_CALLS =
  /^(ApiOperation|ApiProperty|ApiPropertyOptional|ApiResponse|ApiQuery|ApiParam|ApiTags|ApiHeader|describe|it|test|expect|sql|console\.\w+|this\.logger\.\w+|logger\.\w+|Logger|require|import)$/;

/** Properties whose values are names in code, not text. */
const QUIET_KEYS =
  /^(id|key|kind|type|href|path|className|storageKey|name|field|permission|module|role|status|segment|value|stage|icon|figure|variant|color|tone|layer|channel|targetType|sort|queue)$/;

const files = [];
const walk = (dir) => {
  for (const entry of readdirSync(dir)) {
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) {
      if (!/^(node_modules|dist|generated|\.next.*)$/.test(entry)) walk(path);
    } else if (/\.(ts|tsx)$/.test(entry) && !/\.(test|spec|e2e-spec|d)\.tsx?$/.test(entry)) {
      files.push(path);
    }
  }
};
for (const source of SOURCES) walk(join(root, source));

const allowedFile = (rel) =>
  Object.keys(ALLOWED_FILES).some((prefix) => rel === prefix || rel.startsWith(prefix));

/** The text of a literal with every template placeholder and `${…}` taken out. */
const plain = (text) =>
  text
    .replace(/\{\{|\}\}/g, "")
    .replace(/\{[^{}]*\}/g, " ")
    // The name of the product's portal for families.
    .replace(/\bparent portal\b/gi, " ");

function quiet(node) {
  for (let up = node.parent; up; up = up.parent) {
    if (ts.isImportDeclaration(up) || ts.isExportDeclaration(up) || ts.isLiteralTypeNode(up))
      return true;
    if (ts.isCallExpression(up) || ts.isNewExpression(up) || ts.isDecorator(up)) {
      const callee = (ts.isDecorator(up) ? up.expression : up).expression?.getText?.() ?? "";
      if (QUIET_CALLS.test(callee.replace(/\(.*$/s, ""))) return true;
      if (/^css$|^cx$|^cva$|^sva$/.test(callee)) return true;
    }
    if (ts.isTaggedTemplateExpression(up) && /sql/.test(up.tag.getText())) return true;
    if (ts.isPropertyAssignment(up) && up.initializer && node.pos >= up.initializer.pos) {
      if (QUIET_KEYS.test(up.name.getText().replace(/["']/g, ""))) return true;
    }
    if (ts.isPropertyAssignment(up) && up.name === node) return true;
    if (ts.isJsxAttribute(up))
      return QUIET_KEYS.test(up.name.getText()) || /^(data-|on[A-Z])/.test(up.name.getText());
    if (ts.isElementAccessExpression(up) || ts.isCaseClause(up)) return true;
    if (ts.isBinaryExpression(up) && /===|!==|==|!=/.test(up.operatorToken.getText())) return true;
  }
  return false;
}

const problems = [];
const allowedTextUsed = new Set();
for (const file of files) {
  const rel = relative(root, file).split(sep).join("/");
  if (allowedFile(rel)) continue;
  const source = readFileSync(file, "utf8");
  const tree = ts.createSourceFile(
    file,
    source,
    ts.ScriptTarget.Latest,
    true,
    file.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS,
  );
  const visit = (node) => {
    let text = null;
    if (ts.isJsxText(node)) text = node.text.trim();
    else if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) text = node.text;
    else if (ts.isTemplateExpression(node)) {
      text = [node.head.text, ...node.templateSpans.map((span) => span.literal.text)].join("{x}");
    }
    // A single lower-case word is a name in code ("student", "class"); a capitalised one is a label.
    const codeName = /^[a-z:][\w./:@{}-]*$/.test(text?.trim() ?? "");
    const path = /(^|\s)\/?[\w{}-]*\/[\w{}-]+\//.test(text ?? "") || (text ?? "").startsWith("/");
    if (text && CONCEPT.test(plain(text)) && !codeName && !path && !quiet(node)) {
      const said = text.replace(/\s+/g, " ").trim();
      if (ALLOWED_TEXT[rel]?.[said]) allowedTextUsed.add(`${rel}\0${said}`);
      else {
        const { line } = tree.getLineAndCharacterOfPosition(node.getStart());
        problems.push(`${rel}:${line + 1}  "${said.slice(0, 120)}"`);
      }
    }
    if (!ts.isTemplateExpression(node)) ts.forEachChild(node, visit);
  };
  visit(tree);
}

for (const [rel, texts] of Object.entries(ALLOWED_TEXT)) {
  for (const said of Object.keys(texts)) {
    if (!allowedTextUsed.has(`${rel}\0${said}`)) {
      problems.push(
        `ALLOWED_TEXT lists "${said}" in ${rel}, which no longer says it: remove the entry`,
      );
    }
  }
}

if (problems.length > 0) {
  console.error(
    `check-vocabulary: ${problems.length} string(s) write out a concept word. Say the concept instead:\n` +
      `a phrase template ("That {person} was not found.", rendered with phrase/usePhrase/the API's\n` +
      `VocabularyService) or the institution's terms (terms.person.one). If the word truly must stay,\n` +
      `add it to ALLOWED_TEXT in scripts/check/vocabulary.mjs with a reason.\n\n  ` +
      problems.join("\n  "),
  );
  process.exit(1);
}
console.log(
  `check-vocabulary: ${files.length} files, every concept said in the institution's words.`,
);
