import type { MailContent, Note } from "./content.js";
import {
  badge,
  band,
  button,
  closing,
  corners,
  digits,
  escapeHtml,
  FACE,
  fallbackLink,
  font,
  gap,
  mascot,
  pad,
  para,
  pill,
  small,
  spacer,
  table,
  title,
} from "./blocks.js";
import { COLOR, RADIUS, space } from "./tokens.js";

/**
 * The seven compositions. Each message type has its own, so a sign-in code, a password reset and an
 * invitation look different at a glance and share only the frame, the type and the tokens.
 */

const paragraphs = (content: MailContent, align: "left" | "center" = "left", color = COLOR.ink) =>
  content.paragraphs.map((text) => para(text, { align, color })).join("");

const fineprint = (
  content: MailContent,
  align: "left" | "center" = "center",
  color = COLOR.muted,
) => (content.fineprint ? small(content.fineprint, align, color) : "");

const noteHeading = (text: string, color = COLOR.ink) =>
  `<div style="${font(FACE.sans, 18, 26, 600, color)}">${escapeHtml(text)}</div>`;

const noteBody = (text: string, color = COLOR.ink) =>
  `<div style="${font(FACE.ui, 13, 20, 400, color)}">${escapeHtml(text)}</div>`;

/** Sign-in code: a text-and-mascot header, then one tile per digit. */
function poster(content: MailContent): string {
  const header = table(
    `<tr><td class="stack" width="60%" valign="middle" style="width:60%;padding:0 0 ${space(10)}px;">${pill(content.eyebrow, COLOR.card, "left")}${gap(20)}${title(content.heading, { size: 36, align: "left" })}${gap(12)}${paragraphs(content)}</td><td class="stack" width="40%" valign="bottom" align="center" style="width:40%;">${mascot(180)}</td></tr>`,
    'width="100%"',
    "width:100%;",
  );
  const rules = (content.notes ?? [])
    .map(
      (note) =>
        `<td class="stack" width="50%" valign="top" style="width:50%;padding:0 ${space(2)}px ${space(4)}px 0;"><div style="border-left:4px solid ${content.tone.hero};padding-left:${space(3)}px;">${noteHeading(note.heading)}${noteBody(note.body, COLOR.muted)}</div></td>`,
    )
    .join("");
  return (
    band(header, content.tone.hero, `${space(12)}px ${space(10)}px 0`) +
    band(
      digits(content.code ?? "", { tile: content.tone.panel, ink: content.tone.panelText }) +
        gap(20) +
        fineprint(content),
      COLOR.card,
      `${space(10)}px ${space(10)}px ${space(6)}px`,
    ) +
    band(table(`<tr>${rules}</tr>`, 'width="100%"', "width:100%;"), COLOR.card, pad(2)) +
    spacer(space(4)) +
    closing(content.closing)
  );
}

const stepPill = (label: string, bg: string, fg: string): string =>
  `<td align="center" bgcolor="${bg}" style="background:${bg};border-radius:${RADIUS.pill}px;padding:8px 18px;${font(FACE.sans, 13, 18, 700, fg)}">${label}</td>`;

/** Two-step code: dark opening with a step marker, then the code on a coloured floor. */
function steps(content: MailContent): string {
  const marker = table(
    `<tr>${stepPill("&#10003; Password", content.tone.hero, COLOR.ink)}<td width="32" style="width:32px;border-top:2px solid ${COLOR.muted};font-size:1px;line-height:1px;">&nbsp;</td>${stepPill("2 Code", COLOR.card, COLOR.ink)}</tr>`,
    'align="center"',
  );
  const tiles = (content.notes ?? [])
    .map(
      (note) =>
        `<td class="stack" width="50%" valign="top" style="width:50%;padding:0 ${space(3)}px ${space(4)}px 0;border-top:3px solid ${COLOR.accent};">${gap(12)}${noteHeading(note.heading)}${noteBody(note.body, COLOR.muted)}</td>`,
    )
    .join("");
  return (
    band(
      pill(content.eyebrow, content.tone.hero) +
        gap(20) +
        title(content.heading, { size: 40, color: COLOR.inverted }) +
        gap(12) +
        paragraphs(content, "center", COLOR.line) +
        gap(8) +
        marker,
      COLOR.night,
      `${space(12)}px ${space(10)}px ${space(10)}px`,
    ) +
    band(
      mascot(120) +
        gap(16) +
        digits(content.code ?? "", { tile: COLOR.card, ink: COLOR.ink }) +
        gap(20) +
        fineprint(content, "center", COLOR.ink),
      content.tone.hero,
      `${space(8)}px ${space(10)}px ${space(8)}px`,
    ) +
    band(
      table(`<tr>${tiles}</tr>`, 'width="100%"', "width:100%;"),
      COLOR.card,
      `${space(8)}px ${space(10)}px ${space(2)}px`,
    ) +
    closing(content.closing, COLOR.accentNote, COLOR.ink)
  );
}

/** Email confirmation: a letter that rests on a coloured sheet, the mascot peeking over its edge. */
function letter(content: MailContent): string {
  const code = `<table role="presentation" align="center" cellpadding="0" cellspacing="0" border="0"><tr><td align="center" style="border:2px dashed ${COLOR.ink};${corners("lg")}padding:${space(5)}px ${space(8)}px;${font(FACE.sans, 44, 52, 700, COLOR.ink)}letter-spacing:10px;text-indent:10px;background:${content.tone.panel};">${escapeHtml(content.code ?? "")}</td></tr></table>`;
  const points = (content.notes ?? [])
    .map(
      (note) =>
        `<tr><td valign="top" width="24" style="width:24px;padding:6px 0 0;"><div style="width:10px;height:10px;border-radius:5px;background:${COLOR.accent};font-size:1px;line-height:1px;">&nbsp;</div></td><td style="padding:0 0 ${space(4)}px;">${noteHeading(note.heading)}${noteBody(note.body, COLOR.muted)}</td></tr>`,
    )
    .join("");
  const sheet = table(
    `<tr><td style="padding:${space(10)}px ${space(8)}px ${space(6)}px;">${pill(content.eyebrow, content.tone.hero)}${gap(16)}${title(content.heading, { size: 36 })}${gap(12)}${paragraphs(content, "center")}${gap(8)}${code}${gap(16)}${fineprint(content)}${gap(32)}<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0">${points}</table></td></tr>`,
    'width="100%"',
    `width:100%;background:${COLOR.card};${corners("xl")}`,
  );
  return (
    band(mascot(160), content.tone.hero, `${space(10)}px ${space(10)}px 0`) +
    band(sheet, content.tone.hero, `0 ${space(6)}px ${space(10)}px`) +
    closing(content.closing)
  );
}

const switchSide = (note: Note | undefined, bg: string): string =>
  note
    ? `<td class="stack" width="46%" valign="top" bgcolor="${bg}" style="width:46%;background:${bg};${corners("lg")}padding:${space(6)}px;">${noteHeading(note.heading)}${gap(8)}${noteBody(note.body)}</td>`
    : "";

/** Email change: before and after side by side, the code between them. */
function switchOver(content: MailContent): string {
  const [before, after] = content.notes ?? [];
  const flow = table(
    `<tr>${switchSide(before, COLOR.line)}<td class="arrow" width="8%" align="center" style="width:8%;${font(FACE.sans, 28, 32, 600, COLOR.ink)}">&rarr;</td>${switchSide(after, content.tone.hero)}</tr>`,
    'width="100%"',
    "width:100%;",
  );
  const header = table(
    `<tr><td class="stack" width="70%" valign="middle" style="width:70%;">${pill(content.eyebrow, content.tone.hero, "left")}${gap(16)}${title(content.heading, { size: 40, align: "left" })}${gap(12)}${paragraphs(content)}</td><td class="stack hide" width="30%" valign="top" align="right" style="width:30%;">${mascot(140, "left")}</td></tr>`,
    'width="100%"',
    "width:100%;",
  );
  const box = table(
    `<tr><td align="center" bgcolor="${content.tone.panel}" style="background:${content.tone.panel};${corners("lg")}padding:${space(6)}px ${space(4)}px;"><div style="${font(FACE.sans, 12, 16, 700, COLOR.line)}letter-spacing:2px;text-transform:uppercase;">Your code</div>${gap(8)}<div style="${font(FACE.sans, 48, 56, 700, content.tone.panelText)}letter-spacing:12px;text-indent:12px;">${escapeHtml(content.code ?? "")}</div>${gap(8)}<div style="${font(FACE.ui, 13, 20, 400, COLOR.line)}">${escapeHtml(content.fineprint ?? "")}</div></td></tr>`,
    'width="100%"',
    "width:100%;",
  );
  return (
    band(header, COLOR.card, `${space(10)}px ${space(10)}px ${space(6)}px`) +
    band(box, COLOR.card, pad(0)) +
    band(flow, COLOR.card, `${space(8)}px ${space(10)}px ${space(10)}px`) +
    closing(content.closing, content.tone.hero, COLOR.ink)
  );
}

/** Password reset: a dark opening with the one action, then tips beside the mascot. */
function reset(content: MailContent): string {
  const tips = (content.notes ?? [])
    .map(
      (note, index) =>
        `<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0"><tr><td valign="top" width="48" style="width:48px;">${badge(index + 1)}</td><td valign="top" style="padding:0 0 ${space(5)}px;">${noteHeading(note.heading)}${gap(4)}${noteBody(note.body)}</td></tr></table>`,
    )
    .join("");
  const action = content.action;
  return (
    band(
      pill(content.eyebrow, content.tone.hero, "left") +
        gap(20) +
        title(content.heading, { size: 44, align: "left", color: COLOR.inverted }) +
        gap(16) +
        paragraphs(content, "left", COLOR.line) +
        gap(8) +
        (action ? button(action.label, action.url) : "") +
        gap(20) +
        (action ? fallbackLink(action.url, COLOR.line, content.tone.hero) : "") +
        gap(12) +
        fineprint(content, "center", COLOR.line),
      COLOR.night,
      `${space(12)}px ${space(10)}px ${space(10)}px`,
    ) +
    band(
      table(
        `<tr><td class="stack" width="62%" valign="top" style="width:62%;padding:0 ${space(4)}px 0 0;">${tips}</td><td class="stack hide" width="38%" valign="bottom" align="center" style="width:38%;">${mascot(160)}</td></tr>`,
        'width="100%"',
        "width:100%;",
      ),
      content.tone.hero,
      `${space(10)}px ${space(10)}px 0`,
    ) +
    closing(content.closing, COLOR.card, COLOR.ink)
  );
}

/** Staff invitation: a ticket with the facts of the invitation and the one action. */
function ticket(content: MailContent): string {
  const cells = (content.facts ?? [])
    .map(
      (fact, index) =>
        `<td class="stack" valign="top" style="padding:${space(5)}px ${space(4)}px;${index > 0 ? `border-left:1px solid ${COLOR.line};` : ""}"><div style="${font(FACE.ui, 11, 16, 700, COLOR.muted)}letter-spacing:1.4px;text-transform:uppercase;">${escapeHtml(fact.label)}</div>${gap(4)}<div style="${font(FACE.sans, 16, 24, 600, COLOR.ink)}">${escapeHtml(fact.value)}</div></td>`,
    )
    .join("");
  const action = content.action;
  const card = table(
    `<tr><td><table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0"><tr>${cells}</tr></table></td></tr><tr><td style="border-top:2px dashed ${COLOR.line};padding:${space(7)}px ${space(6)}px ${space(6)}px;">${action ? button(action.label, action.url) : ""}${gap(16)}${action ? fallbackLink(action.url) : ""}${gap(8)}${fineprint(content)}</td></tr>`,
    'width="100%"',
    `width:100%;border:1px solid ${COLOR.line};${corners("lg")}`,
  );
  const rows = (content.notes ?? [])
    .map(
      (note, index) =>
        `<tr><td style="padding:0 0 ${space(3)}px;"><table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0"><tr><td bgcolor="${note.color}" style="background:${note.color};${corners("lg")}padding:${space(5)}px ${space(6)}px;"><table role="presentation" cellpadding="0" cellspacing="0" border="0"><tr><td valign="top" width="48" style="width:48px;">${badge(index + 1)}</td><td valign="top">${noteHeading(note.heading)}${gap(4)}${noteBody(note.body)}</td></tr></table></td></tr></table></td></tr>`,
    )
    .join("");
  return (
    band(
      table(
        `<tr><td class="stack" width="34%" valign="bottom" style="width:34%;">${mascot(160, "left")}</td><td class="stack" width="66%" valign="middle" style="width:66%;padding:0 0 ${space(8)}px;">${pill(content.eyebrow, COLOR.card, "left")}${gap(16)}${title(content.heading, { size: 36, align: "left" })}</td></tr>`,
        'width="100%"',
        "width:100%;",
      ),
      content.tone.hero,
      `${space(10)}px ${space(10)}px 0`,
    ) +
    band(paragraphs(content), COLOR.card, `${space(8)}px ${space(10)}px 0`) +
    band(card, COLOR.card, `${space(2)}px ${space(10)}px ${space(8)}px`) +
    band(table(rows, 'width="100%"', "width:100%;"), COLOR.card, `0 ${space(10)}px ${space(8)}px`) +
    closing(content.closing)
  );
}

/** Parent portal: the school's name large, what the portal shows as chips, the mascot underneath. */
function portal(content: MailContent): string {
  const tints = [
    COLOR.orangeNote,
    COLOR.accentNote,
    COLOR.yellowSoft,
    COLOR.accentSoft,
    COLOR.orangeNote,
  ];
  const chip = (label: string, index: number, span = 1) =>
    `<td colspan="${span}" width="${span === 1 ? "49%" : "100%"}" align="center" bgcolor="${tints[index % tints.length]}" style="background:${tints[index % tints.length]};${corners("md")}padding:${space(4)}px ${space(3)}px;${font(FACE.sans, 15, 22, 600, COLOR.ink)}">${escapeHtml(label)}</td>`;
  const items = content.chips ?? [];
  const lines: string[] = [];
  for (let at = 0; at < items.length; at += 2) {
    const pair = items.slice(at, at + 2);
    const cells =
      pair.length === 2
        ? `${chip(pair[0] ?? "", at)}<td width="8" style="width:8px;font-size:1px;">&nbsp;</td>${chip(pair[1] ?? "", at + 1)}`
        : chip(pair[0] ?? "", at, 3);
    lines.push(
      `<tr>${cells}</tr><tr><td colspan="3" height="8" style="height:8px;font-size:1px;line-height:1px;">&nbsp;</td></tr>`,
    );
  }
  const action = content.action;
  const note = content.notes?.[0];
  return (
    band(
      pill(content.eyebrow, COLOR.card) +
        gap(20) +
        title(content.heading, { size: 44 }) +
        gap(16) +
        paragraphs(content, "center") +
        gap(8) +
        mascot(160),
      content.tone.hero,
      `${space(10)}px ${space(10)}px 0`,
      0,
    ) +
    band(
      `<div style="${font(FACE.sans, 13, 18, 700, COLOR.muted)}letter-spacing:1.6px;text-transform:uppercase;text-align:center;">${escapeHtml(content.chipsLabel ?? "")}</div>${gap(16)}${table(lines.join(""), 'width="100%"', "width:100%;")}`,
      COLOR.card,
      `${space(10)}px ${space(10)}px ${space(2)}px`,
    ) +
    band(
      (action ? button(action.label, action.url) : "") +
        gap(16) +
        (action ? fallbackLink(action.url) : "") +
        gap(8) +
        fineprint(content),
      COLOR.card,
      `${space(2)}px ${space(10)}px ${space(8)}px`,
    ) +
    (note
      ? band(
          `${noteHeading(note.heading)}${gap(4)}${noteBody(note.body)}`,
          note.color,
          `${space(6)}px ${space(10)}px`,
        )
      : "") +
    closing(content.closing)
  );
}

export const SCENES = { poster, steps, letter, switch: switchOver, reset, ticket, portal } as const;
