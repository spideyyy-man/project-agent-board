-- One-time transformation of the legacy Project Agent Board database
-- into the Personal Work Command Center schema.
-- Run once with psql against the existing database, BEFORE starting the new backend.

SET client_encoding TO 'UTF8';

BEGIN;

ALTER TABLE projects ADD COLUMN IF NOT EXISTS icon VARCHAR(16) NOT NULL DEFAULT '▦';
ALTER TABLE projects ADD COLUMN IF NOT EXISTS category VARCHAR(60) NOT NULL DEFAULT '';
ALTER TABLE projects ADD COLUMN IF NOT EXISTS directory TEXT;
ALTER TABLE projects ADD COLUMN IF NOT EXISTS notes TEXT NOT NULL DEFAULT '';
ALTER TABLE projects ADD COLUMN IF NOT EXISTS "lastWorkedAt" TIMESTAMPTZ;

UPDATE projects
SET directory = "workingDirectory"
WHERE directory IS NULL AND "workingDirectory" IS NOT NULL;

DO $$
BEGIN
  CREATE TYPE enum_projects_status_new AS ENUM ('planned', 'active', 'paused', 'completed', 'archived');
EXCEPTION
  WHEN duplicate_object THEN NULL;
END $$;

ALTER TABLE projects ALTER COLUMN status DROP DEFAULT;
ALTER TABLE projects ALTER COLUMN status TYPE enum_projects_status_new USING (
  CASE status::text
    WHEN 'draft' THEN 'planned'
    WHEN 'on_hold' THEN 'paused'
    WHEN 'active' THEN 'active'
    WHEN 'completed' THEN 'completed'
    WHEN 'archived' THEN 'archived'
    ELSE 'planned'
  END
)::enum_projects_status_new;
ALTER TABLE projects ALTER COLUMN status SET DEFAULT 'planned'::enum_projects_status_new;

DROP TYPE IF EXISTS enum_projects_status;
ALTER TYPE enum_projects_status_new RENAME TO enum_projects_status;

ALTER TABLE projects DROP COLUMN IF EXISTS priority CASCADE;
ALTER TABLE projects DROP COLUMN IF EXISTS "repositoryUrl" CASCADE;
ALTER TABLE projects DROP COLUMN IF EXISTS "workingDirectory" CASCADE;
ALTER TABLE projects DROP COLUMN IF EXISTS "ownerId" CASCADE;
ALTER TABLE projects DROP COLUMN IF EXISTS "departmentId" CASCADE;

DROP TYPE IF EXISTS enum_projects_priority;

COMMIT;
