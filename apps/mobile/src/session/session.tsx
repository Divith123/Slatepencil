import {
  createContext,
  use,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { AppState } from "react-native";

import {
  closeDatabase,
  EncryptionUnavailableError,
  isDatabaseOpen,
  openEncryptedDatabase,
  purgeAllLocalData,
  setSyncSession,
  syncNow,
  type SyncReason,
  type SyncResult,
} from "@/data";
import { scheduleBackgroundSync, cancelBackgroundSync } from "@/native/background";
import { listenForPush, registerPush, unregisterPush } from "@/push/register";
import { queryClient } from "@/query/client";

import { fetchJson } from "./api";
import { authClient } from "./auth-client";

export interface Person {
  id: string;
  name: string;
  email: string;
}

export type SessionState =
  | { status: "loading" }
  /** The binary has no SQLCipher: protected data is never shown or stored. */
  | { status: "secure-storage-unavailable" }
  | { status: "signed-out" }
  | { status: "no-institution"; person: Person }
  | { status: "ready"; person: Person; workspaceId: string; institution: string; role: string };

export interface SessionApi {
  state: SessionState;
  signIn(email: string, password: string): Promise<string | null>;
  signOut(): Promise<void>;
  sync(reason: SyncReason): Promise<SyncResult | null>;
  /** The result of the last sync, for "last synced" and the offline notice. */
  lastResult: SyncResult | null;
}

const SessionContext = createContext<SessionApi | null>(null);

export const useSession = (): SessionApi => {
  const api = use(SessionContext);
  if (!api) throw new Error("useSession needs a SessionProvider.");
  return api;
};

async function institutionOf(): Promise<{
  workspaceId: string;
  institution: string;
  role: string;
} | null> {
  const [onboarding, access] = await Promise.all([
    fetchJson("/v1/onboarding"),
    fetchJson("/v1/workspace/access"),
  ]);
  if (!onboarding.ok) return null;
  const body = (await onboarding.json()) as { workspace?: { id: string; name: string } | null };
  if (!body.workspace) return null;
  const role = access.ok ? (((await access.json()) as { role?: string }).role ?? "") : "";
  return { workspaceId: body.workspace.id, institution: body.workspace.name, role };
}

export function SessionProvider({ children }: { children: ReactNode }) {
  const [state, setState] = useState<SessionState>({ status: "loading" });
  const [lastResult, setLastResult] = useState<SyncResult | null>(null);
  const stopPush = useRef<(() => void) | null>(null);

  const sync = useCallback(async (reason: SyncReason) => {
    if (!isDatabaseOpen()) return null;
    const result = await syncNow(reason);
    setLastResult(result);
    if (result.blocked === "auth") {
      setState({ status: "signed-out" });
    }
    return result;
  }, []);

  const begin = useCallback(
    async (person: Person) => {
      const place = await institutionOf();
      if (!place) {
        setState({ status: "no-institution", person });
        return;
      }
      await setSyncSession({
        subjectId: person.id,
        workspaceId: place.workspaceId,
        fetchJson,
      });
      setState({ status: "ready", person, ...place });
      stopPush.current?.();
      stopPush.current = listenForPush();
      void registerPush();
      void scheduleBackgroundSync().catch(() => undefined);
      void sync("foreground");
    },
    [sync],
  );

  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        await openEncryptedDatabase();
      } catch (error) {
        if (!cancelled) {
          setState({
            status:
              error instanceof EncryptionUnavailableError
                ? "secure-storage-unavailable"
                : "signed-out",
          } as SessionState);
        }
        return;
      }
      const current = await authClient.getSession().catch(() => null);
      const user = current?.data?.user;
      if (cancelled) return;
      if (!user) setState({ status: "signed-out" });
      else await begin({ id: user.id, name: user.name, email: user.email });
    })();
    return () => {
      cancelled = true;
      stopPush.current?.();
    };
  }, [begin]);

  useEffect(() => {
    const subscription = AppState.addEventListener("change", (next) => {
      if (next === "active" && state.status === "ready") void sync("foreground");
    });
    return () => subscription.remove();
  }, [state.status, sync]);

  const signIn = useCallback(
    async (email: string, password: string): Promise<string | null> => {
      try {
        if (!isDatabaseOpen()) await openEncryptedDatabase();
      } catch (error) {
        if (error instanceof EncryptionUnavailableError) {
          setState({ status: "secure-storage-unavailable" });
          return error.message;
        }
        throw error;
      }
      const result = await authClient.signIn.email({ email: email.trim(), password });
      if (result.error) return result.error.message ?? "Those details did not work.";
      const user = result.data?.user;
      if (!user) return "Those details did not work.";
      await begin({ id: user.id, name: user.name, email: user.email });
      return null;
    },
    [begin],
  );

  const signOut = useCallback(async () => {
    stopPush.current?.();
    stopPush.current = null;
    await unregisterPush();
    await cancelBackgroundSync().catch(() => undefined);
    await authClient.signOut().catch(() => undefined);
    // Close the handles, wipe the key and the files, empty every cache: nothing of this person stays.
    await setSyncSession(null);
    await closeDatabase();
    await purgeAllLocalData();
    queryClient.clear();
    setLastResult(null);
    setState({ status: "signed-out" });
  }, []);

  const api = useMemo(
    () => ({ state, signIn, signOut, sync, lastResult }),
    [state, signIn, signOut, sync, lastResult],
  );
  return <SessionContext value={api}>{children}</SessionContext>;
}
