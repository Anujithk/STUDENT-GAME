# Phase 8: Tournaments, Reports & Anti-Cheat Console

**Status:** Pending

## Planned Objectives
- Implement end-to-end college tournament management, CSV import/export reporting, live admin match monitoring, and anti-cheat inspection tools.

## Planned Scope
1. **Database Tables**:
   - `tournaments`, `tournament_players`, `teams`, and tournament match links.
2. **Tournament Management**:
   - Create tournaments with dates, mode, participant rosters, team creation, match tracking, and tournament standings calculation.
   - Public `/tournaments` page in Leptos + Admin tournament controls.
3. **Admin Operations & Reporting**:
   - Live match monitoring panel (active player count, status, score, eliminations, match timer).
   - Scoring configuration editor.
   - Student CSV bulk import (`POST /api/admin/students/import`) and CSV exports (`GET /api/admin/reports`) for students, matches, tournaments, and leaderboards.
   - Suspicious activity review queue (`suspicious_events`) with manual admin review workflow (never auto-banning).
