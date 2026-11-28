DROP TABLE outbox;
DROP INDEX memberships_one_owner_idx;
DROP INDEX invites_one_pending_idx;
CREATE UNIQUE INDEX invites_one_pending_idx ON invites (list_id, user_id);
ALTER TABLE memberships DROP CONSTRAINT memberships_pkey;
