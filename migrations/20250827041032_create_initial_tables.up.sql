-- Add up migration script here
CREATE TABLE IF NOT EXISTS socket_accept_log (
    id UUID PRIMARY KEY,
    ip inet NOT NULL,
    msg varchar(2048),
    reply varchar(2048),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    created_by VARCHAR(100) NOT NULL DEFAULT 'system',
    updated_at TIMESTAMP WITH TIME ZONE,
    updated_by VARCHAR(100),
    active boolean NOT NULL DEFAULT TRUE
);
CREATE index if not exists idx_socket_accept_log_created_at on socket_accept_log (created_at);