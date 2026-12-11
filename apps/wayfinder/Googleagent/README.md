# Googleagent meeting worker and connectors

The first slice takes a timestamped transcript, prepares the meeting-analysis
request for Wayfinder's selected model, and validates the model's answer.
The result contains a summary in the requested language, decisions, action
items, and review proposals for email, a calendar invite, research, or a
document. Each decision, task, and proposal refers back to timestamped
segments. Unresolved dates and owners can be carried into the review.

## Try the worker

Use Python 3.12 from this folder. The worker uses the standard library.

```powershell
Get-Content -Raw -Encoding utf8 example.json | python -B meeting_agent.py finish
python -B -m unittest discover -v
```

The example includes a synthetic transcript and a canned model reply. It
demonstrates the handoff and review output without a model or Google account.

## Try model chat in the desktop

Build the desktop with Python 3.12 available. The development build records
the resolved Python executable and starts the checkout's provider adapter
through inherited pipes. Open a workspace and use the provider picker and **Model settings** in the Home composer.

1. Select NVIDIA, OpenAI, Anthropic, Google Gemini, Z.ai, local Ollama, or
   an OpenAI-compatible HTTPS endpoint. The **Meta Llama (NVIDIA)** option
   uses the workspace's NVIDIA credential and a Meta Llama model ID.
2. Enter an exact model ID. For NVIDIA, one model to try if your account has
   access is `meta/llama-3.3-70b-instruct`. [NVIDIA model reference](https://docs.api.nvidia.com/nim/reference/meta-llama-3_3-70b-instruct)
3. Open **API key** and paste the API key into the masked
   input. **Save key** stores it in Windows Credential Manager. The record
   is bound to this workspace, provider and endpoint. **Check saved key**
   reports its presence and **Remove key** removes that record. The UI,
   logs, repository and chat messages receive no saved key value.
4. For an online provider, enable remote models in this workspace, review
   the destination, and send. Provider usage may be billed by the provider.
   Local Ollama uses `127.0.0.1:11434`, checks for an installed local GGUF
   model before sending text, and uses no API key. If you operate Ollama,
   configure it with cloud features disabled. [Ollama local-only settings](https://github.com/ollama/ollama/blob/main/docs/faq.mdx)
5. Switch to **Meeting transcript** to test analysis and draft generation.
   Enter an output language or use the English default. Paste one
   timestamped statement per line:

   ```text
   00:00:00 Riya will compare the supplier quotes.
   00:00:12 We agreed to meet again next week. The date is still open.
   ```

The provider chat uses selected text and recent turns on the same route.
In Message mode it also receives the bundled tool catalog used by the desktop
Tools page. This gives the model names, action IDs and prerequisites for tool
questions. Home chat does not verify connection readiness, run these tools or
include locally discovered entries. Meeting transcript requests keep their
separate output instructions.
Conversations are scoped by workspace, mode, provider, model and endpoint.
A workspace has one composer draft. The plus button stages files locally. Model requests use message text and do not include these files. Chat settings and history last for this app session. Saved credentials survive restart.
Stop waiting cancels local processing and may leave a request that was
already received at the provider. The prototype shows a completed reply
as text and meeting follow-ups as drafts.

**Settings → Connections → Check Google setup** checks for the existing
Google Workspace Desktop OAuth client in the private settings folder.
Workspace refresh tokens stay in Windows Credential Manager. The Gemini
model provider uses its own key. Existing developer Google connections
remain scoped to the identity they were authorized for.

For Gmail, select a workspace and open **Settings → Connections → Gmail**.
Enter the Google account email, click **Connect Gmail**, and finish consent
in the system browser. Use **Check connection** with the same email after
restarting. The credential stays in Windows Credential Manager, bound to
the workspace and verified Google account.

Gmail's impact analysis follows CONN-001, CONN-002 and P7-Q3. The new
desktop controls reuse the installed-app PKCE flow and the existing
send-only scope. The check verifies identity and refresh permission.
Inbox access and tool dispatch remain separate capabilities. The
synthetic adapter test verifies the workspace credential target and
scope, while the existing OAuth tests cover callbacks and mismatches.
The desktop adapter also verified the existing Gmail test connection.

[OpenAI chat](https://developers.openai.com/api/reference/resources/chat) ·
[Claude Messages](https://platform.claude.com/docs/en/api/messages/create) ·
[Gemini compatibility](https://aistudio.google.com/docs/openai) ·
[Z.ai chat](https://docs.z.ai/api-reference/llm/chat-completion) ·
[Ollama chat](https://docs.ollama.com/api/chat)

### Impact analysis and remaining agent work

The native chat entry point now launches a supervised provider adapter for
one request. AI-005 and AI-006 cover the chosen route and provider limits.
RUNTIME-002 and AI-008 cover bounded subprocess completion and treating
provider text as untrusted. B06 and SEC-002 cover Windows credential
storage and secret-free outputs. The adapter qualifies only text chat.
Meeting mode reuses the worker schema to validate evidence and draft kinds.
The existing design sets Local Models Only as the initial workspace policy.

The remaining agent work includes source-specific recording controls, the
host tool registry and dispatcher, persistent task and approval state,
automatic publication to Artifacts, and reviewed Google effects in Needs
Attention. The full app still needs provider-specific smoke tests with
the user's authorized keys, plus packaging and native accessibility
qualification. Google OAuth validation and the approved private Docs
smoke test use the separate Workspace connector described below.

Development verification includes a synthetic key save, lookup and
removal in Windows Credential Manager, a native-host private-pipe request
blocked by Local Models Only, and a successful round trip through the
native host and Python adapter to a simulated Ollama server.

## Transcription

The transcription command accepts a 16 kHz mono signed 16-bit little-endian
PCM stream on stdin and returns timestamped JSON segments. The capture host
owns permission, the recording indicator, pause and stop, and selecting
microphone and meeting audio. It should close the pipe when the meeting ends
and discard raw samples after processing. Neither transcription route writes
an audio or video file.

- **Local, default.** Install `faster-whisper==1.2.1` in the agent's Python
  environment and supply an existing CTranslate2 Whisper model directory to
  `transcription.py --model-dir <path>`. CPU is the default. Use
  `--device cuda` on a compatible machine. The worker loads only local model
  files and feeds normalized audio samples directly to the local model.
  [faster-whisper setup](https://github.com/SYSTRAN/faster-whisper)
- **Google Cloud, per meeting.** Enable Cloud Speech-to-Text in a billing
  project, use the account authorized for that project, and configure its
  [Application Default Credentials](https://docs.cloud.google.com/docs/authentication/provide-credentials-adc).
  Install `google-cloud-speech==2.41.0` in the connector environment. After
  the user approves that meeting's upload, invoke `transcription.py --provider
  google --allow-cloud --google-project <project-id> --language en-US` from the
  trusted host. This sends up to 50 seconds at a time inline to Speech-to-Text,
  with no Cloud Storage bucket. A phrase that crosses a chunk boundary may
  need correction in the transcript. [Google Speech request limits](https://docs.cloud.google.com/speech-to-text/docs/quotas)

## Meeting files for Artifacts

```powershell
Get-Content -Raw -Encoding utf8 example.json | python -B meeting_agent.py artifacts
```

The result is a versioned package bound to the original workspace and run.
It contains a UTF-8 transcript, meeting notes with timestamp references, and
Word drafts when requested. Each entry includes a generated safe name, media
type, SHA-256, and Base64 bytes. The core should recheck the job and workspace
binding, enforce its format and size allowlist, verify and stage the bytes,
then publish versions and provenance through its Rust-owned Artifacts flow.
Only confirmed publications should appear in the Artifacts library.

The native desktop can now import a transcript or meeting notes as managed
text using **Artifacts → Library → Import meeting text**. Open the copied text
from its tile. The library follows the active workspace and renders previews
as plain text. The automated worker handoff still needs the main runtime.
The picker accepts UTF-8 `.txt` files of up to 1 MiB. Word drafts remain in the
worker's package until the desktop has a document adapter.

To see the example in the desktop, run this from the Googleagent folder:

```powershell
$result = Get-Content -Raw -Encoding utf8 example.json | python -B meeting_agent.py artifacts
if ($LASTEXITCODE -ne 0) { throw "Could not generate the example artifacts." }
$package = $result | ConvertFrom-Json
$demo = New-Item -ItemType Directory -Path (Join-Path $env:TEMP ("wayfinder-meeting-" + [guid]::NewGuid()))
foreach ($file in $package.files) {
    [IO.File]::WriteAllBytes((Join-Path $demo.FullName $file.name), [Convert]::FromBase64String($file.bytes_base64))
}
$demo.FullName
```

Choose `transcript.txt` or `meeting-notes.txt` from the reported folder in
the native picker. The fixture contains synthetic text and no raw audio.

## Add Google Workspace sign-in

1. Open [Google Cloud OAuth clients](https://console.cloud.google.com/auth/clients),
   select your project, and create an OAuth client with application type
   **Desktop app**. Configure the consent screen and add your account as a
   test user if the app is in Testing. Enable the Gmail, Calendar, or Drive
   and Docs APIs for the capabilities you plan to exercise.
   [Google credential setup](https://developers.google.com/workspace/guides/create-credentials)
2. Download the client JSON. Create the settings folder below and save the
   file there as `oauth-client.json`. Use the downloaded JSON as-is.

   ```powershell
   New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\Wayfinder\Googleagent"
   ```

3. From this folder, run:

   ```powershell
   python -B google_connection.py connect --workspace my-test --capability docs --account you@example.com
   python -B google_connection.py check --workspace my-test --capability docs --account you@example.com
   ```

   Choose `docs`, `calendar`, or `gmail`. Each command requests that service's
   scoped permission plus identity. The system browser handles consent,
   the loopback callback checks state and PKCE, and the connector verifies the
   selected account. Refresh tokens are stored in Windows Credential Manager.
   Use `disconnect` with the same arguments to revoke the grant. Google may
   also revoke other permissions granted to that project for the account.

This CLI is for testing developer OAuth. Wayfinder's Rust credential broker
still needs to bind the connected account to the actual workspace before
making app requests. Sending email, inviting people, and publishing changes
to Google Docs go through the main agent's reviewed action path.

## Handoff to the main agent

1. The host validates the run and workspace, authorizes the transcript and
   selected model route, and passes the job JSON to `meeting_agent.py prepare`
   over stdin. The job includes transcript segments, target language, and the
   permitted proposal kinds. Use `example.json` for the version 1 field layout.
2. The host calls its model with `instructions` as instructions and
   `meeting_data` as untrusted input. Bind the reply to the original job and
   enforce the task's budget, timeout, and cancellation.
3. The host calls `meeting_agent.py finish` with the original job and the model
   reply. Success writes JSON to stdout. Contract errors write a redacted
   JSON error to stderr and exit with code 2. Evidence validation checks the
   segment IDs and resolves timestamps. The review still needs to check
   whether the cited text supports each claim.
4. Map `needs_review` proposals to Needs Attention. The host resolves recipients,
   calendar account and time zone, research scope, or document destination.
   It owns the exact approval record and dispatches approved actions through
   its adapter. A completed analysis and a completed external action have
   separate outcomes. The worker returns document content as a draft.

This is a prototype payload contract for the worker. The application host
owns authenticated process launch, framing, workspace authority, shared
approval views, persistence, provider receipts, and secret handling.
[Worker and approval decisions](../../../docs/architecture/ARCHITECTURE.md)

## Tool inventory and connector contract

Run `python -B tool_catalog.py` in this folder to inspect the version 1
inventory. The tools can be exercised without starting the Meeting Agent.

| Tool | Inputs and outcome |
| --- | --- |
| `docs.read` | Read the first tab of a permitted Google Doc by ID. Returns the title and structured document body. |
| `docs.create` | Convert approved title and text to a Google Doc in one Drive upload. Returns a confirmed ID and link when Google returns the matching write marker. |
| `calendar.list` | Read a calendar's events for an explicitly offset date range with a page size of 50. |
| `calendar.create` | Create an event and notify the exact reviewed invitees. The approved calendar ID and start/end offsets are part of the request. |
| `gmail.send` | Send approved plain-text email to the reviewed recipients. Wayfinder keeps its draft locally. Gmail's receipt confirms acceptance by Gmail. |
| `research.public_web` | Send an approved public query to a configured Gemini model and return a grounded answer with source links. A separate Gemini API key and budget are required. |
| `capture.list_microphones`, `capture.microphone` | List Windows DirectShow microphones without recording, then capture the approved microphone via the host's configured FFmpeg. Capture returns a 16 kHz mono PCM pipe and releases it on context exit. |
| `speech.transcribe_local`, `speech.transcribe_google` | Turn authorized PCM into timestamped segments. Local is the default. The Google route still needs per-meeting consent and its own Cloud credentials. |
| `meeting.prepare_analysis`, `meeting.validate_analysis`, `meeting.stage_artifacts` | Prepare bounded analysis input, validate source-backed decisions and drafts, and stage transcript, notes and Word draft data for the Rust publisher. |

Docs uses the existing per-file Drive permission. Gmail send-only access
does not grant mailbox reads, so its developer check confirms sign-in and
permission. To check Drive access or the primary Calendar endpoint without
fetching file or event contents, replace `check` with `probe` in the preceding
setup example. OAuth credentials still belong in the private Windows
settings folder. A Workspace OAuth client file does not configure Gemini
Search or Cloud Speech.
[Docs scopes](https://developers.google.com/workspace/docs/api/auth) ·
[Drive uploads](https://developers.google.com/workspace/drive/api/guides/manage-uploads) ·
[Calendar writes](https://developers.google.com/workspace/calendar/api/v3/reference/events/insert) ·
[Gmail send](https://developers.google.com/workspace/gmail/api/reference/rest/v1/users.messages/send) ·
[Gemini grounding](https://aistudio.google.com/docs/google-search?generate-content=true) ·
[Windows DirectShow input](https://ffmpeg.org/ffmpeg-devices.html#dshow)

For the trusted host, `google_tools.prepare` normalizes and freezes the
arguments. Bind the intent to its fingerprint, workspace and verified
Google account ID. On dispatch, the host must recheck the current
connection and permissions, durably claim the exact approved write once,
and issue the scoped `CredentialGrant` to the adapter. The worker and
model never receive the token. Use
`google_connection.refresh_saved_connection` only from this trusted side,
with the Google subject already selected in the workspace. The adapter
rejects mismatched argument fingerprints, scopes and workspace/account
bindings. An edited proposal receives a new approval.

If a Google write times out, keep its attempt in **Needs reconciliation**.
Use `verify_only=True` for read-only lookup of the original Calendar event
ID or Docs marker. No match is an uncertain result and does not authorize
another write. Gmail's send-only permission requires manual verification
against the original message, with the stable Message-ID as a reference.
The adapters issue no automatic retries.

The native runtime still needs to supply the account/workspace authority,
authorization UI, durable attempt journal and artifact publication. The
microphone tool covers the selected microphone only. Capturing remote
participant audio from an approved application and showing the native
recording controls remain host work. Raw audio and video are not saved by
the tools. The public research adapter accepts one reviewed public query
and requires separate provider setup. Treat returned source metadata as
untrusted data in the UI.

### Connection verification

The Windows developer test confirmed all three Google grants after saving
them. The Drive and Calendar read-only probes passed. One explicitly
approved private synthetic document was created through `docs.create`, and
`docs.read` returned its expected title and text. Gmail consent and refresh
were verified. Sending mail and Calendar invitations were exercised using
synthetic responses. Microphone discovery found one device outside the
sandbox, without recording. The 32 automated tests cover the authorization
contract, reply shape, access and rate-limit errors, lost acknowledgments,
and the worker pipeline. Live microphone capture, Google Cloud Speech,
Gemini Search, and the integrated approval and publication flow still need
their separate checks.

## Change-impact analysis

| Surface | Requirement and status |
| --- | --- |
| Transcript and model reply | AI-008 treats content as untrusted. The worker separates instructions and input, bounds message sizes, and validates fields, evidence and kinds in line with proposed RUNTIME-004. RUNTIME-002 deadline and cancellation enforcement belongs to the supervisor. |
| Live recording | DESK-018 requires just-in-time permission. Confirm capture sources, participant notice, processing and raw recording retention before adopting live capture. Prototype the Windows picker and microphone separately. Qualify meeting audio so the selected window and captured process do not accidentally include unrelated audio. |
| Google follow-ups | SEC-001 binds approval to the exact effect. CONN-002 depends on CONN-001 for OAuth and token lifecycle. The first slice returns drafts locally. Live Google dispatch needs an approved account, scopes, current grants, a receipt, and recovery for ambiguous outcomes. |
| Desktop surfaces | The current shell has Home cards and Activity. Live Running Tasks, Needs Attention and Artifacts wiring needs the main runtime and shared state. Verify decision editing, keyboard focus, approval denial, partial results and correct workspace routing when that integration arrives. |
| Memory | Iron Web retrieval and writes require the Memory Gateway and a decision about which meeting details can be remembered. The worker only receives the transcript that the host supplied for this run. |

The extended analysis ties optional Cloud processing to per-meeting consent
and applies ART-001 through ART-004 to package validation, plain-text preview,
verified publication and independent version history. CONN-001 and CONN-002
cover the OAuth callback, selected account, refresh and revocation. The
product publisher, desktop recording controls, and action adapters still
need the host's implementation. The decision is local by default, explicit
Google Cloud opt-in, and retention of derived outputs only.

The analysis used runtime integration, connector security, artifact security,
human–AI interaction, and quality and release procedures. The developer
transcription paths add optional SDKs in isolated environments. The project
catalogue retains its existing requirement statuses pending integrated
verification.

Verification on Windows covered 18 automated tests, a real CPU Whisper run
with downloaded tiny.en weights and synthetic speech held in memory, a
temporary synthetic Credential Manager entry that was removed after the
round trip, the Google Speech 2.41.0 request and response types, and three
artifact payloads from the CLI. The OAuth and Google transcription tests
used synthetic responses. Live Google consent, live calls, capture device
routing, publication and rendering in Artifacts and Needs Attention, and
opening the draft in Word still need integration checks.

### Desktop integration follow-up

- ART-001 and ART-002 govern manual import and plain-text preview. The native
  picker hands the selected file to the Rust workspace store. The store
  bounds input size, validates UTF-8, stages and rereads the managed copy,
  then publishes its scoped metadata. The preview rechecks the workspace.
- The additive SQLite version 2 migration keeps original workspace data
  and prevents removal of a workspace with saved artifacts. The existing
  core remains the only writer. Reopening after a failed publication
  reclaims unpublished managed copies. A version 1 desktop binary cannot
  read the migrated database. Preserve a version 1 backup before testing
  an older executable against real data.
- CONN-001, CONN-002 and SEC-001 continue to govern approval, account binding
  and token ownership. The main runtime still owns recording device
  permission, automatic artifact publication, and proposals routed to
  Needs Attention. Google actions require a verified account and review of
  the action. No provider credentials belong in worker context or the repo.
- The Rust tests used isolated workspaces and exercise publication, reopen
  and orphan recovery, invalid input, a workspace switch, cross-workspace
  preview denial, and the minimum-size egui preview. Native system picker
  interaction and assistive technology still need separate evidence.

- Windows provides a system picker for a display or application window and
  an audio loopback API that can target a process tree. Qualify the selected
  meeting app and capture scope together. [Screen capture](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture) · [Application loopback sample](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/)
- Google Cloud Speech-to-Text batch recognition for long recordings takes
  audio from Cloud Storage. Choosing that route requires a decision on data
  transfer, billing and storage lifecycle. [Batch recognition](https://docs.cloud.google.com/speech-to-text/docs/batch-recognize)
- Google exposes Gmail, Calendar and Docs through official MCP tools.
  A local draft can be mapped to Google only after resolving the exact
  destination and approval through the host. [Workspace tools](https://developers.google.com/workspace/guides/mcp-server-tools) · [Gmail draft tool](https://developers.google.com/workspace/gmail/api/reference/mcp/tools_list/create_draft)
