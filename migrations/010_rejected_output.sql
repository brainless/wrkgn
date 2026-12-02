-- Private snippet (bounded to about 4000 characters in Rust) of the last model
-- response that failed local validation or Rig deserialization after
-- corrections. Never exported.
ALTER TABLE processing_failures ADD COLUMN rejected_output TEXT;
