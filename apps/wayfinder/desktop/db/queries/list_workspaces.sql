SELECT workspace.id, workspace.name, coalesce(home_selection.workspace_id = workspace.id, 0) AS selected
FROM workspace
LEFT JOIN home_selection ON home_selection.singleton = 1
WHERE workspace.state = 'active'
ORDER BY workspace.name_key, workspace.id;
