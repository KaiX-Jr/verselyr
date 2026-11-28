# Security policy

[README](README.md) · [Safe local configuration](SECURE_CONFIGURATION.md) · [Contributing](CONTRIBUTING.md)

Verselyr is currently alpha software. Report vulnerabilities privately so they can be investigated before public disclosure.

## Reporting a vulnerability

Use [GitHub's private vulnerability reporting form](https://github.com/KaiX-Jr/verselyr/security/advisories/new) if private reporting is enabled for this repository.

If the form is unavailable, contact the maintainer through an existing private contact channel. If you have no private contact channel, open a minimal public issue requesting one, without describing the vulnerability, attaching logs, or including any sensitive information.

Include, privately:

- Affected version and operating environment.
- A concise description, expected impact, and minimal reproduction steps.
- Relevant redacted logs, if necessary.
- Whether the issue involves a credential or personal data.

Do not post credentials, private keys, local configuration, identifiable logs or exploit details in public issues. Do not access another person's data or disrupt services when investigating.

## Supported versions

The most recent published alpha release is the primary target for fixes. Older releases may not receive security updates. There is no guaranteed response or patch timeline.

## Credentials and accidental disclosure

- Configure optional Spotify credentials at runtime, not in source code, binaries, examples or release artifacts.
- Revoke or rotate any exposed credential immediately, even if the file has been deleted.
- Removing a tracked file does not remove earlier Git objects, forks, cached pages or clones.
- Report suspected secret-scanning findings privately; never paste unredacted scan output into public issues.

## Automated checks

The [secret scanning workflow](.github/workflows/secret-scanning.yml) checks reachable Git history using a pinned Gitleaks container. The workflow suppresses scanner output in public logs, and fails on potential findings or execution errors. It does not establish that all secrets, personal data, binaries or dependencies are safe.

Run a trusted local copy of Gitleaks for investigation:

```sh
gitleaks git --redact=100 --log-opts="--all" .
```

Keep even redacted findings private: filenames, commit metadata and context may still identify a person.

## Reviewed historical false positive

One historical `generic-api-key` finding in a removed Hyperframes check-cache JSON file is a SHA-256 cache fingerprint, not an authentication credential. The [upstream cache implementation](https://github.com/heygen-com/hyperframes/blob/d8885713c3dc03836eaa879b491553cab6eb67a6/packages/cli/src/utils/checkCache.ts) computes the fingerprint with SHA-256 and saves it as the JSON field `key` alongside the timestamp and check report. The historical record has that structure and a 64-character hexadecimal key.

Only the exact historical finding fingerprint is listed in [`.gitleaksignore`](.gitleaksignore). The generic API-key rule and all other secret rules remain enabled. Do not add exceptions without reviewing the underlying value and provenance.

The MIT license remains unchanged. This policy does not modify its permissions.
