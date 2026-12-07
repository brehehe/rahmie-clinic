\set ON_ERROR_STOP on
BEGIN READ ONLY;
SET LOCAL statement_timeout = '5s';

SELECT current_database() AS database, now() AS observed_at,
       numbackends, deadlocks, temp_files, temp_bytes, blk_read_time, blk_write_time, stats_reset
FROM pg_stat_database
WHERE datname = current_database();

SELECT state, wait_event_type, wait_event, count(*) AS connections,
       round(max(extract(epoch FROM (now() - xact_start)))::numeric, 2) AS oldest_transaction_seconds
FROM pg_stat_activity
WHERE datname = current_database() AND pid <> pg_backend_pid()
GROUP BY state, wait_event_type, wait_event
ORDER BY connections DESC;

SELECT relname, n_live_tup, n_dead_tup, seq_scan, idx_scan,
       pg_total_relation_size(relid) AS relation_bytes, last_autovacuum, last_autoanalyze
FROM pg_stat_user_tables
ORDER BY relation_bytes DESC
LIMIT 20;

SELECT wal_records, wal_bytes, stats_reset FROM pg_stat_wal;

SELECT to_regclass('public.jobs') IS NOT NULL AS has_jobs,
       to_regclass('public.failed_jobs') IS NOT NULL AS has_failed_jobs,
       to_regclass('pg_stat_statements') IS NOT NULL
           AND 'pg_stat_statements' = ANY(regexp_split_to_array(current_setting('shared_preload_libraries'), '\s*,\s*'))
           AS has_query_stats
\gset

\if :has_jobs
SELECT queue, count(*) FILTER (WHERE reserved_at IS NULL AND available_at <= now()) AS ready,
       count(*) FILTER (WHERE reserved_at IS NULL AND available_at > now()) AS scheduled,
       count(*) FILTER (WHERE reserved_at IS NOT NULL) AS reserved,
       round(max(extract(epoch FROM (now() - available_at)))
             FILTER (WHERE reserved_at IS NULL AND available_at <= now())::numeric, 2) AS oldest_ready_seconds
FROM public.jobs
GROUP BY queue
ORDER BY ready DESC;
\endif

\if :has_failed_jobs
SELECT queue, count(*) AS failed_last_hour
FROM public.failed_jobs
WHERE failed_at >= now() - interval '1 hour'
GROUP BY queue
ORDER BY failed_last_hour DESC;
\endif

\if :has_query_stats
SELECT queryid, calls, round(total_exec_time::numeric, 2) AS total_ms,
       round(mean_exec_time::numeric, 2) AS mean_ms,
       rows, shared_blks_read, temp_blks_read, temp_blks_written
FROM pg_stat_statements
WHERE dbid = (SELECT oid FROM pg_database WHERE datname = current_database())
ORDER BY total_exec_time DESC
LIMIT 20;
\endif

ROLLBACK;
