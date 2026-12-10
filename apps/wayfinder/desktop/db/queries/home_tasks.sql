SELECT task.id, task.title, task.state, task.stage, task.created_at_ms, task.finished_at_ms,
       strftime('%Y-%m-%d %H:%M', coalesce(task.finished_at_ms, task.created_at_ms) / 1000, 'unixepoch', 'localtime'),
       task.conversation_id
FROM task
JOIN workspace ON workspace.id = task.workspace_id AND workspace.state = 'active'
WHERE task.workspace_id = :workspace_id AND task.state = :state
ORDER BY coalesce(task.finished_at_ms, task.created_at_ms) DESC, task.id
LIMIT :page_size;
