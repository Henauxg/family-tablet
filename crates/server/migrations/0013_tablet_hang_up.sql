-- Whether the tablet can end a call that the family answered.
ALTER TABLE settings
ADD COLUMN tablet_hang_up INTEGER NOT NULL DEFAULT 0 CHECK (tablet_hang_up IN (0, 1));
