import { usePagedList } from "@/lib/lists/paged-list";
import { fetchStaff } from "./staff-api";
import type { StaffMember, StaffQuery } from "./types";

const DEFAULT_FILTERS: Omit<StaffQuery, "q"> = { category: "", status: "", sort: "name" };

/** The staff on screen, searched, filtered and sorted, a page at a time. */
export function useStaffList(initial: { staff: StaffMember[]; total: number }) {
  const list = usePagedList({
    initial: { items: initial.staff, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchStaff,
    failure: "The staff could not be loaded.",
  });
  return { ...list, staff: list.items };
}
