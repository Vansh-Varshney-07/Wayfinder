# Wayfinder desktop backend integration audit

Scope covers the checked-out Windows desktop and the app-wide prototype. Status comes from the Rust entry points, database, provider bridge, Python tools, and visible pages. [Prototype coverage](WAYFINDER-WORK-DESIGN-DRAFT.md#capability-coverage) · [Desktop component inventory](COMPONENT-INVENTORY.md)

## Current desktop connections

| Surface | Existing path used by the desktop |
| --- | --- |
| Workspace picker and management | The shell uses the existing workspace client. SQLite owns workspace identity, active selection and workspace events. Manage opens the existing picker and typed deletion flow. [Workspace UI](../../apps/wayfinder/desktop/src/workspaces.rs) · [Workspace store](../../apps/wayfinder/desktop/src/workspace_store.rs) |
| Home, Assistant and companion | The toolbar and companion open the active workspace's actual Home conversation state. The composer uses the configured provider and its existing route, waiting, stop and error handling. The expanded Widget has five editable, session-local links to desktop routes. Manage offers a feature search and opens with Ctrl+Shift+K. [Home](../../apps/wayfinder/desktop/src/home.rs) · [Provider adapter host](../../apps/wayfinder/desktop/src/provider_chat.rs) |
| Activity | Existing SQLite events, filters, table and timeline remain available. The Home read model also consumes stored task rows for running, attention and completed states. An executor and authoritative receipts are separate gaps. [Activity](../../apps/wayfinder/desktop/src/activity.rs) |
| Library | Existing workspace file picker, managed UTF-8 meeting text import and preview. [Library entry point](../../apps/wayfinder/desktop/src/pages.rs) · [Artifact store](../../apps/wayfinder/desktop/src/meeting_artifacts.rs) |
| Automations, Agents, Skills and Tools | Local manifest discovery, workflow drafts, bundled tool details and dependency routes. [Discovery](../../apps/wayfinder/desktop/src/resource_library.rs) · [Tool UI](../../apps/wayfinder/desktop/src/tool_library.rs) |
| Account checks and setup | Existing workspace-scoped Gmail connect/check and Google setup checks. [Provider host](../../apps/wayfinder/desktop/src/provider_chat.rs) · [Google account adapter](../../apps/wayfinder/Googleagent/google_connection.py) |
| Memory | Existing explicit remember, recall and forget commands. The local-only memory question path sends eligible workspace context to configured Ollama. [Memory Gateway](../../apps/wayfinder/desktop/src/memory_gateway.rs) · [Provider routing](../../apps/wayfinder/desktop/src/provider_chat.rs) |
| Settings and Profile | Existing eframe storage retains theme choices, sidebar geometry and display name. The refreshed built-in palettes keep their preference IDs. [Shell storage](../../apps/wayfinder/desktop/src/main.rs) |

## Backend missing for the proposed behavior

| Capability | Missing production work |
| --- | --- |
| File work and formats | An authorized root/file registry and host operation plan for moves, rename, duplicate review, conversion and verification. The Library text import is a useful completed slice, with a narrower contract. |
| Task execution, reviews and recovery | A durable task and step engine linking intent, approval, attempt and receipt. Pause, selective retry, interruption recovery, reconciliation and a shared approval queue require this owner. Dashboard task feed fields alone do not supply execution data. |
| Browser sessions and website work | Managed browser session lifecycle, scoped site/account binding, visible manual takeover, submission review and durable reconciliation. |
| Scheduling, notifications and background work | A persistent workflow definition/version, trigger and occurrence model, scheduler, admission, missed-run and expiry policy, safe resume, tray and OS notification delivery. The database document defines logical contracts. |
| Artifacts beyond the text slice | Collections, trash, revisions, fidelity-qualified preview/export and formats beyond the implemented import path. |
| Security and data operations | Durable access grants, scope revalidation and revocation, protected-action pause, retention/cleanup, backups and conflict-aware restore. Current overview counts and informational panels cover a smaller capability. |
| Desktop companion and Widget preferences | The native companion is an Assistant entry point, and the widget uses session-local shortcut choices. Persisted customization, independent visibility, movable OS surfaces and standalone companion animation are still separate work. |
| Full V1 desktop runtime | Rust core command/event contracts and a production Tauri 2/React frontend. The Tauri design preview hosts the approved frontend with sample state, while the eframe/egui checkpoint owns live data. The architecture specifies a fresh V1 with its own app data and a separate Iron Web store. [V1 architecture](../architecture/ARCHITECTURE.md#v1-architecture-plan) · [Database design](../architecture/database.md) |

## Backend exists, with missing integration or logic

| Capability | Existing component | Observed gap |
| --- | --- | --- |
| Attachments in chat | Native file picker and per-session staged paths | The composer stores and displays paths, and the provider request is assembled separately. Staged files are absent from the model payload. Until the host adds access and destination review, the UI describes them as staged locally. |
| Meeting results | Transcript worker, result validation, staging and Rust artifact publishing primitives | Provider chat exposes meeting drafts as a response. It does not hand staged worker results to the Rust publisher as a desktop artifact transaction. Desktop text import remains the available Library entry point. |
| Public research | Gemini search adapter and source metadata | Desktop task orchestration, reviewed provider transfer, evidence validation, citation persistence and artifact revision are missing. |
| Google Docs, Calendar and Gmail actions | Python prepare, dispatch and verification paths, plus account setup code | Desktop setup and dependencies are reachable. Calling the write adapters from a task requires a Rust authority owner, exact approval, a durable claim and receipt, and reconciliation fences. |
| Capture and speech | Microphone selection/capture and local/Google transcription entry points | Desktop consent and capture lifecycle, capture status, supported source selection and integration with meeting artifact output remain to be wired. |
| Tools, skills and agents | Discovery and a categorized action catalogue | Discovery does not register or grant the capability. An allowed runtime needs version validation, scope binding, job invocation, refusal and output evidence. The current document instructions and model catalogue descriptions do not grant tools. |
| Memory | Iron Web engine and initial Gateway commands | The current desktop supports workspace notes and local context. The proposed UI correction, source provenance view, disable-use-and-writes control, changed-source invalidation and shared promotion need explicit Gateway commands and qualification. |
| Cross-app assistant context | Real model chat, workspace-scoped drafts and history in memory | Opening from another page shares the conversation. The current page, task state, approval queue and file content are not automatically passed into the model. Add scoped context references and truthful citations only after the authoritative sources exist. |
| Chat persistence | In-memory conversation and draft in each workspace home state | SQLite workspace records do not restore the conversation after restart. Storage ownership and deletion/retention must be linked to a durable conversation contract. |

Implementation references for adapter-specific gaps are the [worker tool inventory](../../apps/wayfinder/Googleagent/README.md#tool-inventory-and-connector-contract), [Google dispatch](../../apps/wayfinder/Googleagent/google_tools.py), [public research](../../apps/wayfinder/Googleagent/research_tool.py), [transcription](../../apps/wayfinder/Googleagent/transcription.py) and [workspace memory design](../../Iron%20Web%201.0/workspace_memory.md).
