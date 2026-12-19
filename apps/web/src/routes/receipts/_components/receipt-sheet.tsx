import { Heading, Separator, Table, Tag, Text } from "@repo/ui";

import { Detail, Letterhead, Paper, PrintPage } from "@/routes/_components/layout/print-sheet";

import { useFormatDate } from "@/lib/time/date-format-context";
import { formatMoney, receiptLabel } from "@/lib/domain/money";
import { METHOD_LABELS, type Receipt } from "../../_workspace/fees/_lib/types";
import { useTerms } from "@/lib/institution/terms-context";

const PAYMENTS = { href: "/fees/payments", label: "Payments" };

/**
 * A receipt set out for paper. The page is always drawn in the light theme, whatever the person
 * has chosen, because it is meant for a printer; the toolbar above the sheet is hidden when printing.
 */
export function ReceiptSheet({
  receipt,
  autoPrint,
  back = PAYMENTS,
}: {
  receipt: Receipt;
  autoPrint: boolean;
  /** Where the button above the sheet leads: the list this receipt was opened from. */
  back?: { href: string; label: string };
}) {
  const formatDate = useFormatDate();
  const terms = useTerms();
  const { institution, currency } = receipt;
  const voided = receipt.voidedAt !== null;

  return (
    <PrintPage back={back} autoPrint={autoPrint}>
      <Paper label={`Receipt ${receiptLabel(receipt.receiptNumber)}`}>
        <Letterhead institution={institution}>
          <Heading level={2} size="md">
            Fee receipt
          </Heading>
          <Text color="secondary">{receiptLabel(receipt.receiptNumber)}</Text>
          <Text color="secondary">{formatDate(receipt.paidOn)}</Text>
          {voided ? (
            <Tag color="red" weight="medium" variant="solid">
              Voided
            </Tag>
          ) : null}
        </Letterhead>

        <Separator orientation="horizontal" />

        <dl
          className={
            "slatepencil-m_0 slatepencil-d_grid slatepencil-grid-tc_repeat(3,_minmax(0,_1fr)) slatepencil-gap_4 mdDown:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr))"
          }
        >
          <Detail label="Received from" value={receipt.studentName} />
          <Detail label={terms.idNumber} value={receipt.admissionNumber || "—"} />
          <Detail label={terms.group.one} value={receipt.className || "—"} />
          <Detail label="Paid on" value={formatDate(receipt.paidOn)} />
          <Detail label="Method" value={METHOD_LABELS[receipt.method]} />
          <Detail label="Reference" value={receipt.reference || "—"} />
        </dl>

        <Table.Root>
          <Table.Row columns="1fr 160px" mobileColumns="1fr 120px">
            <Table.Header>Paid for</Table.Header>
            <Table.Header align="right">Amount</Table.Header>
          </Table.Row>
          <Table.Body>
            {receipt.lines.map((line, index) => (
              <Table.Row key={index} columns="1fr 160px" mobileColumns="1fr 120px">
                <Table.Cell tone="primary">{line.description}</Table.Cell>
                <Table.Cell tone="primary" align="right">
                  {formatMoney(line.amount, currency)}
                </Table.Cell>
              </Table.Row>
            ))}
            <Table.Row columns="1fr 160px" mobileColumns="1fr 120px">
              <Table.Cell tone="primary">
                <Text weight="medium">Total received</Text>
              </Table.Cell>
              <Table.Cell tone="primary" align="right">
                <Text weight="medium">{formatMoney(receipt.amount, currency)}</Text>
              </Table.Cell>
            </Table.Row>
          </Table.Body>
        </Table.Root>

        {receipt.note ? <Text color="secondary">{`Note: ${receipt.note}`}</Text> : null}
        {voided ? (
          <Text color="danger">
            {`This receipt was voided on ${formatDate(receipt.voidedOn)} by ${receipt.voidedByName}: ${receipt.voidReason}`}
          </Text>
        ) : null}

        <Separator orientation="horizontal" />

        <footer
          className={
            "slatepencil-d_flex slatepencil-ai_flex-end slatepencil-jc_space-between slatepencil-gap_4 mdDown:slatepencil-flex-d_column mdDown:slatepencil-ai_flex-start"
          }
        >
          <Text color="tertiary">Received by {receipt.receivedByName || "—"}</Text>
          <Text color="tertiary">This is a computer-generated receipt.</Text>
        </footer>
      </Paper>
    </PrintPage>
  );
}
