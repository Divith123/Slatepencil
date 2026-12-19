import { useEffect, useState } from "react";

import { Button, Card, Field, IconDeviceDesktop, Input, Section, Status, Text } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { TypeToConfirm } from "@/routes/_components/dialogs/type-to-confirm";
import { useIsOwner } from "@/lib/auth/access";
import { relativeTime } from "@/lib/time/dates";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { deleteAccount, fetchDevices, signOutDevice, signOutOthers } from "../_lib/profile-api";
import type { Device, Profile } from "../_lib/types";
import { useSaving } from "./profile-shared";

export function DevicesSection() {
  const fail = useFailureToast();
  const saving = useSaving();
  const [devices, setDevices] = useState<Device[] | null>(null);
  const [leaving, setLeaving] = useState<Device | null>(null);
  const [askingAll, setAskingAll] = useState(false);

  useEffect(() => {
    let current = true;
    fetchDevices()
      .then((found) => {
        if (current) setDevices(found);
      })
      .catch((failure: unknown) => {
        if (current) fail(failure);
      });
    return () => {
      current = false;
    };
  }, [fail]);

  async function leave(device: Device) {
    await saving.save(async () => {
      await signOutDevice(device);
      setDevices((listed) => (listed ?? []).filter((item) => item.id !== device.id));
    }, "That device is signed out.");
    setLeaving(null);
  }

  async function leaveOthers() {
    await saving.save(async () => {
      await signOutOthers();
      setDevices((listed) => (listed ?? []).filter((item) => item.current));
    }, "Your other devices are signed out.");
    setAskingAll(false);
  }

  const others = (devices ?? []).filter((device) => !device.current);

  return (
    <Section.Root>
      <Section.Header
        title="Devices"
        description="Devices with an active session on your account"
      />
      {devices === null ? (
        <Text color="tertiary">Reading the devices signed in…</Text>
      ) : (
        <>
          <Card.Root width="full">
            {devices.map((device, index) => (
              <Card.Content key={device.id} divider={index < devices.length - 1 ? "line" : "none"}>
                <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3"}>
                  <IconDeviceDesktop size="var(--t-icon-size-md)" />
                  <div
                    className={
                      "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex_1 slatepencil-flex-d_column"
                    }
                  >
                    <Text weight="medium" render={<span />}>
                      {device.label}
                    </Text>
                    <Text color="tertiary" render={<span />}>
                      {`Last active ${relativeTime(device.lastSeenAt)}${device.ipAddress ? ` · ${device.ipAddress}` : ""}`}
                    </Text>
                  </div>
                  {device.current ? (
                    <Status color="turquoise">This device</Status>
                  ) : (
                    <Button
                      size="sm"
                      variant="outline"
                      color="danger"
                      disabled={saving.busy}
                      onClick={() => setLeaving(device)}
                    >
                      Sign out
                    </Button>
                  )}
                </div>
              </Card.Content>
            ))}
          </Card.Root>
          {others.length > 0 ? (
            <div className={"slatepencil-d_flex slatepencil-jc_flex-end"}>
              <Button
                type="button"
                size="sm"
                variant="outline"
                color="danger"
                disabled={saving.busy}
                onClick={() => setAskingAll(true)}
              >
                Sign out all other devices
              </Button>
            </div>
          ) : null}
        </>
      )}
      <ConfirmDialog
        open={leaving !== null}
        title="Sign out this device?"
        body={`${leaving?.label ?? "That device"} will need to sign in again next time it is used.`}
        confirmLabel="Sign out"
        tone="danger"
        busy={saving.busy}
        onCancel={() => setLeaving(null)}
        onConfirm={() => {
          if (leaving) void leave(leaving);
        }}
      />
      <ConfirmDialog
        open={askingAll}
        title="Sign out your other devices?"
        body="Every browser except this one will need to sign in again. Anything unsaved in an open session there is lost."
        confirmLabel="Sign them out"
        tone="danger"
        busy={saving.busy}
        onCancel={() => setAskingAll(false)}
        onConfirm={() => void leaveOthers()}
      />
    </Section.Root>
  );
}

/** Closing the account for good: what it means, the name typed back, and the password. */
export function DangerSection({ profile }: { profile: Profile }) {
  const saving = useSaving();
  const founder = useIsOwner();
  const [asking, setAsking] = useState(false);
  const [typed, setTyped] = useState("");
  const [password, setPassword] = useState("");

  if (founder) {
    return (
      <Section.Root>
        <Section.Header
          title="Close account"
          description="Your account stays while the institution you founded does"
        />
        <Text color="secondary">
          Work in another institution, or close this one in its settings, and this opens up.
        </Text>
      </Section.Root>
    );
  }

  async function close() {
    const done = await saving.save(async () => {
      await deleteAccount(password);
      window.location.assign("/login");
    }, "Your account is closed.");
    if (done) {
      setAsking(false);
      setTyped("");
      setPassword("");
    }
  }

  return (
    <Section.Root>
      <Section.Header
        title="Danger zone"
        description="Delete account and all the associated data"
      />
      <div className={"slatepencil-d_flex slatepencil-jc_flex-end"}>
        <Button type="button" color="danger" variant="outline" onClick={() => setAsking(true)}>
          Close account
        </Button>
      </div>
      <ConfirmDialog
        open={asking}
        title="Close your account"
        body={
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            <TypeToConfirm
              explain="Your account is closed for good: your name, email address and picture go with it, and any institution where you are the only member goes too. This cannot be undone."
              name={profile.name}
              typed={typed}
              onType={setTyped}
              label="Type your name to confirm"
            />
            <Field.Root>
              <Field.Label htmlFor="profile-close-password">Your password</Field.Label>
              <Input
                id="profile-close-password"
                type="password"
                autoComplete="current-password"
                value={password}
                onValueChange={setPassword}
              />
            </Field.Root>
          </div>
        }
        confirmLabel="Close my account"
        tone="danger"
        busy={saving.busy}
        confirmDisabled={typed.trim() !== profile.name || password === ""}
        onCancel={() => {
          setAsking(false);
          setTyped("");
          setPassword("");
        }}
        onConfirm={() => void close()}
      />
    </Section.Root>
  );
}
