---
version: alpha
name: Slatepencil
description: >-
  A calm social-messaging system anchored on one saturated blue ("#005DDA", Slatepencil Blue) and a structural ink stack of black ("#000000", ink), slate ("#405168") and steel ("#667B99") on a near-white "#F9FAFB" canvas. Every interactive element is a 999px full pill, cards sit at 12px, the floating panel at 21px, and nothing interactive is square. Text is Noto Sans in one family at every tier, set on Slatepencil's own type scale and spacing ladder. The visual language follows the Bluesky design system; the fonts, the type scale and the spacing are Slatepencil's own.

colors:
  primary: "#005DDA"
  primary-hover: "#006AFF"
  ink: "#000000"
  ink-slate: "#405168"
  ink-steel: "#667B99"
  ink-mute: "#8798B0"
  navy-deep: "#354358"
  sky-tint: "#C0DCF0"
  page: "#F9FAFB"
  canvas: "#FFFFFF"
  hairline: "#DCE2EA"
  hairline-soft: "#E5E5E0"
  field-border: "#667B99"
  scrim: "rgba(0,0,0,0.6)"
  on-primary: "#FFFFFF"
  focus-ring: "#006AFF"
  link: "#005DDA"
  divider: "#DCE2EA"
  surface-elevated: "#FFFFFF"
  shadow-color: "rgba(0,51,0,0.2)"
  modal-overlay: "rgba(0,0,0,0.55)"
  error: "#B31C3C"
  error-tint: "#FFF0F3"
  success: "#1E724C"
  success-tint: "#EFF8F2"
  warning: "#96500D"
  warning-tint: "#FFF4E9"
  info: "#20529C"
  info-tint: "#EDF3FE"

typography:
  display:
    fontFamily: "Noto Sans Variable"
    fontSize: 48px
    fontWeight: 700
    lineHeight: 1.2
    letterSpacing: "0"
  h1:
    fontFamily: "Noto Sans Variable"
    fontSize: 40px
    fontWeight: 700
    lineHeight: 1.2
    letterSpacing: "0"
  h2:
    fontFamily: "Noto Sans Variable"
    fontSize: 32px
    fontWeight: 650
    lineHeight: 1.2
    letterSpacing: "0"
  h3:
    fontFamily: "Noto Sans Variable"
    fontSize: 26px
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "0"
  h4:
    fontFamily: "Noto Sans Variable"
    fontSize: 22px
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "0"
  h5:
    fontFamily: "Noto Sans Variable"
    fontSize: 20px
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "0"
  h6:
    fontFamily: "Noto Sans Variable"
    fontSize: 18px
    fontWeight: 600
    lineHeight: 1.2
    letterSpacing: "0"
  body-l:
    fontFamily: "Noto Sans Variable"
    fontSize: 17px
    fontWeight: 400
    lineHeight: 1.4
    letterSpacing: "0"
  body:
    fontFamily: "Noto Sans Variable"
    fontSize: 15px
    fontWeight: 400
    lineHeight: 1.4
    letterSpacing: "0"
  body-s:
    fontFamily: "Noto Sans Variable"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.4
    letterSpacing: "0"
  label-l:
    fontFamily: "Noto Sans Variable"
    fontSize: 17px
    fontWeight: 600
    lineHeight: 1.4
    letterSpacing: "0"
  label:
    fontFamily: "Noto Sans Variable"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 1.4
    letterSpacing: "0"
  label-s:
    fontFamily: "Noto Sans Variable"
    fontSize: 12px
    fontWeight: 600
    lineHeight: 1.4
    letterSpacing: "0"
  caption:
    fontFamily: "Noto Sans Variable"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.4
    letterSpacing: "0"
  overline:
    fontFamily: "Noto Sans Variable"
    fontSize: 10px
    fontWeight: 600
    lineHeight: 1.4
    letterSpacing: "0"
  code:
    fontFamily: "Noto Sans Mono Variable"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.4
    letterSpacing: "0"
  numeric:
    fontFamily: "Noto Sans Variable"
    fontSize: 15px
    fontWeight: 500
    lineHeight: 1.4
    letterSpacing: "0"

rounded:
  none: "0px"
  tiny: "4px"
  card: "12px"
  panel: "21px"
  pill: "999px"

spacing:
  space-0: "0px"
  space-1: "2px"
  space-2: "4px"
  space-3: "6px"
  space-4: "8px"
  space-5: "12px"
  space-6: "16px"
  space-7: "20px"
  space-8: "24px"
  space-9: "32px"
  space-10: "40px"
  space-11: "48px"
  space-12: "64px"
  space-13: "80px"
  space-14: "96px"
  space-15: "128px"
  space-16: "10px"
  space-17: "5px"

components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    typography: "{typography.label-l}"
    rounded: "{rounded.pill}"
    padding: "0 {spacing.space-8}"
    height: "48px"
    border: "0"
  button-primary-hover:
    backgroundColor: "{colors.primary-hover}"
    textColor: "{colors.on-primary}"
    typography: "{typography.label-l}"
    rounded: "{rounded.pill}"
    padding: "0 {spacing.space-8}"
    height: "48px"
  button-secondary:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    typography: "{typography.label-l}"
    rounded: "{rounded.pill}"
    padding: "0 {spacing.space-8}"
    height: "48px"
    border: "1px solid {colors.hairline}"
  button-ghost:
    backgroundColor: "transparent"
    textColor: "{colors.ink-slate}"
    typography: "{typography.body-l}"
    rounded: "{rounded.pill}"
    padding: "0 {spacing.space-8}"
    height: "48px"
    border: "0"
  language-chip:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink-slate}"
    typography: "{typography.body-s}"
    rounded: "{rounded.pill}"
    padding: "0 {spacing.space-6}"
    height: "40px"
    border: "1px solid {colors.hairline}"
  auth-modal:
    backgroundColor: "{colors.page}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.panel}"
    padding: "{spacing.space-8}"
    border: "1px solid {colors.hairline}"
  modal-scrim:
    backgroundColor: "{colors.modal-overlay}"
    padding: "0"
  hero-heading:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    typography: "{typography.h3}"
    padding: "0"
  hero-tagline:
    backgroundColor: "transparent"
    textColor: "{colors.ink-slate}"
    typography: "{typography.body}"
    padding: "0"
  wordmark:
    backgroundColor: "transparent"
    textColor: "{colors.sky-tint}"
    typography: "{typography.h4}"
    padding: "0"
  text-input:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    typography: "{typography.body-l}"
    rounded: "{rounded.pill}"
    padding: "0 {spacing.space-6}"
    height: "52px"
    border: "1px solid {colors.field-border}"
  text-input-focus:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    typography: "{typography.body-l}"
    rounded: "{rounded.pill}"
    padding: "0 {spacing.space-6}"
    height: "52px"
    border: "1px solid {colors.focus-ring}"
  text-input-error:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    typography: "{typography.body-l}"
    rounded: "{rounded.pill}"
    padding: "0 {spacing.space-6}"
    height: "52px"
    border: "2px solid {colors.error}"
  feed-card:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.card}"
    padding: "{spacing.space-5}"
    border: "1px solid {colors.hairline}"
  post-attachment-image:
    backgroundColor: "{colors.hairline}"
    rounded: "{rounded.pill}"
    padding: "0"
    border: "0"
  post-meta-label:
    backgroundColor: "transparent"
    textColor: "{colors.ink-steel}"
    typography: "{typography.caption}"
    padding: "0"
  inline-link:
    backgroundColor: "transparent"
    textColor: "{colors.link}"
    typography: "{typography.body}"
    padding: "0"
  footer-link:
    backgroundColor: "transparent"
    textColor: "{colors.ink-slate}"
    typography: "{typography.body-s}"
    padding: "0"
  divider:
    backgroundColor: "{colors.divider}"
    padding: "0"
    height: "1px"
---

## Overview

Slatepencil's chrome is restrained to the point of severity. The reference composition is a single auth modal floating over a darkened photo-feed wash: the outer page is a translucent scrim `{colors.modal-overlay}` over blurred content, and the only chrome on screen is one centered `{components.auth-modal}` card at `{rounded.panel}` ("21px") corner radius. Inside the modal, an `{typography.h3}` headline sits above a short tagline, three stacked full-pill buttons follow, and a sky-tinted `{colors.sky-tint}` ("#C0DCF0") wordmark glyph anchors the header. The Slatepencil Blue voltage `{colors.primary}` ("#005DDA") lives in one place on that surface: the topmost call-to-action pill.

**Modal-as-marketing**: the design does not lead with a marketing hero, a feature grid, a testimonial wall or a pricing band. The surface is the auth card; the rest of the viewport shows what the network contains, dimmed just enough that the chrome reads cleanly. The saturation budget is a single `#005DDA` pill that carries both the brand and the conversion in one rectangle.

The typography is the second discipline. **One family at every tier**: every text role is Noto Sans, from the 48px display down to the 10px overline. No editorial serif, no display-tier swap. The variation comes from weight (400 / 500 / 600 / 650 / 700) and size only. Letter spacing is `0` across all roles. The scale is Slatepencil's own (17 roles, listed under Typography), and the spacing ladder is Slatepencil's own too; the colors, shapes and component recipes follow the Bluesky system.

This file defines the intended design. `packages/ui/design-tokens/` supplies those values to the shared stylesheets and the generated mobile palette. Use slate for small supporting text on the light page. Steel is used for field outlines and decorative details.

**Key Characteristics:**

- Singular CTA voltage: Slatepencil Blue `{colors.primary}` ("#005DDA") is the only saturated chrome color and lives on one full-pill button per screen.
- Pill-monopoly geometry: `{rounded.pill}` ("999px") on every interactive element, `{rounded.card}` ("12px") on cards, `{rounded.panel}` ("21px") on the floating panel.
- Slate-on-white ink ladder: three structural greys (`{colors.ink-slate}` "#405168", `{colors.ink-steel}` "#667B99", `{colors.ink-mute}` "#8798B0") step down from black for secondary text.
- One font family: Noto Sans (with the matching Noto family for each script) at every tier, on Slatepencil's 17-role type scale.
- Photo canvas, modal chrome: the content behind a modal is dimmed by `{colors.modal-overlay}`, never replaced by an illustrated hero band.
- Sky-tint wordmark: the soft `{colors.sky-tint}` ("#C0DCF0") is reserved for the brand glyph alone, never a button, never a chrome fill.
- Three-button auth stack: primary, secondary and ghost share one pill geometry (48px tall, 24px side padding).

## Colors

The palette splits along function lines: one saturated brand voltage, a three-step structural ink ladder for text, two off-whites for surfaces, a hairline grey for borders, a soft sky-tint reserved for the wordmark, and one deep navy used inside the gradient header strip behind the modal.

- **Slatepencil Blue (`#005DDA`)**: the singular brand voltage. Carries the primary call-to-action pill and the inline-link text color. It is also the color of the logo background and the native splash screen.
- **Ink (`#000000`)**: the dominant ink color for headlines, button labels inside the auth modal and body text on the page wash.
- **Ink-slate (`#405168`)**: the secondary text color for body paragraphs and footer links; lifts black just enough to read as a less load-bearing label.
- **Ink-steel (`#667B99`)**: the tertiary text color for post-meta timestamps, attribution lines and caption text.
- **Ink-mute (`#8798B0`)**: the lifted ash for placeholder text and disabled-state labels; the lightest readable text on the white surface.
- **Navy-deep (`#354358`)**: the deep navy that anchors the gradient header strip behind the modal.
- **Sky-tint (`#C0DCF0`)**: the soft sky-blue reserved exclusively for the wordmark glyph. Never a chrome fill, never a button.
- **Page wash (`#F9FAFB`)**: the off-white surface for the auth modal interior and the default page.
- **Hairline (`#DCE2EA`)**: a quiet border for modal edges and feed-card outlines.
- **Field border (`#667B99`)**: the resting text-input outline. It provides 4.32:1 contrast against the white field.
- **Canvas (`#FFFFFF`)**: the true white for elevated surfaces (the secondary-button fill, the post-attachment background, the feed-card surface) when they must read one step brighter than `#F9FAFB`.
- **Modal overlay (`rgba(0,0,0,0.55)`)**: the translucent black wash that dims the content behind a modal without fully obscuring it.
- **Hairline-soft (`#E5E5E0`)**: the secondary border tier for nested cards, one step lighter than the primary hairline.
- **Focus ring (`#006AFF`)**: the color of the focused input border and the 2px focus outline on pill buttons.
- **Link (`#005DDA`)**: the inline-link text color, identical to the brand voltage. There is no separate link color.
- **Scrim (`rgba(0,0,0,0.6)`)**: the darker scrim variant for the underlying photo wash when the modal sits on top.
- **Divider (`#DCE2EA`)**: identical to the hairline, exposed under its own name for the 1px rules inside the auth modal.
- **Surface-elevated (`#FFFFFF`)**: the canvas-white surface one step above the `#F9FAFB` page wash.
- **Shadow-color (`rgba(0,51,0,0.2)`)**: reserved for a rare modal-edge shadow if one is ever introduced; unused by default.
- **On-primary (`#FFFFFF`)**: the text color on top of the Slatepencil Blue pill. The only place white text appears on chrome.
- **Status colors**: `{colors.error}` ("#B31C3C"), `{colors.success}` ("#1E724C"), `{colors.warning}` ("#96500D") and `{colors.info}` ("#20529C"), each with a pale tint for its banner background. They are used for messages and validation only, never for chrome. A message always pairs its color with an icon and text.

Dark, high-contrast light and high-contrast dark modes are defined in the tokens file; this file documents the light mode.

## Typography

The app loads Noto faces from packages. The web uses a Latin-only Noto Sans face first and full Noto faces for each supported script, with Noto Sans as the final declared family. Urdu uses Noto Nastaliq Urdu when the content is marked as Urdu. Mobile registers the static Noto faces and selects the script from the rendered text. Code uses Noto Sans Mono. All declared families are Noto.

The scale has 17 roles. Headings use a 1.2 line height, everything else 1.4, and letter spacing is `0` everywhere.

| Role       | Size | Weight | Use                               |
| ---------- | ---- | ------ | --------------------------------- |
| `display`  | 48px | 700    | Largest hero text                 |
| `h1`       | 40px | 700    | Page titles on wide layouts       |
| `h2`       | 32px | 650    | Section titles                    |
| `h3`       | 26px | 600    | Screen titles, the modal headline |
| `h4`       | 22px | 600    | Sub-section titles                |
| `h5`       | 20px | 600    | Large call to action text         |
| `h6`       | 18px | 600    | Card titles                       |
| `body-l`   | 17px | 400    | Input text, lead paragraphs       |
| `body`     | 15px | 400    | Default reading text              |
| `body-s`   | 14px | 400    | Hints, links, checkbox text       |
| `label-l`  | 17px | 600    | Primary button label              |
| `label`    | 14px | 600    | Field labels                      |
| `label-s`  | 12px | 600    | Small buttons, badges             |
| `caption`  | 12px | 400    | Timestamps, meta, tab labels      |
| `overline` | 10px | 600    | Micro-labels, counts              |
| `code`     | 14px | 400    | Code, in the mono family          |
| `numeric`  | 15px | 500    | Figures that must align           |

Line heights run tight relative to size, which keeps message and post bodies dense without crowding. Weight and size do the whole register-distinction work: there is no second face.

Text scales with the system font size. A label that no longer fits wraps or truncates; the type size is never shrunk to fit one language.

## Layout

The signed-out surface is a single full-viewport page with one centered auth modal. There is no marketing column, no grid system and no testimonial band. The outer surface is a dimmed photo wash and the modal is the only chrome element with structure.

Inside the modal the layout is a vertical stack: the wordmark glyph at the top in `{colors.sky-tint}`, the `{typography.h3}` headline beneath, a one-line `{typography.body}` tagline at `{colors.ink-slate}`, then three stacked full-pill buttons separated by `{spacing.space-4}` (8px) gaps, and a language chip at the bottom. Modal padding is `{spacing.space-8}` (24px) on all four sides, the modal width caps at roughly 380 to 420px, and the corner radius is `{rounded.panel}`, one step shy of a full pill so it reads as a card rather than a button.

The back control stays in the same place throughout authentication. Mobile sign-in steps share a compact header with a consistent title and room for the lede to wrap. Standard form steps reserve title and lede space so their first field stays aligned.

**Spacing** is Slatepencil's own ladder of 18 steps: 0, 2, 4, 6, 8, 12, 16, 20, 24, 32, 40, 48, 64, 80, 96, 128, plus two off-sequence steps, 10 and 5, for values the product uses often. The 4 to 12px steps carry gaps inside controls and between stacked items, 16 and 24px carry control padding and panel padding, and 32px and above carry spacing between sections.

Touch targets are at least 44px on iOS and 48px on Android.

### Sign-in actions

Each step has one filled 48px pill for the action that advances it. Use a same-size outlined pill for an alternate sign-in method, a ghost pill for less common actions, and text links for recovery and account creation.

| Step                            | Primary action                          | Other actions                                                            |
| ------------------------------- | --------------------------------------- | ------------------------------------------------------------------------ |
| Sign in with passkeys available | Sign in with a passkey                  | Email code as the outlined alternative, device linking as a ghost action |
| Sign in without passkeys        | Use an email code                       | Device linking as a ghost action                                         |
| Enter email                     | Send code                               | Recovery link                                                            |
| Enter email code                | Verify and sign in                      | Resend and change email as ghost actions                                 |
| Link this device                | Scan on mobile, or submit a pasted link | The other mobile linking method as a ghost action                        |

Show methods the device can use. Keep device linking on a separate step with its own back control. Email codes use one field that accepts paste and autofill, and verification starts when the person chooses Verify and sign in.

## Elevation & Depth

The chrome uses no drop shadows. The modal floats on the dimmed wash through **scrim-over-photograph** layering: a `{colors.modal-overlay}` translucent black wash dims the backdrop until the modal's `#F9FAFB` surface reads as lifted above the canvas. No cast shadow is needed because a light surface against a dimmed dark surface produces the elevation contrast on its own.

Inside the modal every chrome element is flat: opaque single-fill pills on the off-white surface, a 1px `{colors.hairline}` border outlining the modal edge, and no inset shadows. The blue pill is one flat `#005DDA` fill with no gradient, the secondary pill is one flat `#FFFFFF` fill with a hairline border. Depth comes from color step and from the corner radius gap (`21px` outer panel against `999px` inner pills), never from cast shadow.

The translucent scrim is the only opacity-based effect. The modal itself is fully opaque against it. Motion is brief: feedback 110ms, micro 160ms, panel 230ms, page 300ms, and none at all when the person has asked for reduced motion.

## Shapes

The radius scale is dominated by **`999px`** full pills. Every interactive element on the chrome (primary call to action, secondary and ghost buttons, language chip, text input, the frame around an attached image) is a full pill. The chrome avoids the middle radii almost entirely.

The two load-bearing radii are **`21px`** and **`999px`**. **Panel-at-21, pill-at-999** is the system: the outer auth modal gets the `21px` corner (reads as a card), every interactive inside it gets the `999px` pill (reads as a tap target), and nested feed cards drop to `12px` (reads as a content frame). The `4px` step exists for one element, the caret and divider of the language chip, and the `0px` step appears nowhere on chrome.

## Components

- **button-primary**: Slatepencil Blue fill, white text, `{typography.label-l}`, full pill, 48px tall, 24px side padding, no border. The single primary call-to-action shape.
- **button-primary-hover**: the shared primary hover token gives the fill a lighter blue in light mode while keeping the label at AA contrast.
- **button-secondary**: canvas-white fill, ink text, `{typography.label-l}`, full pill, 48px tall, 24px side padding, 1px hairline border. The "Sign in" variant beneath the primary call to action.
- **button-ghost**: transparent fill, ink-slate text, `{typography.body-l}`, full pill, 48px tall, no border. For tertiary actions in the modal footer.
- **language-chip**: canvas-white fill, ink-slate text at `{typography.body-s}`, full pill, 40px tall, 16px side padding, 1px hairline border. The language selector at the modal footer.
- **auth-modal**: page-wash fill, ink text, `{typography.body}`, 21px corner radius, 24px padding on all sides, 1px hairline border. The single chrome element of the signed-out surface.
- **modal-scrim**: translucent black full-viewport overlay, no padding, no border. Sits between the content and the modal.
- **hero-heading**: transparent fill, ink text at `{typography.h3}`. The headline inside the modal.
- **hero-tagline**: transparent fill, ink-slate text at `{typography.body}`. The one-line subhead beneath the headline.
- **wordmark**: transparent fill, sky-tint glyph. The brand glyph at the top of the modal; the only place the soft sky-tint appears. It is artwork, not live text.
- **text-input**: canvas-white fill, ink text at `{typography.body-l}`, full pill, 52px minimum height, 16px side padding, 1px `{colors.field-border}` outline, and a permanent visible label above it.
- **text-input-focus**: same surface, focus signaled by a 1px `{colors.focus-ring}` border replacing the resting outline.
- **text-input-error**: same surface, a 2px `{colors.error}` border, and a message under the field with an icon and text, announced to screen readers.
- **feed-card**: canvas-white fill, ink text at `{typography.body}`, 12px corner radius, 12px padding, 1px hairline border. The wrapper for post content.
- **post-attachment-image**: hairline-grey placeholder fill, full-pill radius, no padding, no border. Photographs attached to posts render inside a fully rounded frame.
- **post-meta-label**: transparent fill, ink-steel text at `{typography.caption}`. Timestamps, repost counts and attribution lines.
- **inline-link**: transparent fill, link text at `{typography.body}`. Hyperlink runs are always Slatepencil Blue.
- **footer-link**: transparent fill, ink-slate text at `{typography.body-s}`. The legal and footer link rail.
- **divider**: hairline fill, 1px tall, no padding. The horizontal rule between modal sections.

Every interactive component handles hover, focus, pressed, disabled, loading and error states, works with a keyboard and a screen reader, and meets WCAG 2.2 AA contrast.

## Do's and Don'ts

**Do** keep Slatepencil Blue `#005DDA` to the single primary call-to-action pill. Three or more blue surfaces on chrome break the singular-voltage discipline and lift the page into a generic marketing register.

**Do** make every interactive control a `999px` full pill, 48px tall with 24px side padding. A square-cornered control inside the modal would break the pill-monopoly geometry that gives the surface its consistency.

**Do** render every text role in Noto Sans. The single family is load-bearing: a serif display tier or a second family would break the "weight does the work" register.

**Do** use the spacing ladder and the type scale by name. A value that is not on the ladder is a missing token, not a one-off.

**Don't** introduce a third radius between `12px` and `21px`. The modal sits at 21px, nested cards at 12px and pills at 999px. A 16px in the middle erases the boundary between chrome and content that the gap encodes.

**Don't** use `#C0DCF0` (sky-tint) as a button fill or chrome background. It is a wordmark-only token. Promoting it to chrome creates a second blue and collapses the singular-voltage discipline.

**Don't** add a drop shadow to the auth modal. The elevation comes from the `rgba(0,0,0,0.55)` scrim dimming the backdrop; a shadow on the modal doubles the cue and detaches it from the scrim.

**Don't** swap Noto Sans for a geometric display face on the headline. The headline is the same family as the body.

**Don't** use `#000000` as a button background. Black is the dominant text color but never a button fill: the primary action is always Slatepencil Blue and the secondary is canvas-white with a hairline.

**Don't** write a color, size or radius into a screen. Components take tokens only, and the brand is defined once.

## Known Gaps

- **Signed-in surfaces** (the tab bar, the conversation list, the post composer, notifications, settings) are not specified here. The recipes cover the auth modal, the three pills and the feed card.
- **Tablet and desktop** layouts are not specified beyond the modal and the fixed back, title and first-field positions.
- **Dark and high-contrast modes** exist in the tokens file but are not described here.
- **Motion** beyond the durations above (the splash animation, in-product transitions) is specified in the splash and tokens code, not in this file.
- **Form validation** beyond the focus and error borders is not specified.
- **Moderation and labeling surfaces** (content warnings, label badges) are out of scope.
