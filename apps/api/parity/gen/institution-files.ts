// Run under Node, from parity/legacy, because the legacy API runs on Node and Bun reads
// `Buffer.from(text, "base64")` differently:
//   cd parity/legacy && node --import ../gen/node-ts.mjs ../gen/institution-files.ts
//
// The rules for files and pictures, run through the real legacy functions
// (`records/files/files.ts`, `storage/image-data-url.ts`, `storage/public-url.ts`).
import { Buffer } from "node:buffer";
import {
  attachmentHeader,
  checkFile,
  cleanFileName,
  storageKey,
} from "../legacy/src/records/files/files.ts";
import { readImageDataUrl } from "../legacy/src/storage/image-data-url.ts";
import { publicUrlOf } from "../legacy/src/storage/public-url.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const SIGNATURES: Record<string, number[]> = {
  pdf: [0x25, 0x50, 0x44, 0x46],
  png: [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a],
  jpg: [0xff, 0xd8, 0xff, 0xe0],
  gif: [0x47, 0x49, 0x46, 0x38],
  webp: [0x52, 0x49, 0x46, 0x46, 0, 0, 0, 0, 0x57, 0x45, 0x42, 0x50],
  doc: [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1],
  zip: [0x50, 0x4b, 0x03, 0x04],
};

const NAMES = [
  "report.pdf",
  "PHOTO.JPG",
  "marks.xlsx",
  "notes.txt",
  "data.csv",
  "run.exe",
  "page.html",
  "image.svg",
  "noextension",
  ".pdf",
  "a.",
  "",
  "scan.jpeg",
  "slide.PPTX",
  "old.doc",
  "x.constructorr",
  "weird.Png",
  "a.b.c.webp",
  "réport.pdf",
  "名前.pdf",
];

function fileName(r: Rng): string {
  const base = r.pick(NAMES);
  const mess = r.pick([
    "",
    "",
    "\n",
    '"',
    "<x>",
    "a/b/",
    "..\\..\\",
    "C:\\Users\\me\\",
    "   ",
    "\u00a0",
    "\u2028",
    "...",
    "?*:|",
    "\u0007",
    "\u0085",
    "x".repeat(r.pick([10, 100, 115, 119, 120, 121, 130, 300])),
  ]);
  return r.chance(0.5) ? `${mess}${base}` : `${base}${mess}`;
}

function bytesOf(r: Rng): number[] {
  const head = r.pick(Object.values(SIGNATURES).concat([[], [0x4d, 0x5a, 0x90, 0]]));
  const tail = Array.from({ length: r.pick([0, 1, 5, 40]) }, () =>
    r.chance(0.05) ? 0 : r.int(32, 126),
  );
  return r.chance(0.1) ? [] : [...head, ...tail];
}

const hex = (bytes: Uint8Array | number[]) => Buffer.from(bytes).toString("hex");

writeFixture(
  "files_clean_name",
  "legacy/src/records/files/files.ts",
  (r) => ({ name: fileName(r) }),
  (i) => ({ name: cleanFileName(i.name) }),
  400,
);

writeFixture(
  "files_check",
  "legacy/src/records/files/files.ts",
  (r) => ({
    name: r.chance(0.7) ? cleanFileName(fileName(r)) : fileName(r),
    bytes: hex(bytesOf(r)),
  }),
  (i) => {
    const out = checkFile(i.name, Buffer.from(i.bytes, "hex"));
    return out.ok ? { ok: out.contentType } : { err: out.message };
  },
  600,
);

writeFixture(
  "files_header",
  "legacy/src/records/files/files.ts",
  (r) => ({ name: fileName(r) + r.pick(["", "😀", "é", '"q"', "\\", "'(*)!~"]) }),
  (i) => ({ header: attachmentHeader(i.name) }),
  400,
);

writeFixture(
  "files_key",
  "legacy/src/records/files/files.ts",
  (r) => ({
    workspace: r.pick(["w1", "ws-2", "x".repeat(30)]),
    type: r.pick(["student", "staff", "applicant"]),
    target: r.pick(["t1", "s-9"]),
    name: fileName(r),
  }),
  (i) => {
    const key = storageKey(i.workspace, i.type, i.target, i.name);
    const head = `workspaces/${i.workspace}/records/${i.type}/${i.target}/`;
    return {
      head: key.slice(0, head.length),
      unique: /^[0-9a-f-]{36}-/.test(key.slice(head.length)),
      tail: key.slice(head.length + 37),
    };
  },
  300,
);

writeFixture(
  "files_public_url",
  "legacy/src/storage/public-url.ts",
  (r) => ({
    endpoint: r.pick([
      "http://s3.local:9000",
      "https://abc.storage.supabase.co/storage/v1/s3",
      "https://a/b.storage.supabase.co",
      "HTTPS://ABC.storage.supabase.co",
      "http://x.storage.supabase.com",
      "",
    ]),
    bucket: r.pick(["assets", "b-1"]),
    key: r.pick(["a/b.png", "users/u1/avatar/x.webp", ""]),
  }),
  (i) => ({ url: publicUrlOf({ endpoint: i.endpoint, bucket: i.bucket }, i.key) }),
  120,
);

// --- images ------------------------------------------------------------------------------

const B64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const junkChars = [" ", "\n", "-", "_", "=", "!", "é", "😀", "\t", ".", "%"];

function base64Text(r: Rng): string {
  const n = r.int(0, 24);
  let out = "";
  for (let k = 0; k < n; k++) {
    out += r.chance(0.15) ? r.pick(junkChars) : B64[r.int(0, 63)];
  }
  return out;
}

writeFixture(
  "files_base64",
  "legacy/src/storage/image-data-url.ts",
  (r) => ({ text: base64Text(r) }),
  (i) => ({ hex: Buffer.from(i.text, "base64").toString("hex") }),
  600,
);

const SVGS = [
  "<svg xmlns='http://www.w3.org/2000/svg'><rect/></svg>",
  "  <?xml version='1.0'?>\n<!-- c --> <svg width='1'/>",
  "<!DOCTYPE svg PUBLIC 'x'><svg></svg>",
  "<SVG>\n</SVG>",
  '<svg onload="x()"></svg>',
  "<svg><script>1</script></svg>",
  "<svg><ScRiPt>1</ScRiPt></svg>",
  "<svg><foreignObject/></svg>",
  "<svg><a href='javascript:alert(1)'/></svg>",
  "<svg>&#x41;</svg>",
  "<svg\tonclick = 'x'></svg>",
  "<svg><!ENTITY x></svg>",
  "<html><svg></svg></html>",
  "<svgx/>",
  "\ufeff<svg/>",
  "\u0085<svg/>",
  "<svg><ſcript>1</ſcript></svg>",
  "<svg>Kelvin K script</svg>",
  "",
  "x".repeat(100 * 1024 + 1),
];

function dataUrl(r: Rng): string {
  const kind = r.int(0, 9);
  if (kind <= 3) {
    const type = r.pick(["png", "jpg", "gif", "webp"]);
    const sig = SIGNATURES[type === "jpg" ? "jpg" : type] ?? [];
    const good = r.chance(0.7) ? sig : [0x4d, 0x5a];
    const body = Buffer.from([
      ...good,
      ...Array.from({ length: r.int(0, 20) }, () => r.int(0, 255)),
    ]);
    const mime = { png: "image/png", jpg: "image/jpeg", gif: "image/gif", webp: "image/webp" }[
      type
    ];
    const claimed = r.chance(0.85)
      ? mime
      : r.pick(["image/bmp", "text/html", "IMAGE/PNG", "image/x-icon"]);
    return `data:${claimed}${r.chance(0.2) ? ";charset=utf-8" : ""};base64,${body.toString("base64")}`;
  }
  if (kind <= 7) {
    const svg = r.pick(SVGS);
    return r.chance(0.5)
      ? `data:image/svg+xml;base64,${Buffer.from(svg, "utf8").toString("base64")}`
      : `data:image/svg+xml,${r.chance(0.1) ? "%E0%A4%A" : encodeURIComponent(svg)}`;
  }
  return r.pick([
    "",
    "hello",
    "data:image/png,abc",
    "data:image/png;base64,",
    "DATA:IMAGE/PNG;BASE64,iVBORw0KGgo=",
    "data:;base64,AAAA",
    `data:image/png;base64,${base64Text(r)}`,
    "data:image/svg+xml;base64,PHN2Zy8+",
  ]);
}

writeFixture(
  "files_image",
  "legacy/src/storage/image-data-url.ts",
  (r) => ({ dataUrl: dataUrl(r) }),
  (i) => {
    const out = readImageDataUrl(i.dataUrl);
    return "error" in out
      ? { err: out.error }
      : {
          ok: {
            contentType: out.image.contentType,
            extension: out.image.extension,
            bytes: out.image.bytes.toString("hex"),
          },
        };
  },
  900,
);
