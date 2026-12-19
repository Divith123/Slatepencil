# Security policy

Slatepencil is early-stage software intended to handle school records. Security reports are taken
seriously, and this page says how to send one privately.

## Supported version

Only the `main` branch is maintained. There are no backports to older commits, branches or
releases. Include the commit or release tag you tested so the report can be matched to the right
revision.

## Reporting a vulnerability

**Do not open a public issue, discussion or pull request for a vulnerability.**

Use GitHub's private vulnerability reporting on this repository:
<https://github.com/Divith123/Slatepencil/security/advisories/new> (Security → Report a
vulnerability).

Please include:

- the affected revision (commit or tag) and the component: Rust API, sign-in host, web portal,
  mobile app, desktop shell, public site or deployment/front door;
- what is wrong and how to reproduce it, using a **synthetic** example or fictional data;
- the potential impact and, if you have one, a suggested fix.

Never include live credentials, real student, family or staff records, school documents, private
logs, `.env` files or other people's personal information. Redact secrets from any log or
screenshot. If a detail is itself sensitive, send a minimal report first and ask for a private
way to share the rest.

## What to expect

This is a single-maintainer project, so responses are best-effort and no response deadline is
promised. When a report is read you can expect an acknowledgement, an honest assessment of whether
the issue is in scope, and credit in the advisory or release notes if you would like it once a fix
ships. Please allow reasonable time for a fix before publishing details.

## Scope

This policy covers the code and deployment configuration in this repository: the Rust API,
Better Auth sign-in host, web portal, mobile app, desktop shell, public site and Cloudflare
Pages/Instabox front door.

Out of scope:

- vulnerabilities in third-party services, hosting providers or dependencies (report those
  upstream through their own security process);
- denial-of-service attempts or load testing against a live deployment;
- social engineering, phishing or account-recovery tricks;
- attacks that require access to a victim's device, an already-compromised account or stolen
  credentials;
- reports that require real school, student or staff data to demonstrate.

## Other concerns

- **Ordinary bugs and confusing docs** belong in the public [issue chooser](https://github.com/Divith123/Slatepencil/issues/new/choose),
  using fictional examples.
- **Conduct or abuse concerns** do not go through this security report. Follow
  [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), which explains GitHub's Report abuse route and its
  limits.
- **Support boundaries** are described in [SUPPORT.md](SUPPORT.md).
