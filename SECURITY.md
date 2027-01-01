# Security and reporting

This is experimental software. No production release has received an independent security audit.

Snapshot verification depends on a catalog delivered through a trusted channel. The operator must protect the catalog and destination directory. A signed snapshot can outlive its publisher’s authority.

Send sensitive reports through the [private reporting form](https://github.com/mstits/ndn-agent-security-review/security/advisories/new). Include the repository, exact commit, operating system, expected behavior and a minimal local example using synthetic data. Keep secrets and personal information out of reports.

The [review package](https://github.com/mstits/ndn-agent-security-review) covers selected authentication and envelope code. Its tests do not assess the full application or a deployment. See the [core security model](https://github.com/mstits/ndn-svs-rs/blob/main/SECURITY.md) for trust and storage assumptions.
