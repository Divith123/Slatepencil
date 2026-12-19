#!/usr/bin/env node
// A local-only SMTP inbox for checking Slatepencil sign-up and password-reset mail during
// development. It listens on loopback, accepts any SMTP credentials, and prints each message's
// recipient, subject and plain-text body to stdout. Nothing is delivered anywhere else.
//
//   node scripts/dev-mail.mjs [port]
//
// Point the root .env at it:
//   EMAIL_DRIVER=smtp
//   SMTP_HOST=127.0.0.1
//   SMTP_PORT=1025
//   SMTP_SECURE=false
//   SMTP_USER=dev
//   SMTP_PASS=dev
import { createServer } from "node:net";

const host = "127.0.0.1";
const port = Number(process.argv[2] ?? process.env.SLATEPENCIL_DEV_MAIL_PORT ?? "1025");
if (!Number.isInteger(port) || port < 1 || port > 65535) {
  console.error("Usage: node scripts/dev-mail.mjs [port]");
  process.exit(2);
}

/** Decode the subset of RFC 2047 encoded words nodemailer produces in a Subject header. */
function decodeHeaderWords(value) {
  return value.replace(/=\?([^?]+)\?([bBqQ])\?([^?]*)\?=/g, (_, _charset, encoding, text) => {
    if (encoding.toLowerCase() === "b") {
      return Buffer.from(text, "base64").toString("utf8");
    }
    const spaced = text.replace(/_/g, " ");
    return decodeBytes(spaced);
  });
}

/** Decode quoted-printable text, keeping multi-byte UTF-8 sequences together. */
function decodeQuotedPrintable(value) {
  return decodeBytes(value);
}

function decodeBytes(value) {
  const bytes = [];
  for (let index = 0; index < value.length; index += 1) {
    const character = value[index];
    if (character === "=") {
      if (value[index + 1] === "\r" && value[index + 2] === "\n") {
        index += 2;
        continue;
      }
      if (value[index + 1] === "\n") {
        index += 1;
        continue;
      }
      const pair = value.slice(index + 1, index + 3);
      if (/^[0-9A-Fa-f]{2}$/.test(pair)) {
        bytes.push(Number.parseInt(pair, 16));
        index += 2;
        continue;
      }
    }
    for (const byte of Buffer.from(character, "utf8")) bytes.push(byte);
  }
  return Buffer.from(bytes).toString("utf8");
}

/** Split a raw MIME entity into lowercase headers (unfolded) and its body. */
function splitEntity(raw) {
  const separator = raw.search(/\r?\n\r?\n/);
  const headerText = separator === -1 ? raw : raw.slice(0, separator);
  const body = separator === -1 ? "" : raw.slice(separator).replace(/^\r?\n\r?\n/, "");
  const headers = {};
  for (const line of headerText.replace(/\r?\n[ \t]+/g, " ").split(/\r?\n/)) {
    const colon = line.indexOf(":");
    if (colon > 0)
      headers[line.slice(0, colon).trim().toLowerCase()] = line.slice(colon + 1).trim();
  }
  return { headers, body };
}

/** Decode one non-multipart MIME part to UTF-8 text. */
function decodePart({ headers, body }) {
  const encoding = (headers["content-transfer-encoding"] ?? "").toLowerCase();
  if (encoding === "base64")
    return Buffer.from(body.replace(/\s+/g, ""), "base64").toString("utf8");
  if (encoding === "quoted-printable") return decodeQuotedPrintable(body);
  return body;
}

/** Walk a message and collect decoded text/plain parts first, then text/html as a fallback. */
function textParts(entity, kind, found = { plain: [], html: [] }) {
  const contentType = (entity.headers["content-type"] ?? "text/plain").toLowerCase();
  const boundary = /boundary="?([^";]+)"?/i.exec(entity.headers["content-type"] ?? "")?.[1];
  if (contentType.startsWith("multipart/") && boundary) {
    const chunks = entity.body.split(`--${boundary}`);
    for (const chunk of chunks.slice(1)) {
      if (chunk.startsWith("--")) break;
      const part = chunk.replace(/^\r?\n/, "").replace(/\r?\n$/, "");
      textParts(splitEntity(part), kind, found);
    }
    return found;
  }
  if (contentType.startsWith("text/plain")) found.plain.push(decodePart(entity));
  else if (contentType.startsWith("text/html")) found.html.push(decodePart(entity));
  return found;
}

function describeMessage(raw) {
  const entity = splitEntity(raw);
  const to = (entity.headers.to ?? "").replace(/<[^>]+>/g, "").trim();
  const subject = decodeHeaderWords(entity.headers.subject ?? "(no subject)");
  const parts = textParts(entity, "root");
  const plain = parts.plain.join("\n").trim();
  const html = parts.html
    .join("\n")
    .replace(/<style[\s\S]*?<\/style>/gi, "")
    .replace(/<[^>]+>/g, " ")
    .replace(/\s+/g, " ")
    .trim();
  return { to, subject, body: plain || html || "(no readable text part)" };
}

/** Print one received message without the HTML styling or inline images. */
function printMessage(raw) {
  const { to, subject, body } = describeMessage(raw);
  const line = "─".repeat(72);
  process.stdout.write(`\n${line}\nTo: ${to}\nSubject: ${subject}\n${line}\n${body}\n${line}\n`);
}

function createInbox() {
  return createServer((socket) => {
    let buffer = "";
    let mode = "command";
    let authStep = null;
    let dataLines = [];
    let recipients = [];

    socket.write("220 slatepencil-dev-mail ESMTP ready\r\n");

    function resetTransaction() {
      recipients = [];
      dataLines = [];
    }

    function finishData() {
      const raw = dataLines.join("\r\n");
      resetTransaction();
      mode = "command";
      printMessage(raw);
    }

    function handleLine(rawLine) {
      const line = rawLine.endsWith("\r") ? rawLine.slice(0, -1) : rawLine;

      if (mode === "data") {
        if (line === ".") {
          finishData();
          socket.write("250 2.0.0 Message accepted for local preview\r\n");
          return;
        }
        // SMTP dot-stuffing: a line starting with ".." is a literal leading dot.
        dataLines.push(line.startsWith("..") ? line.slice(1) : line);
        return;
      }

      if (authStep === "plain") {
        authStep = null;
        socket.write("235 2.7.0 Authentication successful\r\n");
        return;
      }
      if (authStep === "login-user") {
        authStep = "login-pass";
        socket.write("334 UGFzc3dvcmQ6\r\n");
        return;
      }
      if (authStep === "login-pass") {
        authStep = null;
        socket.write("235 2.7.0 Authentication successful\r\n");
        return;
      }

      const upper = line.toUpperCase();
      if (upper.startsWith("EHLO")) {
        socket.write("250-slatepencil-dev-mail\r\n250-AUTH PLAIN LOGIN\r\n250 SIZE 52428800\r\n");
      } else if (upper.startsWith("HELO")) {
        socket.write("250 slatepencil-dev-mail\r\n");
      } else if (upper.startsWith("AUTH PLAIN")) {
        if (line.trim().split(/\s+/).length > 2)
          socket.write("235 2.7.0 Authentication successful\r\n");
        else {
          authStep = "plain";
          socket.write("334 \r\n");
        }
      } else if (upper.startsWith("AUTH LOGIN")) {
        authStep = "login-user";
        socket.write("334 VXNlcm5hbWU6\r\n");
      } else if (upper.startsWith("MAIL FROM:")) {
        socket.write("250 2.1.0 Sender accepted\r\n");
      } else if (upper.startsWith("RCPT TO:")) {
        recipients.push(line.slice(8).trim());
        socket.write("250 2.1.5 Recipient accepted\r\n");
      } else if (upper === "DATA") {
        mode = "data";
        dataLines = [];
        socket.write("354 End data with <CR><LF>.<CR><LF>\r\n");
      } else if (upper === "RSET") {
        resetTransaction();
        socket.write("250 2.0.0 Reset\r\n");
      } else if (upper === "NOOP") {
        socket.write("250 2.0.0 OK\r\n");
      } else if (upper === "QUIT") {
        socket.end("221 2.0.0 Bye\r\n");
      } else {
        socket.write("502 5.5.2 Command not implemented\r\n");
      }
    }

    socket.setEncoding("utf8");
    socket.on("data", (chunk) => {
      buffer += chunk;
      for (;;) {
        const newline = buffer.indexOf("\n");
        if (newline === -1) break;
        const line = buffer.slice(0, newline);
        buffer = buffer.slice(newline + 1);
        handleLine(line);
      }
    });
    socket.on("error", () => {});
  });
}

const server = createInbox();
server.listen(port, host, () => {
  console.log(`Local dev inbox listening on ${host}:${port} (prints mail; delivers nothing).`);
});
