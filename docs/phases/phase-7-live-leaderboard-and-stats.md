# Phase 7: Live Redis Leaderboard & Student Statistics

**Status:** Pending

## Planned Objectives
- Add Redis caching for real-time match leaderboards, global rankings, and session/match-state acceleration.
- Expand student statistics, match history, branch-wise & semester-wise leaderboards, and achievement badges.

## Planned Scope
1. **Redis Integration (`crates/server/src/cache.rs`)**:
   - Sorted sets (`ZSET`) for live match standings and global/branch/semester rankings.
   - Match state caching and session lookup acceleration.
2. **Leaderboard APIs**:
   - `GET /api/leaderboard/global`
   - `GET /api/leaderboard/match/:id`
   - `GET /api/leaderboard/branch/:id`
   - `GET /api/leaderboard/semester/:id`
3. **Leptos Leaderboard & Profile Enhancements**:
   - Live `/leaderboard` page with top-3 podium highlights, branch/semester filters, rank delta animations, and zero public phone exposure.
   - Achievement badges (`achievements`, `player_achievements`), match history table, and personal-best breakdown on `/profile`.
