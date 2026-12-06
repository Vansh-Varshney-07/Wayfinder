# Distribution, updates and long-term maintenance

WF-17 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

Build.ps1 currently writes a debug executable and Wayfinder.lnk. There is no tracked installer, signing identity, artifact provenance record, update endpoint, rollout channel or packaging CI in this checkout. Architecture Part 10 requires known-good application and compatible data for fallback.

<a id="f17-01"></a>

## F17-01 · Installer and update authenticity are channel-specific

Evidence class — platform convention.

For an MSIX distribution the package must satisfy Windows signing and trust requirements for the chosen channel. Signing alone does not establish freshness. TUF distinguishes trusted metadata roles, versions and expiry for authenticated updates. A portable debug executable has a different installation contract. [SRC-MSIGN](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview) [SRC-TUF](https://theupdateframework.github.io/specification/latest/)

**Verification case.** If MSIX is selected, test clean install, wrong signer, expired or stale update metadata, interrupted download and an offline first launch on each supported Windows target. Capture trusted publisher, package identity, architecture and actual behavior on a standard user account.

<a id="f17-02"></a>

## F17-02 · Rollback requires compatible application and data

Evidence class — recommended practice.

Microsoft App Installer supports an optional setting permitting updates from any version, including downgrade. It addresses package-version selection. It cannot roll back a database migration, external action, secret rotation or a newer artifact format. [SRC-MUPDATE](https://learn.microsoft.com/en-us/windows/msix/app-installer/update-settings) [SRC-BACKUP](https://sqlite.org/backup.html) [SRC-POST](https://about.gitlab.com/blog/postmortem-of-database-outage-of-january-31/)

**Verification case.** Prepare a disposable old/new app and data pair. After a failed health check exercise binary rollback, database restore, credential reconnect and artifact readability together. If reversibility is unavailable, require a verified supported forward recovery route before release approval.

<a id="f17-03"></a>

## F17-03 · Trace dependencies, licenses and build provenance

Evidence class — recommended practice.

SLSA v1.2 describes builder, invocation and input provenance. GitHub documents full commit-SHA pinning of third-party actions. SPDX offers stable license identifiers. The repo already distributes Inter with an OFL file and locks Rust packages, but also uses moving action/toolchain or base-image references. [SRC-SLSA](https://slsa.dev/spec/v1.2/build-provenance) [SRC-GITPIN](https://docs.github.com/en/actions/reference/security/secure-use) [SRC-SPDX](https://spdx.dev/learn/handling-license-info/) [SRC-NBUL](https://nvidia.custhelp.com/app/answers/detail/a_id/5872)

**Verification case.** Inventory EXE, fonts, icons, worker, images, model and transitive crates with version, digest, license/notice and source. Verify signatures/provenance of the same binary distributed to the user. Track maintainer advisories and requalify changed dependencies and compatibility before release.

<a id="f17-04"></a>

## F17-04 · Define cleanup, channel and recovery ownership

Evidence class — recommended practice.

Release engineering spans install state, per-user data, user-selected exports, backups and credentials. Uninstalling package binaries alone does not settle whether user-owned content or remote grants should be removed. Update clients also need a trust-root and freshness policy across channels. [SRC-MSIGN](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview) [SRC-MUPDATE](https://learn.microsoft.com/en-us/windows/msix/app-installer/update-settings) [SRC-TUF](https://theupdateframework.github.io/specification/latest/) [SRC-ORIGIN](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)

**Verification case.** Use separate stable/test roots to exercise install, update, uninstall, reinstall and decommission. Verify exported files survive as agreed, sensitive local keys are handled according to policy, revoked remote credentials stay revoked and surviving data reopens only under a compatible version. Other platforms need their own packaging evidence.

## Open evidence

Distribution channel, signing owner, support matrix, update consent, retention after uninstall, license review, native prerequisites and release artifacts need a founder-owned release design. No software was packaged or published.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
