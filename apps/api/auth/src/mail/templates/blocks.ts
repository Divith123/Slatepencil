import { MASCOT_SIZE, WORDMARK_SIZE } from "../assets/brand.js";
import { CID, type MailContent } from "./content.js";
import { COLOR, RADIUS, space } from "./tokens.js";

/** Fonts for the inline styles used by email clients. */
const NOTO_SANS = "'Noto Sans'";

export const FACE = { sans: NOTO_SANS, ui: NOTO_SANS, fine: NOTO_SANS } as const;

export function escapeHtml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

export const font = (
  family: string,
  size: number,
  line: number,
  weight: number,
  color: string,
): string =>
  `font-family:${family};font-size:${size}px;line-height:${line}px;font-weight:${weight};color:${color};`;

export const spacer = (height: number) =>
  `<tr><td height="${height}" style="height:${height}px;line-height:${height}px;font-size:${height}px;">&nbsp;</td></tr>`;

export const gap = (height: number) =>
  `<div style="height:${height}px;line-height:${height}px;font-size:${height}px;">&nbsp;</div>`;

const row = (inner: string, style = "") => `<tr><td style="${style}">${inner}</td></tr>`;

export const table = (inner: string, attrs = "", style = "") =>
  `<table role="presentation" cellpadding="0" cellspacing="0" border="0" ${attrs} style="${style}">${inner}</table>`;

/** A full-width band: colour edge to edge, content inset. */
export function band(inner: string, bg: string, padding: string, radius = 0): string {
  const round = radius ? `${corners("md")}` : "";
  return `<tr><td bgcolor="${bg}" style="background:${bg};${round}padding:${padding};">${inner}</td></tr>`;
}

export const pad = (vertical: number, horizontal = 10) =>
  `${space(vertical)}px ${space(horizontal)}px`;

/**
 * `@repo/ui` doubles its radii and sets `corner-shape: superellipse(2.2)` wherever the browser draws
 * squircles, and keeps the plain radius elsewhere. A mail cannot ask the browser first, so it states
 * both: clients that draw squircles (Chromium) get the corner, the rest a rounder rectangle.
 */
export const corners = (token: "md" | "lg" | "xl") =>
  `border-radius:${RADIUS[token] * 2}px;corner-shape:superellipse(2.2);`;

type Align = "left" | "center";

export function pill(label: string, bg: string, align: Align = "center"): string {
  return table(
    `<tr><td align="center" bgcolor="${bg}" style="background:${bg};border-radius:${RADIUS.pill}px;padding:6px 16px;${font(NOTO_SANS, 12, 16, 700, COLOR.ink)}letter-spacing:1.6px;text-transform:uppercase;">${escapeHtml(label)}</td></tr>`,
    align === "center" ? 'align="center"' : "",
  );
}

export function title(
  text: string,
  {
    size = 44,
    align = "center",
    color = COLOR.ink,
  }: { size?: number; align?: Align; color?: string } = {},
): string {
  return `<h1 class="h1" style="margin:0;${font(NOTO_SANS, size, Math.round(size * 1.1), 600, color)}text-align:${align};mso-line-height-rule:exactly;">${escapeHtml(text)}</h1>`;
}

export function para(
  text: string,
  {
    align = "left",
    color = COLOR.ink,
    size = 15,
  }: { align?: Align; color?: string; size?: number } = {},
): string {
  return `<p style="margin:0 0 16px;${font(NOTO_SANS, size, Math.round(size * 1.6), 400, color)}text-align:${align};">${escapeHtml(text)}</p>`;
}

export function small(text: string, align: Align = "center", color: string = COLOR.muted): string {
  return `<div style="${font(NOTO_SANS, 13, 20, 400, color)}text-align:${align};">${escapeHtml(text)}</div>`;
}

export function mascot(width: number = MASCOT_SIZE.width, align: Align = "center"): string {
  return `<img src="cid:${CID.mascot}" width="${width}" height="${Math.round((width * MASCOT_SIZE.height) / MASCOT_SIZE.width)}" alt="Slatepencil" style="display:block;margin:${align === "center" ? "0 auto" : "0"};border:0;width:${width}px;height:auto;max-width:100%;">`;
}

/** One tile per digit, so a code reads at a glance and still copies as plain text. */
export function digits(
  value: string,
  { tile, ink, size = 40 }: { tile: string; ink: string; size?: number },
): string {
  const cell = (character: string) =>
    `<td align="center" class="digit" width="56" height="72" bgcolor="${tile}" style="width:56px;height:72px;background:${tile};${corners("md")}${font(NOTO_SANS, size, 72, 700, ink)}">${escapeHtml(character)}</td>`;
  const between = `<td class="gap" width="8" style="width:8px;font-size:1px;line-height:1px;">&nbsp;</td>`;
  return `${table(`<tr>${Array.from(value, cell).join(between)}</tr>`, 'align="center"')}`;
}

/**
 * The `Button` of `@repo/ui` as `color="accent" variant="solid" size="lg"`: 48px tall, 20px of
 * padding, Noto Sans medium at 16px, white on the accent solid, a 1px edge of 4% black, `md` corners.
 */
export function button(label: string, url: string): string {
  const width = Math.round(label.length * 9) + space(10);
  const href = escapeHtml(url);
  const face = `font-family:${FACE.fine};font-size:16px;line-height:46px;font-weight:500;color:${COLOR.inverted};`;
  return table(
    `<tr><td align="center" style="padding:0;">
        <!--[if mso]><v:roundrect xmlns:v="urn:schemas-microsoft-com:vml" xmlns:w="urn:schemas-microsoft-com:office:word" href="${href}" style="height:48px;v-text-anchor:middle;width:${width}px;" fillcolor="${COLOR.accentSolid}" arcsize="17%" stroke="f"><w:anchorlock/><center style="${face}text-align:center;">${escapeHtml(label)}</center></v:roundrect><![endif]-->
        <!--[if !mso]><!--><a class="btn" href="${href}" target="_blank" style="display:inline-block;box-sizing:border-box;height:48px;padding:0 ${space(5)}px;background:${COLOR.accentSolid};border:1px solid rgba(0,0,0,0.04);${corners("md")}${face}text-align:center;text-decoration:none;white-space:nowrap;-webkit-text-size-adjust:none;">${escapeHtml(label)}</a><!--<![endif]-->
      </td></tr>`,
    'align="center"',
  );
}

export function fallbackLink(
  url: string,
  color: string = COLOR.muted,
  link: string = COLOR.link,
): string {
  return `<div style="${font(NOTO_SANS, 12, 18, 400, color)}text-align:center;">If the button does not open, paste this link into your browser:<br><a href="${escapeHtml(url)}" style="color:${link};word-break:break-all;text-decoration:none;">${escapeHtml(url)}</a></div>`;
}

export function badge(
  number: number | string,
  bg: string = COLOR.ink,
  fg: string = COLOR.inverted,
): string {
  return table(
    `<tr><td align="center" width="32" height="32" bgcolor="${bg}" style="width:32px;height:32px;background:${bg};border-radius:${RADIUS.pill}px;${font(NOTO_SANS, 14, 32, 700, fg)}">${number}</td></tr>`,
  );
}

export function closing(
  lines: readonly string[],
  bg: string = COLOR.night,
  fg: string = COLOR.inverted,
): string {
  const body = lines
    .map(
      (line) =>
        `<p style="margin:0 0 12px;${font(NOTO_SANS, 13, 20, 400, fg)}">${escapeHtml(line)}</p>`,
    )
    .join("");
  return band(body, bg, `${space(10)}px ${space(10)}px ${space(7)}px`);
}

function footer(homeUrl: string): string {
  const centred = `${font(NOTO_SANS, 12, 20, 400, COLOR.ink)}text-align:center;`;
  return (
    spacer(32) +
    row(
      `<a href="${escapeHtml(homeUrl)}" style="color:${COLOR.ink};text-decoration:none;">Open Slatepencil</a>`,
      centred,
    ) +
    spacer(16) +
    row(
      `Slatepencil, the school ERP by ONEDOT.<br>© ${new Date().getFullYear()} ONEDOT. All rights reserved.`,
      centred,
    ) +
    spacer(20) +
    row(
      "You received this email because someone used this address with Slatepencil.",
      `padding:0 24px;${font(NOTO_SANS, 10, 16, 400, COLOR.muted)}text-align:center;`,
    ) +
    spacer(40)
  );
}

const HEAD = `<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="X-UA-Compatible" content="IE=edge">
<meta name="x-apple-disable-message-reformatting">
<meta name="format-detection" content="telephone=no,address=no,email=no,date=no,url=no">
<meta name="color-scheme" content="light only">
<meta name="supported-color-schemes" content="light only">
<link href="https://fonts.googleapis.com/css2?family=Noto+Sans:wght@400;500;600;700&amp;display=swap" rel="stylesheet">
<!--[if mso]><xml><o:OfficeDocumentSettings><o:AllowPNG/><o:PixelsPerInch>96</o:PixelsPerInch></o:OfficeDocumentSettings></xml><![endif]-->
<style>
  html,body{margin:0!important;padding:0!important;font-family:'Noto Sans'}
  *{-ms-text-size-adjust:100%;-webkit-text-size-adjust:100%}
  table,td{mso-table-lspace:0!important;mso-table-rspace:0!important}
  img{-ms-interpolation-mode:bicubic}
  a{text-decoration:none}
  .btn:hover{background:${COLOR.accentSolidHover}!important}
  .btn:focus-visible{outline:2px solid ${COLOR.accent};outline-offset:1px}
  @media screen and (max-width:639px){
    .email-container{width:100%!important}
    .stack{display:block!important;width:100%!important;max-width:100%!important;box-sizing:border-box}
    .stack-center{text-align:center!important}
    .h1{font-size:32px!important;line-height:36px!important}
    .digit{width:40px!important;height:56px!important;font-size:28px!important;line-height:56px!important}
    .gap{width:4px!important}
    .arrow{display:none!important}
    .hide{display:none!important}
  }
</style>`;

/** The page every composition sits on: wordmark above, a white 640 px card, the footer below. */
export function shell(content: MailContent, rows: string): string {
  const { width, height } = WORDMARK_SIZE;
  const frame = table(
    spacer(36) +
      row(
        `<a href="${escapeHtml(content.homeUrl)}" style="text-decoration:none;"><img src="cid:${CID.wordmark}" width="${width}" height="${height}" alt="Slatepencil" style="display:block;margin:0 auto;border:0;width:${width}px;height:auto;"></a>`,
        "text-align:center;",
      ) +
      spacer(16) +
      row(
        table(rows, 'width="100%"', `width:100%;background:${COLOR.card};`),
        `background:${COLOR.card};`,
      ) +
      footer(content.homeUrl),
    'class="email-container" width="640" align="center"',
    "width:640px;max-width:640px;margin:0 auto;",
  );

  return `<!doctype html>
<html lang="en" xmlns="http://www.w3.org/1999/xhtml" xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office">
<head>
${HEAD}
<title>${escapeHtml(content.heading)}</title>
</head>
<body data-scene="${content.scene}" style="margin:0;padding:0;background:${COLOR.page};">
<div style="display:none;max-height:0;overflow:hidden;mso-hide:all;opacity:0;font-size:1px;line-height:1px;color:${COLOR.page};">${escapeHtml(content.preheader)}${"&nbsp;&zwnj;".repeat(60)}</div>
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" border="0" bgcolor="${COLOR.page}" style="background:${COLOR.page};">
<tr><td align="center" bgcolor="${COLOR.page}" style="background:${COLOR.page};">
${frame}
</td></tr>
</table>
</body>
</html>`;
}
