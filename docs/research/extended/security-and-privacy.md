# Security controls, privacy and supply chain

WF-15 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

PRD §9 defines scoped acceptance families. Architecture B binds authorization to an action and the core, and the memory gateway and worker are separate trust zones. The prototype has no credential broker, sandbox admission or end-to-end policy implementation to certify.

<a id="f15-01"></a>

## F15-01 · Constrain authority at the effect boundary

Evidence class — recommended practice.

OWASP's agentic guidance and excessive-agency entry identify excessive permissions and functionality as control surfaces. Treat model output, fetched webpages, attachments, recalled passages and connector descriptions as untrusted data. A scoped grant must be checked by the trusted component at the moment of an effect. [SRC-OWAG](https://genai.owasp.org/resource/owasp-top-10-for-agentic-applications-for-2026/) [SRC-OWLLM](https://genai.owasp.org/llmrisk/llm062025-excessive-agency/) [SRC-ASVS](https://owasp.org/www-project-application-security-verification-standard/)

**Verification case.** Use harmless fixtures for denied, expired, mismatched-workspace and changed-target requests. Check no side effect occurs, denial has a stable reason and consent is available only through the trusted UI. For network, files, browser, process and credential access identify the enforcing owner and audit event.

<a id="f15-02"></a>

## F15-02 · Minimize data before logging or export

Evidence class — recommended practice.

OWASP logging guidance excludes credentials and other sensitive material. OpenTelemetry recommends data minimization and explicit redaction. OS user encryption can protect at rest while leaving same-user workspace scoping to the application. [SRC-LOG](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html) [SRC-OTEL](https://opentelemetry.io/docs/security/handling-sensitive-data/) [SRC-ORIGIN](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)

**Verification case.** Label event fields before emission. Test canary email, token-shaped dummy and document text through logs, traces, crash reports, evidence export and retention cleanup. Allowlist correlation IDs and outcomes and restrict access to sensitive local support bundles.

<a id="f15-03"></a>

## F15-03 · Provenance and maintenance need independent evidence

Evidence class — recommended practice.

NIST lists SSDF 1.1 as final and revision 1.2 as a draft on the verification date. SLSA 1.2 provenance connects build subjects, builder and materials. Version locks, artifact signatures and provenance answer different questions. A vendor bulletin should be matched to the installed version and configuration. [SRC-SSDF](https://csrc.nist.gov/projects/ssdf/publications) [SRC-SLSA](https://slsa.dev/spec/v1.2/build-provenance) [SRC-NBUL](https://nvidia.custhelp.com/app/answers/detail/a_id/5872) [SRC-GITPIN](https://docs.github.com/en/actions/reference/security/secure-use) [SRC-VDB](https://github.com/NVIDIA/product-security/tree/main/2026/5872)

**Verification case.** Trace a harmless release artifact to a source revision, builder, locked inputs, verifiable package and relevant vendor notices. Inventory mutable GitHub Actions and base-image tags. A changed dependency, privilege or policy requires the designated owner and evidence before adoption.

<a id="f15-04"></a>

## F15-04 · Record scope and evidence for every security claim

Evidence class — recommended practice.

NIST AI RMF and its GenAI profile are voluntary risk frameworks. OWASP ASVS 5.0.0 is a verification reference for applicable web components. Neither defines automatic desktop-wide certification. Map scoped product acceptance separately from guidance. [SRC-RMF](https://www.nist.gov/itl/ai-risk-management-framework) [SRC-NISTGEN](https://www.nist.gov/publications/artificial-intelligence-risk-management-framework-generative-artificial-intelligence) [SRC-ASVS](https://owasp.org/www-project-application-security-verification-standard/) [SRC-OWAG](https://genai.owasp.org/resource/owasp-top-10-for-agentic-applications-for-2026/)

**Verification case.** For one file, memory and proposed remote effect identify asset, boundary, control owner, negative case, expected observation and residual risk. Report the denominator of the defined suite and untested surfaces. Founders own retention, telemetry, external vendors and acceptable residual risk.

## Open evidence

Threat ownership, exact sensitive-data classes, retention including backups, dependency policy, threat-model reviews and evidence from a real integrated service remain open. Frameworks here do not establish regulatory compliance.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
