# Phase 6: Match System, Countdown & Transactional Scoring

**Status:** Pending

## Planned Objectives
- Persist completed match outcomes, eliminations, and itemized score events transactionally in PostgreSQL.
- Implement full scoring configuration (admin-editable weights) and deterministic final rankings.

## Planned Scope
1. **Database Tables (Migration 3)**:
   - `matches`, `match_players`, `eliminations`, `score_events`, and `scoring_configs`.
   - Unique event IDs on `score_events` to guarantee idempotency and prevent duplicate point awards.
2. **Rust Scoring Engine (`crates/server/src/scoring.rs`)**:
   - Default scoring weights: Elimination (`100`), Headshot (`+50`), Assist (`25`), Survival (`10/min`), Match Winner (`+200`).
   - Deterministic tie-breaking (`score DESC, kills DESC, deaths ASC, survival_secs DESC`).
3. **Match Lifecycle Finalization**:
   - Transactional SQLx write on `IN_PROGRESS -> FINISHED`: inserts `matches`, `match_players`, `eliminations`, `score_events`, updates cumulative `students` totals (`total_score`, `total_matches`, `total_kills`, `total_deaths`, `total_assists`, `total_wins`, `highest_score`), and publishes final `game:results`.
4. **Game Modes & Results Page**:
   - Prioritize `Solo Battle Royale` (no respawn) and `Free For All` (configurable respawn), plus optional `Team Deathmatch` & shrinking-zone `Survival Challenge`.
   - Dedicated Leptos match results page (`GET /api/matches/:id/results`) and `GET /api/matches` history.
