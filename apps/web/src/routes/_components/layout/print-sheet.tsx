import { cx } from "@repo/ui/class-names";
import { useEffect, type ReactNode } from "react";

import {
  Avatar,
  Button,
  Heading,
  IconChevronLeft,
  IconPrinter,
  Text,
  ThemeProvider,
} from "@repo/ui";

/** Who issued a paper: the name, address and ways to reach the institution. */
export interface Institution {
  name: string;
  address: string;
  city: string;
  state: string;
  pinCode: string;
  phone: string;
  email: string;
  logo: string | null;
}

/** One labelled fact, in a list of them. Put several in a `dl`. */
export function Detail({ label, value }: { label: string; value: string }) {
  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_0.5"
      }
    >
      <Text render={<dt />} color="tertiary">
        {label}
      </Text>
      <Text render={<dd className={"slatepencil-m_0"} />} color="primary" weight="medium">
        {value}
      </Text>
    </div>
  );
}

/**
 * The top of a paper: the institution's logo, name and address on the left, and on the right
 * whatever says what the paper is, given as `children`.
 */
export function Letterhead({
  institution,
  children,
}: {
  institution: Institution;
  children: ReactNode;
}) {
  const place = [institution.city, institution.state, institution.pinCode]
    .filter(Boolean)
    .join(", ");
  const contact = [institution.phone, institution.email].filter(Boolean).join(" · ");

  return (
    <header
      className={
        "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_6 mdDown:slatepencil-flex-d_column"
      }
    >
      <div
        className={
          "slatepencil-d_flex slatepencil-min-w_0px slatepencil-ai_flex-start slatepencil-gap_4"
        }
      >
        <Avatar name={institution.name} src={institution.logo} shape="rounded-square" size="xl" />
        <div
          className={
            "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_0.5"
          }
        >
          <Heading level={1} size="md">
            {institution.name}
          </Heading>
          {institution.address ? <Text color="secondary">{institution.address}</Text> : null}
          {place ? <Text color="secondary">{place}</Text> : null}
          {contact ? <Text color="secondary">{contact}</Text> : null}
        </div>
      </div>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-end slatepencil-gap_1 mdDown:slatepencil-ai_flex-start"
        }
      >
        {children}
      </div>
    </header>
  );
}

/** The sheet itself: page-wide and framed on screen, edge to edge with no frame on paper. */
const PAPER =
  "slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_794px slatepencil-flex-d_column slatepencil-bdr_md slatepencil-border-style_solid slatepencil-bd-w_default slatepencil-bd-c_border.color.light slatepencil-bg-c_background.primary slatepencil-p_10 mdDown:slatepencil-p_5 print:slatepencil-max-w_none print:slatepencil-bdr_0 print:slatepencil-border-style_solid print:slatepencil-bd-w_0px print:slatepencil-p_0";
const PAPER_GAP = "slatepencil-gap_6";

/** One framed sheet for a receipt, report card, or certificate. */
export function Paper({
  label,
  extra,
  children,
}: {
  label: string;
  extra?: string;
  children: ReactNode;
}) {
  return (
    <article aria-label={label} className={cx(PAPER, extra ?? PAPER_GAP)}>
      {children}
    </article>
  );
}

/**
 * The page a paper is set out on. It is always drawn in the light theme, whatever the person has
 * chosen, because it is meant for a printer; the bar above the paper, with the way back and the
 * Print button, is hidden when printing. `autoPrint` opens the print dialog once the page settles.
 */
export function PrintPage({
  back,
  autoPrint,
  printLabel = "Print",
  canPrint = true,
  children,
}: {
  back: { href: string; label: string };
  autoPrint: boolean;
  printLabel?: string;
  canPrint?: boolean;
  children: ReactNode;
}) {
  useEffect(() => {
    if (!autoPrint) return;
    // Let the logo and fonts settle before the print dialog freezes the page.
    const timer = setTimeout(() => window.print(), 500);
    return () => clearTimeout(timer);
  }, [autoPrint]);

  return (
    <ThemeProvider colorScheme="light" applyToRoot={false}>
      <div
        className={
          "slatepencil-d_flex slatepencil-min-h_100dvh slatepencil-w_100% slatepencil-flex-d_column slatepencil-ai_center slatepencil-gap_4 slatepencil-bg-c_background.secondary slatepencil-c_font.color.primary slatepencil-p_6 slatepencil-color-scheme_light mdDown:slatepencil-p_3 print:slatepencil-bg-c_background.primary print:slatepencil-p_0"
        }
      >
        <div
          className={
            "slatepencil-d_flex slatepencil-w_100% slatepencil-max-w_794px slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2 print:slatepencil-d_none"
          }
        >
          <Button href={back.href} startIcon={<IconChevronLeft size="var(--t-icon-size-md)" />}>
            {back.label}
          </Button>
          <Button
            variant="solid"
            color="accent"
            disabled={!canPrint}
            startIcon={<IconPrinter size="var(--t-icon-size-md)" />}
            onClick={() => window.print()}
          >
            {printLabel}
          </Button>
        </div>
        {children}
      </div>
    </ThemeProvider>
  );
}
