# Security policy

## Supported versions

Hardcopy 0.1.x is supported.

## Reporting a vulnerability

Please do not open a public issue for a security problem. Use GitHub's private vulnerability
reporting: open this repository's **Security** tab and choose **Report a vulnerability**. Include
the Hardcopy version, a description of the problem and a minimal reproduction if possible. The
report will be acknowledged and a fix and disclosure coordinated.

## What Hardcopy stores

Hardcopy writes only to the locations listed in the README's [What it writes](README.md#what-it-writes)
section: under your user profile (`~/.hardcopy/`) and the current repository's `.hardcopy/` folder.
It makes no network calls and has no telemetry. Trail and error-log files rely on your user
profile's default permissions.

## Redaction is best-effort

Secrets are redacted before anything is written, using a set of known key formats and a
high-entropy check. A secret in an unknown format can still be stored. If a secret is recorded,
remove the data with `hardcopy purge --all` (or the relevant scope) and rotate the secret.
