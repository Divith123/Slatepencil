import { Button, Dialog, Table } from "@repo/ui";

import type { LeaveType } from "@/lib/domain/payroll";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
const TYPE_COLUMNS = "1fr 120px 120px 90px";
export function LeaveTypesDialog({
  open,
  onOpenChange,
  types,
  canEdit,
  onCreate,
  onEdit,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  types: LeaveType[];
  canEdit: boolean;
  onCreate: () => void;
  onEdit: (type: LeaveType) => void;
}) {
  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Popup size="lg">
        <Dialog.Header>
          <Dialog.Title>Leave types</Dialog.Title>
          <Dialog.Description>Paid and unpaid leave available to staff.</Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          {types.length === 0 ? (
            <EmptyList
              mascot="raccoon"
              title="No kinds of leave yet"
              description="Add the kinds of time away the institution grants, such as annual or sick leave."
            />
          ) : (
            <div className={"slatepencil-ov-x_auto"}>
              <Table.Root className={"slatepencil-min-w_480px"}>
                <Table.Row columns={TYPE_COLUMNS}>
                  <Table.Header>Name</Table.Header>
                  <Table.Header>Paid</Table.Header>
                  <Table.Header>Days a year</Table.Header>
                  <Table.Header />
                </Table.Row>
                <Table.Body>
                  {types.map((one) => (
                    <Table.Row key={one.id} columns={TYPE_COLUMNS}>
                      <Table.Cell tone="primary">{one.name}</Table.Cell>
                      <Table.Cell>{one.paid ? "Paid" : "Unpaid"}</Table.Cell>
                      <Table.Cell>{one.daysPerYear > 0 ? String(one.daysPerYear) : "—"}</Table.Cell>
                      <Table.Cell align="right">
                        {canEdit ? (
                          <Button size="sm" variant="ghost" onClick={() => onEdit(one)}>
                            Edit
                          </Button>
                        ) : null}
                      </Table.Cell>
                    </Table.Row>
                  ))}
                </Table.Body>
              </Table.Root>
            </div>
          )}
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Close</Dialog.Close>
          {canEdit ? (
            <Button variant="solid" color="accent" onClick={onCreate}>
              New leave type
            </Button>
          ) : null}
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
