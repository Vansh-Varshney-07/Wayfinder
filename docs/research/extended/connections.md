# Native connectors, OAuth and Model Context Protocol

WF-12 · Independent research verified 2026-12-06 · Checkout `a8dc6f38f982dc555489c4669b775531525163a3`.

## Wayfinder baseline

The product calls for scoped grants and a Rust credential boundary. No desktop OAuth provider, MCP transport or credential cache was found. Protocol findings are conditional on implementing the corresponding client/transport. All fixtures can be simulated without live accounts.

<a id="f12-01"></a>

## F12-01 · Native authorization in an external browser

Evidence class — mandatory standard.

RFC 8252 specifies an external user agent for native apps and PKCE for public native clients. Loopback redirection has its own URI and port rules. An embedded WebView login or a shipped static client secret cannot provide the intended public-client boundary. [SRC-OAUTH](https://www.rfc-editor.org/rfc/rfc8252.html) [SRC-BCP](https://www.rfc-editor.org/rfc/rfc9700.html)

**Verification case.** For a future native public client, use a mock authorization server. Validate browser handoff, state/request correlation, PKCE, the registered redirect rules and loopback transient ports. Distinguish declined consent, closed browser and expired request, with no token issued to the wrong session.

<a id="f12-02"></a>

## F12-02 · Refresh and storage bind to account and workspace

Evidence class — mandatory standard.

RFC 9700 §4.14 requires sender-constrained refresh tokens or rotation to detect replay for public clients under that clause. OAuth 2.1 draft-17 is a work in progress. Windows DPAPI can bind data to a user's logon, while several Wayfinder workspaces may share that user. [SRC-BCP](https://www.rfc-editor.org/rfc/rfc9700.html) [SRC-DRAFT](https://datatracker.ietf.org/doc/draft-ietf-oauth-v2-1/) [SRC-ORIGIN](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) [SRC-LOG](https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html)

**Verification case.** Test two accounts in one OS account, concurrent refresh, a revoked grant and disconnect during a pending action. Serialize refresh per credential, bind returned grants to the intended account/workspace, avoid plaintext logs and request renewed consent only where required.

<a id="f12-03"></a>

## F12-03 · Validate resource and audience at the MCP boundary

Evidence class — mandatory standard.

The dated 2026-07-28 MCP authorization spec covers HTTP transport and resource-specific authorization. Its security guidance prohibits token passthrough. Stdio integrations have different credential handling. Connecting to a server does not authorize every tool it lists. [SRC-MCP](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization) [SRC-MCPSEC](https://modelcontextprotocol.io/specification/2026-07-28/basic/security_best_practices) [SRC-OAUTH](https://www.rfc-editor.org/rfc/rfc8252.html)

**Verification case.** Build a fake resource server and namespaced credentials for A and B. Validate resource/audience match, requested scope, tool-specific approval, revocation, and a denial before any remote effect. Render untrusted connector metadata as data. Avoid silently broadening scope on a discovery error.

<a id="f12-04"></a>

## F12-04 · Version negotiation, multi-round input and partial failure

Evidence class — platform convention.

The July 2026 MCP update introduced a stateless core and multi-round request input. Correlating a request across rounds is distinct from storing a permanent server session or Wayfinder approval. Older peers require a known compatible version or an explicit refusal. [SRC-MCPNEW](https://blog.modelcontextprotocol.io/posts/2026-07-28/) [SRC-MCPVER](https://modelcontextprotocol.io/specification/versioning) [SRC-HTTP](https://www.rfc-editor.org/rfc/rfc9110.html) [SRC-RETRY](https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/)

**Verification case.** Test a compatible old peer, unsupported protocol date, lost response to an approved effect, input-required round trip, 401, 403, 429 and intermittent 5xx. Keep action identity stable, apply bounded backoff where safe and verify unknown outcomes before replay. Record any provider-specific assumptions.

## Open evidence

Provider-specific scope names, redirect registration, idempotency support, quota headers, revocation SLA and supported MCP versions require a selected provider and contract tests. OAuth 2.1 was an Internet-Draft, revision 17, on the verification date.

These verification cases are designs for later qualification. [Search history](../research-prompts/search-log.md) · [Source metadata](../sources/index.json) · [Research synthesis](../synthesis/research-synthesis.md).
