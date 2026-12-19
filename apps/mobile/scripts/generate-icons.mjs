#!/usr/bin/env node
/**
 * Generates the mobile icon data (src/icons/generated.ts) from Remix Icon's SVG files
 * (node_modules/remixicon/icons). Icons are kept as { viewBox, elements } data and drawn
 * with react-native-svg by src/icons/icon.tsx.
 * Run `pnpm --filter mobile run icons`; `pnpm --filter mobile run icons:check` fails when the file is stale.
 */
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const iconsRoot = join(root, "node_modules/remixicon/icons");
const outputFile = join(root, "src/icons/generated.ts");
const isCheck = process.argv.includes("--check");

/** Mobile icon keys and the Remix Icon id behind each (fill when the tab bar needs one). */
const ICONS = {
  add: { line: "add" },
  approvals: { line: "checkbox-circle", fill: "checkbox-circle" },
  arrowRight: { line: "arrow-right" },
  attachment: { line: "attachment" },
  attendance: { line: "user-follow", fill: "user-follow" },
  bell: { line: "notification-2", fill: "notification-2" },
  calendar: { line: "calendar-2" },
  chat: { line: "chat-1" },
  check: { line: "check" },
  children: { line: "user-heart", fill: "user-heart" },
  close: { line: "close" },
  down: { line: "arrow-down-s" },
  fees: { line: "wallet", fill: "wallet" },
  passkey: { line: "fingerprint" },
  phone: { line: "smartphone" },
  group: { line: "group-2" },
  hamburger: { line: "menu" },
  browse: { line: "apps-2", fill: "apps-2" },
  heart: { line: "heart", fill: "heart" },
  home: { line: "home-smile", fill: "home-smile" },
  info: { line: "information" },
  insights: { line: "bar-chart-box", fill: "bar-chart-box" },
  left: { line: "arrow-left-s" },
  lock: { line: "lock" },
  mail: { line: "mail" },
  me: { line: "user-3", fill: "user-3" },
  messages: { line: "send-ins", fill: "send-ins" },
  mic: { line: "mic" },
  more: { line: "more-2" },
  notices: { line: "megaphone", fill: "megaphone" },
  pin: { line: "map-pin" },
  profile: { line: "user" },
  repeat: { line: "repeat" },
  share: { line: "share" },
  scrollUp: { line: "arrow-up" },
  up: { line: "arrow-up-s" },
  roleAdmin: { line: "shield-check" },
  roleAdvisor: { line: "group" },
  roleParent: { line: "user-heart" },
  roleStudent: { line: "graduation-cap" },
  roleTeacher: { line: "book-2" },
  results: { line: "bar-chart", fill: "bar-chart" },
  right: { line: "arrow-right-s" },
  search: { line: "search-2" },
  services: { line: "file-shield", fill: "file-shield" },
  send: { line: "send-plane" },
  sparkles: { line: "sparkling" },
  students: { line: "group", fill: "group" },
  team: { line: "group-3", fill: "group-3" },
  timetable: { line: "alarm", fill: "alarm" },
  typeCollege: { line: "graduation-cap" },
  typeOther: { line: "star" },
  typeSchool: { line: "school" },
  typeTraining: { line: "book-2" },
  typeUniversity: { line: "bank" },
};

const files = [];
const walk = (dir) => {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) walk(path);
    else if (entry.name.endsWith(".svg")) files.push(path);
  }
};
walk(iconsRoot);

/** id without the -line/-fill suffix -> { line?: path, fill?: path } */
const byId = new Map();
for (const file of files) {
  const base = file
    .split("/")
    .pop()
    .replace(/\.svg$/, "");
  // Some Remix icons have a single drawing and no -line/-fill suffix (hashtag, list-unordered).
  const style = base.endsWith("-fill") ? "fill" : "line";
  const id = base.replace(/-(fill|line)$/, "");
  const entry = byId.get(id) ?? {};
  entry[style] = file;
  byId.set(id, entry);
}

const parseSvg = (path) => {
  const svg = readFileSync(path, "utf8");
  const viewBox = svg.match(/viewBox="([^"]+)"/)?.[1];
  if (!viewBox) throw new Error(`${path}: no viewBox`);
  const body = svg.replace(/^[\s\S]*?<svg[^>]*>/, "").replace(/<\/svg>\s*$/, "");
  const elements = [];
  const elementRe = /<(path|circle|rect|line|polyline|polygon|ellipse)\s+([^>]*?)\/?>/g;
  for (const match of body.matchAll(elementRe)) {
    const attributes = {};
    for (const attr of match[2].matchAll(/([a-zA-Z-]+)="([^"]*)"/g)) {
      attributes[attr[1]] = attr[2];
    }
    // Remix SVGs carry fill="currentColor" on the root; the drawn shapes inherit it,
    // so each element states it for the react-native renderer.
    if (attributes.fill === undefined) attributes.fill = "currentColor";
    elements.push({ tag: match[1], attributes });
  }
  if (elements.length === 0) throw new Error(`${path}: no drawable elements`);
  return { viewBox, elements };
};

const resolve = (id, style, key) => {
  const file = byId.get(id)?.[style];
  if (!file) throw new Error(`Unknown Remix Icon: ${key} -> ${id}-${style}`);
  return parseSvg(file);
};

const entries = Object.entries(ICONS).toSorted(([a], [b]) => a.localeCompare(b));
const lines = [
  "// Generated by scripts/generate-icons.mjs from remixicon SVGs. Do not edit manually.",
  "// Regenerate with: pnpm --filter mobile run icons.",
  "",
  `export const icons = {`,
  ...entries.map(([key, { line }]) => {
    const { viewBox, elements } = resolve(line, "line", key);
    return `  ${key}: ${JSON.stringify({ name: line, viewBox, elements })} as const,`;
  }),
  "} as const;",
  "",
  `/** The fill version of each tab's icon, which the tab bar shows while that tab is open. */`,
  `export const filledIcons = {`,
  ...entries
    .filter(([, { fill }]) => fill)
    .map(([key, { fill }]) => {
      const { viewBox, elements } = resolve(fill, "fill", key);
      return `  ${key}: ${JSON.stringify({ name: fill, viewBox, elements })} as const,`;
    }),
  "} as const;",
  "",
].join("\n");

if (isCheck) {
  if (!existsSync(outputFile) || readFileSync(outputFile, "utf8") !== lines) {
    console.error(`${outputFile} is stale. Run: pnpm --filter mobile run icons`);
    process.exit(1);
  }
  console.log("Icon data is current.");
} else {
  writeFileSync(outputFile, lines);
  console.log(
    `Icon data written: ${entries.length} icons, ${entries.filter(([, v]) => v.fill).length} filled.`,
  );
}
