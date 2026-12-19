import { EMAIL_RE } from "@/lib/forms/email";
import { PASSWORD_MIN_LENGTH } from "@/lib/auth/password-policy";
import { useState } from "react";
import { useRouter } from "@/lib/nav";

import { authClient } from "@/lib/auth/client";
import { AuthContent } from "../../_components/layout/auth-content";
import { AuthPrompt } from "../../_components/layout/auth-prompt";
import { ConsentCheckbox } from "../../_components/fields/legal-agreement";
import { SocialAuthRow } from "../../_components/providers/sso-buttons";
import { AUTH_CONTROL_CLASS } from "../../_lib/control-height";
import { Button, Form, IconCheck, Input, Text } from "@repo/ui";
import { useBusy } from "@/lib/ui/busy";

type SignUpValues = {
  name: string;
  email: string;
  password: string;
};

export function SignUpCard() {
  const router = useRouter();
  const [form] = Form.useForm<SignUpValues>();
  const [agreed, setAgreed] = useState(false);
  const [busy, runBusy] = useBusy();
  const watchedPassword = Form.useWatch("password", form);
  const password = typeof watchedPassword === "string" ? watchedPassword : "";
  const passwordError = form.getFieldError("password");

  async function createAccount(values: SignUpValues) {
    await runBusy(async () => {
      try {
        const { error } = await authClient.signUp.email({
          name: values.name.trim(),
          email: values.email.trim(),
          password: values.password,
          callbackURL: `${window.location.origin}/verify`,
        });
        if (error) {
          form.setFields({
            email: {
              error: {
                message:
                  error.code === "EMAIL_ALREADY_EXISTS"
                    ? "An account already uses that email. Sign in instead."
                    : error.code === "INVALID_EMAIL_FORMAT"
                      ? "Enter a valid email address."
                      : "We couldn't create the account. Check your details and try again.",
              },
            },
          });
          return;
        }
        router.push(`/verify?email=${encodeURIComponent(values.email.trim())}`);
      } catch {
        form.setFields({
          email: {
            error: {
              message: "We couldn't reach Slatepencil. Check your connection and try again.",
            },
          },
        });
      }
    });
  }

  return (
    <AuthContent
      title="Sign up for Slatepencil"
      subtitle="Start a new Slatepencil workspace."
      note={<AuthPrompt prompt="Already have an account?" actionLabel="Sign in" href="/login" />}
    >
      <SocialAuthRow />

      <Form
        form={form}
        layout="vertical"
        autoComplete="off"
        requiredSymbol={{ position: "end" }}
        invalidFocus="scroll"
        onSubmit={(values) => {
          if (!agreed) return;
          return createAccount(values as SignUpValues);
        }}
      >
        <Form.Item
          field="name"
          label="Your full name"
          rules={[{ required: true, message: "Enter your full name to continue." }]}
        >
          <Input
            id="signup-name_input"
            name="name"
            autoComplete="name"
            placeholder="First and last name"
            className={AUTH_CONTROL_CLASS}
          />
        </Form.Item>

        <Form.Item
          field="email"
          label="Email"
          rules={[
            { required: true, message: "Enter a valid email address." },
            { match: EMAIL_RE, message: "Enter a valid email address." },
          ]}
        >
          <Input
            id="signup-email_input"
            name="email"
            type="email"
            autoComplete="email"
            autoCapitalize="none"
            spellCheck={false}
            placeholder="you@example.com"
            className={AUTH_CONTROL_CLASS}
          />
        </Form.Item>

        <Form.Item
          field="password"
          label="Password"
          rules={[
            {
              required: true,
              message: `Use a password with at least ${PASSWORD_MIN_LENGTH} characters.`,
            },
            {
              min: PASSWORD_MIN_LENGTH,
              message: `Use a password with at least ${PASSWORD_MIN_LENGTH} characters.`,
            },
          ]}
          extra={
            password && !passwordError ? (
              <Text color={password.length >= PASSWORD_MIN_LENGTH ? "success" : "secondary"}>
                {password.length >= PASSWORD_MIN_LENGTH ? (
                  <IconCheck className={"slatepencil-mr_1"} />
                ) : null}
                {`At least ${PASSWORD_MIN_LENGTH} characters.`}
              </Text>
            ) : undefined
          }
        >
          <Input.Password
            id="signup-password_input"
            name="password"
            autoComplete="new-password"
            placeholder={`At least ${PASSWORD_MIN_LENGTH} characters`}
            className={AUTH_CONTROL_CLASS}
          />
        </Form.Item>

        <div
          className={
            "slatepencil-mt_4 slatepencil-d_flex slatepencil-w_100% slatepencil-flex-d_column slatepencil-gap_4"
          }
        >
          <ConsentCheckbox
            lead="I have read and agree to the"
            checked={agreed}
            onChange={(next) => setAgreed(next)}
          />

          <div className={"slatepencil-pos_relative slatepencil-w_100%"}>
            <Button
              type="submit"
              variant="solid"
              color="accent"
              width="full"
              loading={busy}
              disabled={!agreed}
            >
              Sign up
            </Button>
          </div>
        </div>
      </Form>
    </AuthContent>
  );
}
