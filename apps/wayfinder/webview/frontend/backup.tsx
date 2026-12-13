import { createSignal, onMount } from 'solid-js';
import { invoke } from '@tauri-apps/api/core';
import type { LibraryItem } from './library';

import { seal, unlock, type Entry, type Archive } from './archive';
const utf8 = new TextEncoder();

type Props = {
  workspace: string;
  workspaceName: string;
  items: LibraryItem[];
  all?: boolean;
  restore: boolean;
  close: (message?: string) => void;
};
export function BackupDialog(props: Props) {
  let dialog!: HTMLDialogElement;
  const [busy, setBusy] = createSignal(false);
  const [error, setError] = createSignal('');
  const [preview, setPreview] = createSignal<Archive>();
  onMount(() => dialog.showModal());
  async function submit(event: SubmitEvent & { currentTarget: HTMLFormElement }) {
    event.preventDefault();
    if (busy()) return;
    const form = event.currentTarget;
    const fields = new FormData(form);
    const password = String(fields.get('password') || '');
    setBusy(true);
    setError('');
    try {
      const snapshot = preview();
      if (snapshot) {
        const result = await invoke<{ message: string }>('library_command', {
          request: {
            action: 'restore_backup',
            workspace: props.workspace,
            archive: snapshot.id,
            documents: snapshot.documents,
          },
        });
        props.close(result.message);
      } else if (props.restore) {
        const file = fields.get('backup');
        if (!(file instanceof File) || !file.size || file.size > 13000000)
          throw Error('Choose a .wfbackup file under 13 MB.');
        const archive = await unlock(await file.text(), password);
        form.reset();
        setPreview(archive);
      } else {
        if (password !== fields.get('confirm')) throw Error('Passwords must match.');
        const result = await invoke<{ backup: Entry[] }>('library_command', {
          request: {
            ...(props.all
              ? { action: 'stage_library', workspace: props.workspace }
              : {
                  action: 'stage_backup',
                  workspace: props.workspace,
                  documents: props.items.map((item) => [item.id, item.revision]),
                }),
          },
        });
        const archive = { id: crypto.randomUUID().replaceAll('-', ''), documents: result.backup };
        const encoded = await seal(archive, password);
        if (JSON.stringify(await unlock(encoded, password)) !== JSON.stringify(archive))
          throw Error('Backup verification failed.');
        if (await invoke<boolean>('save_backup', { encoded }))
          props.close('Password-protected backup saved and verified.');
      }
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setBusy(false);
    }
  }
  return (
    <dialog
      ref={dialog}
      aria-labelledby="backup-heading"
      onCancel={(e) => {
        e.preventDefault();
        if (!busy()) props.close();
      }}
    >
      <form onSubmit={submit}>
        <header class="dialog-head">
          <h2 id="backup-heading">{props.restore ? 'Restore documents' : 'Back up documents'}</h2>
        </header>
        <div class="dialog-body copy-review">
          <strong>{props.workspaceName}</strong>
          <p>
            {props.restore
              ? 'Restore creates new documents and reuses matching collection paths. Existing copies and matching names stay intact.'
              : 'Includes saved text, titles, favourites and collection paths. Drafts, history, credentials and permissions are excluded. Deleting originals leaves the backup intact.'}
          </p>
          {props.all && (
            <p>
              All saved documents in this workspace except Trash, regardless of filters. Up to 100 documents
              and 4 MiB of text.
            </p>
          )}
          {(!props.restore || preview()) && (
            <ul>
              {(preview()?.documents || props.items).map((item, index) => (
                <li>
                  {item.name} · {item.format.toUpperCase()}
                  {preview() && (
                    <details>
                      <summary>
                        {preview()!.documents[index].favorite ? '★ · ' : ''}Inspect saved text ·{' '}
                        {utf8.encode(preview()!.documents[index].text).length.toLocaleString()} bytes
                      </summary>
                      <p>
                        {preview()!
                          .documents[index].paths?.map((path) => path.join(' / '))
                          .join(', ')}
                      </p>
                      <pre
                        style={{
                          'white-space': 'pre-wrap',
                          'overflow-wrap': 'anywhere',
                          'max-height': '240px',
                          overflow: 'auto',
                        }}
                      >
                        {preview()!.documents[index].text}
                      </pre>
                    </details>
                  )}
                </li>
              ))}
            </ul>
          )}
          {!preview() && (
            <>
              {props.restore && (
                <label>
                  Backup file
                  <input type="file" required name="backup" accept=".wfbackup" />
                </label>
              )}
              <label>
                Password
                <input
                  type="password"
                  name="password"
                  required
                  minlength={12}
                  maxlength={256}
                  autocomplete={props.restore ? 'current-password' : 'new-password'}
                />
              </label>
              {!props.restore && (
                <>
                  <label>
                    Confirm password
                    <input
                      type="password"
                      name="confirm"
                      required
                      minlength={12}
                      maxlength={256}
                      autocomplete="new-password"
                    />
                  </label>
                  <p>Use at least 12 characters. Wayfinder cannot reset your backup password.</p>
                </>
              )}
            </>
          )}
          {error() && <p role="alert">{error()}</p>}
        </div>
        <footer class="dialog-foot">
          <button type="button" class="btn" disabled={busy()} onClick={() => props.close()}>
            {preview() ? 'Close without restoring' : 'Cancel'}
          </button>
          <button class="btn primary" disabled={busy()}>
            {busy()
              ? 'Working…'
              : preview()
                ? 'Restore copies'
                : props.restore
                  ? 'Preview backup'
                  : 'Save backup'}
          </button>
        </footer>
      </form>
    </dialog>
  );
}
