SELECT
    id,
    iid,
    research_activity_iid,
    rad_json,
    reason,
    created_at
FROM research_activity_revisions
WHERE iid = ?
LIMIT 2
