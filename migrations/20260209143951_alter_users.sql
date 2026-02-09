-- Add migration script here
-- Make 'role' column nullable
ALTER TABLE users
ALTER COLUMN role DROP NOT NULL;

-- Make 'verified' column nullable
ALTER TABLE users
ALTER COLUMN verified DROP NOT NULL;

-- Make 'created_at' column nullable
ALTER TABLE users
ALTER COLUMN created_at DROP NOT NULL;

-- Make 'updated_at' column nullable
ALTER TABLE users
ALTER COLUMN updated_at DROP NOT NULL;