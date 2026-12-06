SELECT task.id, task.title, task.state, task.stage, task.created_at_ms, task.finished_at_ms
FROM task
JOIN workspace ON workspace.id = task.workspace_id AND workspace.state = 'active'
WHERE task.workspace_id = :workspace_id AND task.state = :state
ORDER BY task.created_at_ms DESC, task.id
LIMIT :page_size;
