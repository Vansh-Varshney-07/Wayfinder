"""Exercise the staged Windows EXE against a disposable profile, without changing OS tasks."""
import ctypes
import json
from http.server import BaseHTTPRequestHandler, HTTPServer
from threading import Thread
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import time
from ctypes import wintypes


def close_main(process):
    user = ctypes.windll.user32
    callback = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    handles = []

    @callback
    def find(handle, _):
        pid = wintypes.DWORD()
        user.GetWindowThreadProcessId(wintypes.HWND(handle), ctypes.byref(pid))
        if pid.value == process.pid and user.IsWindowVisible(wintypes.HWND(handle)):
            title=ctypes.create_unicode_buffer(256)
            user.GetWindowTextW(wintypes.HWND(handle),title,256)
            if title.value == "Wayfinder":
                handles.append(handle)
        return True

    user.EnumWindows(find, 0)
    if not handles:
        return False
    for handle in handles:
        user.PostMessageW(wintypes.HWND(handle), 16, 0, 0)
    return True


class LocalModel(BaseHTTPRequestHandler):
    calls = 0

    def do_POST(self):
        request=json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        if request.get("model")!="wayfinder-test":
            self.send_error(400)
            return
        if self.path=="/api/show":
            result={"details":{"format":"gguf"}}
        elif self.path=="/api/chat":
            LocalModel.calls+=1
            result={"message":{"content":"fixture reply"}}
        else:
            self.send_error(404)
            return
        payload=json.dumps(result).encode()
        self.send_response(200)
        self.send_header("Content-Type","application/json")
        self.send_header("Content-Length",str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)


def scheduled_run(exe,env,db,workspace):
    with HTTPServer(("127.0.0.1",11434),LocalModel) as server:
        Thread(target=server.serve_forever,daemon=True).start()
        try:
            with sqlite3.connect(db) as store:
                store.execute("INSERT INTO desktop_preferences VALUES (?, 'true')",("localSchedules:"+workspace,))
                store.execute("INSERT INTO task(workspace_id,id,conversation_id,title,state,persistence_class,created_at_ms) VALUES (?,'flow-run','chat','Scheduled run','queued','durable',1)",(workspace,))
                store.execute("""INSERT INTO chat_workflow_v1(workspace,task,route,steps)
                            VALUES (?,'flow-run','{"provider":"ollama","model":"wayfinder-test"}','["First","Second"]')""",(workspace,))
                store.execute("INSERT INTO workflow_review_v1 VALUES (?,'flow-run',1)",(workspace,))
                store.execute("INSERT INTO scheduled_local_v1 VALUES (?,'flow-run',0)",(workspace,))
            store.close()
            for _ in range(2):
                subprocess.run([exe,"--check-due"],cwd=exe.parent,env=env,check=True,timeout=30)
            with sqlite3.connect(db) as store:
                state=store.execute("SELECT state, stage FROM task WHERE id='flow-run'").fetchone()
                assert state[0]=='completed',state
                assert LocalModel.calls==2, LocalModel.calls
            print("PASS: one approved local workflow executed both steps once across two ticks.")
        finally:
            server.shutdown()


def main(exe):
    root = Path(tempfile.mkdtemp(prefix="wayfinder-timer-test-"))
    env = dict(os.environ, WAYFINDER_DESKTOP_DATA=str(root), WEBVIEW2_USER_DATA_FOLDER=str(root / "browser"))
    db = root / "workspaces.sqlite3"
    missing = subprocess.run([exe, "--check-due"], env=env, cwd=exe.parent, timeout=20)
    assert missing.returncode == 1 and not db.exists(), "Missing profile must fail without creating a database"
    process = subprocess.Popen([exe], cwd=exe.parent, env=env)
    try:
        time.sleep(4)
        for _ in range(60):
            time.sleep(.25)
            if process.poll() is not None or (db.exists() and close_main(process) and process.poll() is not None):
                break
        assert process.wait(timeout=12) == 0
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
    workspace = "a"*32
    with sqlite3.connect(db) as store:
        store.execute("INSERT INTO workspace(id,name,name_key,created_at_ms) VALUES (?,'Test','test',1)",(workspace,))
        store.execute("INSERT INTO workspace_organisation(workspace_id) VALUES (?)",(workspace,))
        store.execute("UPDATE home_selection SET workspace_id=? WHERE singleton=1",(workspace,))
        store.execute("INSERT INTO conversation VALUES (?, 'chat', 'Test', 1)",(workspace,))
        store.execute("INSERT INTO desktop_chat(workspace,id,updated) VALUES (?,'chat',1)",(workspace,))
        store.execute("INSERT INTO task(workspace_id,id,conversation_id,title,state,persistence_class,created_at_ms) VALUES (?,'flow-test','chat','Scheduled review','queued','durable',1)",(workspace,))
        store.execute("""INSERT INTO chat_workflow_v1(workspace,task,route,steps)
                      VALUES (?,'flow-test','{"provider":"ollama","model":"test"}','["Example"]')""",(workspace,))
        store.execute("INSERT INTO workflow_review_v1 VALUES (?,'flow-test',1)",(workspace,))
        store.execute("""CREATE TRIGGER reject_review_delete BEFORE DELETE ON workflow_review_v1
                         BEGIN SELECT RAISE(ABORT, 'test write failure'); END""")
    store.close()
    failed = subprocess.run([exe, "--check-due"], env=env, cwd=exe.parent, timeout=20)
    assert failed.returncode == 1, "Failed transaction must report failure to Windows"
    with sqlite3.connect(db) as store:
        assert store.execute("SELECT state, revision FROM task WHERE id='flow-test'").fetchone() == ("queued", 0)
        assert store.execute("SELECT count(*) FROM workflow_review_v1 WHERE task='flow-test'").fetchone() == (1,)
        store.execute("DROP TRIGGER reject_review_delete")
    store.close()
    for _ in range(2):
        subprocess.run([exe, "--check-due"], env=env, cwd=exe.parent, check=True, timeout=20)
    with sqlite3.connect(db) as store:
        assert store.execute("SELECT state, revision FROM task WHERE id='flow-test'").fetchone()==("needs_attention",1)
        assert store.execute("SELECT count(*) FROM workflow_review_v1").fetchone()==(0,)
        assert store.execute("SELECT count(*) FROM chat_message").fetchone()==(0,)
    print("PASS: missing profile, startup, shutdown, failed tick rollback, one review after retry and no replay.")
    print(root)
    if "--fixture" in sys.argv:
        scheduled_run(exe,env,db,workspace)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())

