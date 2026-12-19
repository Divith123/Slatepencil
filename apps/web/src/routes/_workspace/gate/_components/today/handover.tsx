import { useCallback, useEffect, useRef, useState } from "react";

import { Field, Input, Text } from "@repo/ui";

import { GATE_LIMITS, type LookupDto, type ReleaseResultDto } from "@/lib/domain/gate";

import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { lookUpChild } from "../../_lib/gate-api";
import { ChildCard } from "./child-card";
import { HandoverResult } from "./handover-result";

interface Done {
  result: ReleaseResultDto;
  child: LookupDto;
}

/**
 * Finding a child at the gate, and handing them over. A few letters of a name or number, a short
 * list of children with who may collect each now, and one card to act on. The list is read again
 * after every handover, so the card shows the child as they now are: out, or on hold.
 */
export function Handover({ onChanged }: { onChanged: () => void }) {
  const terms = useTerms();
  const fail = useFailureToast();
  const [text, setText] = useState("");
  const [children, setChildren] = useState<LookupDto[]>([]);
  const [searching, setSearching] = useState(false);
  const [done, setDone] = useState<Done | null>(null);
  const latest = useRef(0);

  const search = useCallback(
    async (q: string, signal?: AbortSignal) => {
      const turn = ++latest.current;
      setSearching(true);
      try {
        const found = await lookUpChild(q, signal);
        if (turn === latest.current) setChildren(found);
      } catch (failure) {
        if (!signal?.aborted) fail(failure);
      } finally {
        if (turn === latest.current) setSearching(false);
      }
    },
    [fail],
  );

  useEffect(() => {
    if (text.trim().length < GATE_LIMITS.lookupMin) {
      latest.current += 1;
      setChildren([]);
      setSearching(false);
      return;
    }
    const controller = new AbortController();
    const timer = setTimeout(() => void search(text, controller.signal), 250);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [text, search]);

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
      <Field.Root>
        <Field.Label htmlFor="gate-lookup">{`Find ${lower(terms.person.one)} to hand over`}</Field.Label>
        <Input
          id="gate-lookup"
          value={text}
          onValueChange={(next) => {
            setText(next);
            setDone(null);
          }}
          maxLength={80}
          autoComplete="off"
          placeholder="Name or number"
        />
      </Field.Root>

      {done ? (
        <HandoverResult result={done.result} child={done.child} onClose={() => setDone(null)} />
      ) : null}

      {text.trim().length > 0 && text.trim().length < GATE_LIMITS.lookupMin ? (
        <Text color="tertiary">{`Type at least ${GATE_LIMITS.lookupMin} letters.`}</Text>
      ) : null}
      {!searching && text.trim().length >= GATE_LIMITS.lookupMin && children.length === 0 ? (
        <Text color="tertiary">{`No ${lower(terms.person.one)} on the register matches that.`}</Text>
      ) : null}

      {children.map((child) => (
        <ChildCard
          key={child.studentId}
          child={child}
          onResult={(result, handed) => {
            setDone({ result, child: handed });
            void search(text);
            onChanged();
          }}
        />
      ))}
      {children.length === GATE_LIMITS.lookupMax ? (
        <Text color="tertiary">Showing the first few. Type more of the name or the number.</Text>
      ) : null}
    </div>
  );
}
