ALTER TABLE stock_movements ALTER COLUMN created_at SET DEFAULT clock_timestamp();
ALTER TABLE manual_rates ALTER COLUMN created_at SET DEFAULT clock_timestamp();
ALTER TABLE business_events ALTER COLUMN created_at SET DEFAULT clock_timestamp();

ALTER TABLE rate_sync_status
    ADD COLUMN announced_rate_id UUID
        CONSTRAINT rate_sync_status_announced_fkey REFERENCES exchange_rates (id) ON DELETE SET NULL;

UPDATE rate_sync_status
SET announced_rate_id = (SELECT id FROM exchange_rates ORDER BY created_at DESC, id DESC LIMIT 1);
