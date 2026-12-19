-- Row-level security for the public side of invitations. Same form as ../enable.sql; applied with
-- it at cut-over. Each statement can be run twice: the policy is dropped before it is made.
--
-- bulk.sql isolates `workspace_invitation` by workspace. The two public routes
-- (`GET /v1/invitations/{token}` and `POST /v1/invitations/{token}/accept`) have no workspace
-- until they have read the invitation the token names, so they could not see it. They set
-- `app.invitation_token_hash` to the SHA-256 of the token they were given for the transaction, and
-- this second (permissive) policy lets exactly the row with that hash be seen and used up. The
-- token is unguessable and only its hash is stored, so presenting it is the authority; a request
-- that sets nothing sees nothing.
--
-- `workspace` and `workspace_member` are not isolated, on purpose: the session lookup reads a
-- person's memberships before any workspace is known, and a person sets an institution up before
-- they belong to one (see staff.sql).

ALTER TABLE "public"."workspace_invitation" ENABLE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "invitation_token" ON "public"."workspace_invitation";
CREATE POLICY "invitation_token" ON "public"."workspace_invitation"
    USING ("token_hash" = current_setting('app.invitation_token_hash', true))
    WITH CHECK ("token_hash" = current_setting('app.invitation_token_hash', true));
