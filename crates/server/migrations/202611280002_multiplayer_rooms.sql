CREATE TABLE IF NOT EXISTS game_rooms (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    room_code VARCHAR(12) NOT NULL UNIQUE,
    name VARCHAR(80) NOT NULL,
    game_mode VARCHAR(32) NOT NULL DEFAULT 'FREE_FOR_ALL',
    max_players INT NOT NULL DEFAULT 20 CHECK (max_players BETWEEN 2 AND 20),
    min_players INT NOT NULL DEFAULT 2 CHECK (min_players BETWEEN 1 AND 20),
    match_duration_secs INT NOT NULL DEFAULT 600,
    status VARCHAR(24) NOT NULL DEFAULT 'WAITING',
    host_student_id UUID REFERENCES students(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    started_at TIMESTAMPTZ,
    finished_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_game_rooms_status ON game_rooms(status, created_at DESC);

CREATE TABLE IF NOT EXISTS suspicious_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    student_id UUID REFERENCES students(id) ON DELETE CASCADE,
    room_id UUID REFERENCES game_rooms(id) ON DELETE SET NULL,
    event_type VARCHAR(64) NOT NULL,
    severity VARCHAR(16) NOT NULL DEFAULT 'LOW',
    details JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_suspicious_events_student ON suspicious_events(student_id, created_at DESC);
