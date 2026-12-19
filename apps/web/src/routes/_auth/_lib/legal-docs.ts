export type LegalDocKey = "terms" | "privacy";

interface LegalSection {
  heading: string;
  body: string;
}

interface LegalDoc {
  title: string;
  updated: string;
  sections: LegalSection[];
}

export const LEGAL_DOCS: Record<LegalDocKey, LegalDoc> = {
  terms: {
    title: "Terms of Service",
    updated: "Last updated 5 October 2026",
    sections: [
      {
        heading: "Agreement to these terms",
        body: "Using Slatepencil means you accept these terms. If you do not accept them, do not use the service.",
      },
      {
        heading: "Your account",
        body: "Keep your sign-in details to yourself, and only invite people who are meant to be in your workspace. Tell us from your workspace settings if something looks wrong.",
      },
      {
        heading: "Acceptable use",
        body: "Use Slatepencil for lawful school and organisation work. Do not try to break into the service, disrupt it for other people, or upload material you have no right to share.",
      },
      {
        heading: "Your content",
        body: "You keep ownership of the records, files and messages you put into Slatepencil. You give us the licence we need to store them and show them to you and to the people you share them with.",
      },
      {
        heading: "Plans and billing",
        body: "Paid plans renew on the cycle you chose until you cancel. A downgrade takes effect at the next renewal, and part of a used period is not refunded unless the law says otherwise.",
      },
      {
        heading: "Changes to the service",
        body: "Slatepencil is improved often. Features can change or be retired, and access may be suspended for maintenance or when these terms are broken.",
      },
      {
        heading: "Closing an account",
        body: "You can close your account at any time. We can suspend or close an account that breaks these terms, and we will tell you when we are able to.",
      },
      {
        heading: "Liability",
        body: "Slatepencil is provided as it is. So far as the law allows, we are not responsible for indirect losses that come from using the service or from being unable to use it.",
      },
    ],
  },
  privacy: {
    title: "Privacy Policy",
    updated: "Last updated 5 October 2026",
    sections: [
      {
        heading: "What we collect",
        body: "Account details you enter (your name, email address and password hash), the content your workspace stores, and routine records such as pages visited and error logs.",
      },
      {
        heading: "Why we collect it",
        body: "To run the service, keep accounts secure, fix faults, and send the messages you asked for. Workspace content is not used to build advertising profiles.",
      },
      {
        heading: "Who can see it",
        body: "People in your workspace see what you share with them. The companies that host, email and support Slatepencil act on our instructions and under a contract.",
      },
      {
        heading: "Cookies and local storage",
        body: "A session cookie keeps you signed in, and a preference cookie remembers choices such as theme. You can remove them from your browser at any time.",
      },
      {
        heading: "How long we keep it",
        body: "Workspace data is kept while the account is active. After a closure request it is deleted or made anonymous, unless a law requires us to hold it longer.",
      },
      {
        heading: "Your choices",
        body: "You can ask for a copy of your data, or ask us to correct or delete it, from your workspace settings. Some records we must keep, such as billing invoices.",
      },
      {
        heading: "Security",
        body: "Passwords are stored only as hashes, data is sent over encrypted connections, and access to production systems is limited to the people who need it.",
      },
      {
        heading: "Changes to this policy",
        body: "When this policy changes we update the date above and, for changes that matter, we notify workspace administrators.",
      },
    ],
  },
};
