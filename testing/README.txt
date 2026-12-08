Wayfinder Windows checkpoint

Run Run-Wayfinder.cmd to open the saved build for this checkpoint.
Use the page checklists alongside it for final walkthroughs.
The executable is local to this checkout. It uses the same theme, profile preferences, and workspace database as the desktop shortcut.
The previous Home checkpoint is retained under build/home-workspaces.

Run python -B testing/verify_home_database.py from the repository root to verify
the Home SQLite schema, workspace filtering, and migration rollback with disposable data.

Workspace and Activity checkpoint, 2026-12-06
Rust formatting and all 8 Rust tests passed. This includes exclusive ownership,
workspace selection after reopen, and scoped Activity.
All 3 database tests passed with SQLite 3.49.1.
The locked Windows build and saved launcher passed a smoke test. The running
checkpoint created an empty schema-v1 WAL database under a disposable profile.
Native screen-reader verification and Clippy were not run for this checkpoint.

Workspace deletion and Activity filters checkpoint
9 Rust tests passed using the cached locked dependencies and Rust's bundled linker.
3 SQLite schema tests passed. The rebuilt Windows executable started and opened
a disposable database. See Workspaces.txt and Activity.txt for manual checks.

Desktop pages checkpoint
The root shortcut and testing launcher use identical Windows executables.
Startup opened a disposable SQLite database. Nine Rust tests and three SQLite
tests passed. The Rust navigation test exercised typed workspace deletion.
All design pages have routes. Registry, execution, file management, provider
accounts, browser profiles, permissions and data lifecycle remain pending.

Current native UI review
Open Wayfinder.lnk from the project root to use the current rebuilt desktop.
Run-Wayfinder.cmd opens the saved desktop-pages checkpoint recorded above.
See docs/design/DESKTOP-UI-AUDIT.md for the matched screenshot and interaction
evidence. Run python -B testing/verify_desktop_ui.py --check before closing
an app UI/UX change.
