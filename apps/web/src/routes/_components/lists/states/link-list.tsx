import type { ReactNode } from "react";

import { Link, Text } from "@repo/ui";

export interface LinkListItem {
  key: string;
  href: string;
  title: string;
  detail: string;
}

/** A column of links, each with a line under it saying what it is; a sentence stands in when there are none. */
export function LinkList({
  items,
  empty,
  footer,
}: {
  items: readonly LinkListItem[];
  empty: string;
  footer?: ReactNode;
}) {
  if (items.length === 0) {
    return (
      <div
        className={"slatepencil-m_0 slatepencil-p_6 slatepencil-ov-y_auto mdDown:slatepencil-p_4"}
      >
        <Text color="secondary">{empty}</Text>
      </div>
    );
  }
  return (
    <ul
      className={
        "slatepencil-m_0 slatepencil-p_6 slatepencil-ov-y_auto mdDown:slatepencil-p_4 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-li-s_none"
      }
    >
      {items.map((item) => (
        <li
          key={item.key}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}
        >
          <Link href={item.href}>{item.title}</Link>
          <Text color="secondary">{item.detail}</Text>
        </li>
      ))}
      {footer ? <li>{footer}</li> : null}
    </ul>
  );
}
