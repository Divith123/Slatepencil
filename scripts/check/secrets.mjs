import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

/**
 * Read-only secret scan over the files git tracks (staged and committed). It prints the file, the
 * line and the class of secret, never the matched text. Exits 1 on any finding.
 *
 * It is a tripwire for the common leaks (private keys, cloud and AI provider tokens, passwords inside
 * connection strings, committed .env files), not a substitute for a dedicated scanner.
 */

const SKIP_FILE =
  /(^|\/)(pnpm-lock\.yaml|tree\.md)$|\.(png|jpe?g|gif|webp|ico|woff2?|pdf|zip|pem)$/i;
const ALLOWED_ENV_FILE = /(^|\/)\.env\.example$/;

/** Placeholders that appear in docs and examples; a credential written as one of these is fake. */
const PLACEHOLDER =
  /^(<[^>]*>|\$\{?\w+\}?|\{\{.*\}\}|PASSWORD|password|USER|user|pass|secret|test|x|y|\*+|\.\.\.)$/i;

const RULES = [
  { kind: "private key block", pattern: /-----BEGIN (?:[A-Z]+ )?PRIVATE KEY-----/ },
  { kind: "AWS access key id", pattern: /\b(?:AKIA|ASIA)[0-9A-Z]{16}\b/ },
  { kind: "Anthropic API key", pattern: /\bsk-ant-[A-Za-z0-9_-]{20,}/ },
  { kind: "OpenAI-style API key", pattern: /\bsk-(?:proj-)?[A-Za-z0-9]{32,}\b/ },
  {
    kind: "GitHub token",
    pattern: /\b(?:gh[pousr]_[A-Za-z0-9]{36,}|github_pat_[A-Za-z0-9_]{50,})\b/,
  },
  { kind: "Slack token", pattern: /\bxox[abprs]-[A-Za-z0-9-]{10,}/ },
  { kind: "Modal token", pattern: /\b(?:ak|as)-[A-Za-z0-9]{20,}\b/ },
];

const CONNECTION_STRING =
  /\b(postgres(?:ql)?|redis|rediss|mysql|mongodb(?:\+srv)?):\/\/([^:/\s@'"`]+):([^@\s'"`]+)@([^\s'"`/:?]+)/g;

/** `const OWNER_PASSWORD = "…"`: a real login written into source. Test fixtures are exempt. */
const PASSWORD_CONSTANT = /\b[A-Z][A-Z0-9_]*(?:PASSWORD|PASSWD)\s*=\s*["'`][^"'`$]{8,}["'`]/;
const TEST_FILE = /(\.spec\.|\.test\.|\.e2e-spec\.|(^|\/)test\/)/;

function trackedFiles() {
  const out = execFileSync("git", ["ls-files", "-z"], {
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  return out.split("\0").filter(Boolean);
}

function isLoopbackOrPlaceholderHost(host) {
  return /^(localhost|127\.0\.0\.1|\[::1\]|example\.\w+|HOST|host|[a-z-]+-postgres|[a-z-]+-valkey)$/i.test(
    host,
  );
}

const findings = [];

for (const file of trackedFiles()) {
  if (/(^|\/)\.env(\.|$)/.test(file) && !ALLOWED_ENV_FILE.test(file)) {
    findings.push({ file, line: 0, kind: "committed environment file" });
    continue;
  }
  if (SKIP_FILE.test(file) || file.startsWith("reference/")) continue;

  let text;
  try {
    text = readFileSync(file, "utf8");
  } catch {
    continue; // deleted in the working tree, or unreadable
  }
  if (text.includes("\0")) continue; // binary

  const lines = text.split("\n");
  lines.forEach((line, index) => {
    for (const rule of RULES) {
      if (rule.pattern.test(line)) findings.push({ file, line: index + 1, kind: rule.kind });
    }
    if (!TEST_FILE.test(file) && PASSWORD_CONSTANT.test(line)) {
      findings.push({ file, line: index + 1, kind: "hard-coded password" });
    }
    for (const match of line.matchAll(CONNECTION_STRING)) {
      const [, , , password, host] = match;
      // Passwords under 8 characters are test fixtures (`u:p@host`); no real credential is that short.
      if (password.length < 8 || PLACEHOLDER.test(password) || isLoopbackOrPlaceholderHost(host)) {
        continue;
      }
      findings.push({ file, line: index + 1, kind: "password inside a connection string" });
    }
  });
}

if (findings.length === 0) {
  console.log("check-secrets: no findings");
} else {
  for (const finding of findings) {
    console.error(`check-secrets: ${finding.file}:${finding.line || "-"} ${finding.kind}`);
  }
  console.error(`check-secrets: ${findings.length} finding(s). Values are never printed.`);
  process.exitCode = 1;
}
