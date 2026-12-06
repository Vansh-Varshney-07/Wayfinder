"""Exercise the Home migration and read queries using disposable SQLite data."""

from pathlib import Path
import sqlite3
import unittest


DB = Path(__file__).resolve().parents[1] / "apps/wayfinder/desktop/db"
MIGRATION = (DB / "migrations/0001_home_workspaces.sql").read_text(encoding="utf-8")


def query(name):
    return (DB / "queries" / f"{name}.sql").read_text(encoding="utf-8")


class HomeDatabaseTests(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(":memory:")
        self.addCleanup(self.db.close)
        self.db.execute("PRAGMA foreign_keys = ON")
        self.db.executescript(MIGRATION)

    def test_empty_migration_and_selection(self):
        self.assertEqual(self.db.execute("PRAGMA user_version").fetchone(), (1,))
        self.assertEqual(self.db.execute(query("list_workspaces")).fetchall(), [])
        self.db.execute("INSERT INTO workspace VALUES ('a', 'Alpha', 'alpha', 'active', 0)")
        self.db.execute("UPDATE home_selection SET workspace_id = 'a'")
        self.assertEqual(self.db.execute(query("list_workspaces")).fetchall(), [("a", "Alpha", 1)])
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE workspace SET state = 'archived' WHERE id = 'a'")
        self.db.execute("UPDATE home_selection SET workspace_id = NULL")
        self.db.execute("UPDATE workspace SET state = 'archived' WHERE id = 'a'")
        self.assertEqual(self.db.execute(query("list_workspaces")).fetchall(), [])
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE home_selection SET workspace_id = 'a'")

    def test_scoped_chat_tasks_and_activity(self):
        for scope in ("a", "b"):
            self.db.execute("INSERT INTO workspace VALUES (?, ?, ?, 'active', 0)", (scope, scope, scope))
            self.db.execute("INSERT INTO task (workspace_id, id, title, state, persistence_class, created_at_ms) VALUES (?, 'task', ?, 'running', 'temporary', 0)", (scope, scope))
            self.db.execute("INSERT INTO activity_event VALUES (?, 'event', 'task', 'started', ?, 0)", (scope, scope))
        self.db.execute("INSERT INTO conversation VALUES ('a', 'chat', 'Draft', 0)")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO chat_message VALUES ('b', 'chat', 1, 'user', 'draft', 0)")
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("UPDATE task SET conversation_id = 'chat' WHERE workspace_id = 'b'")
        params = {"workspace_id": "a", "state": "running", "page_size": 10}
        self.assertEqual([row[1] for row in self.db.execute(query("home_tasks"), params)], ["a"])
        self.assertEqual([row[2] for row in self.db.execute(query("home_recent_activity"), params)], ["a"])

    def test_interrupted_migration_leaves_the_original_version(self):
        db = sqlite3.connect(":memory:")
        self.addCleanup(db.close)
        db.execute("CREATE TABLE task (existing_data TEXT)")
        with self.assertRaises(sqlite3.OperationalError):
            db.executescript(MIGRATION)
        db.rollback()
        self.assertEqual(db.execute("PRAGMA user_version").fetchone(), (0,))
        self.assertEqual(db.execute("SELECT name FROM sqlite_schema WHERE type = 'table'").fetchall(), [("task",)])


if __name__ == "__main__":
    unittest.main()
