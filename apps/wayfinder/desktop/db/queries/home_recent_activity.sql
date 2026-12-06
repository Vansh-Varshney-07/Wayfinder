SELECT activity_event.id, activity_event.kind, activity_event.redacted_summary, activity_event.recorded_at_ms
FROM activity_event
JOIN workspace ON workspace.id = activity_event.workspace_id AND workspace.state = 'active'
WHERE activity_event.workspace_id = :workspace_id
ORDER BY activity_event.recorded_at_ms DESC, activity_event.id
LIMIT :page_size;
