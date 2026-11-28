# Phase 9: Production Deployment, HTTPS/WSS & Load Testing

**Status:** Pending

## Planned Objectives
- Package the platform for Ubuntu VPS production deployment behind Docker, Docker Compose, Nginx, and Cloudflare with TLS (`HTTPS` / `WSS`), and verify 60 FPS client + 20-player load targets.

## Planned Scope
1. **Containerization & Reverse Proxy**:
   - Multi-stage `Dockerfile` building `sba-server`, `sba-web` (Trunk release), and `sba-game` (Bevy WASM `--release` + `wasm-opt`).
   - `docker-compose.yml` orchestrating `sba-server`, `postgres`, `redis`, and `nginx`.
   - `nginx.conf` configured for HTTP/2, static WASM asset caching (`application/wasm`, Brotli/gzip), WebSocket upgrade headers (`/ws/game/`), and `WSS`/`HTTPS` termination with Cloudflare origin rules.
2. **Performance Profiling & Asset Optimization**:
   - Measure real frame times on desktop & mobile browsers across `Low` / `Medium` / `High` graphics modes.
   - Add compressed GLB/GLTF models & LODs, draw-call batching, and binary WebSocket message framing (`bincode`/`postcard`) where beneficial.
3. **Production Load & Chaos Verification**:
   - Multi-room 20-client WebSocket stress tests measuring server tick jitter at 20 Hz, packet loss/reconnection recovery, and PostgreSQL/Redis connection pool saturation.
