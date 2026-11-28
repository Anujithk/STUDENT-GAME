use leptos::prelude::*;
use leptos_router::components::A;
use sba_shared::{LeaderboardEntry, StudentProfile};

use crate::api::{fetch_health, fetch_leaderboard_preview};

#[component]
pub fn HomePage(current_student: RwSignal<Option<StudentProfile>>) -> impl IntoView {
    let leaderboard = RwSignal::new(Vec::<LeaderboardEntry>::new());
    let loading_lb = RwSignal::new(true);
    let db_status = RwSignal::new("checking...".to_string());

    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            if let Ok(h) = fetch_health().await {
                db_status.set(format!("API {} • DB {}", h.status, h.database));
            } else {
                db_status.set("API offline".to_string());
            }
            if let Ok(entries) = fetch_leaderboard_preview(5).await {
                leaderboard.set(entries);
            }
            loading_lb.set(false);
        });
    });

    view! {
        <div class="arena-grid-bg min-h-screen">
            // Hero Section
            <section class="mx-auto max-w-7xl px-4 pb-16 pt-12 sm:px-6 lg:pt-20">
                <div class="grid items-center gap-10 lg:grid-cols-12">
                    <div class="lg:col-span-7 space-y-6">
                        <div class="inline-flex items-center gap-2 rounded-full border border-[#00D4FF]/30 bg-[#00D4FF]/10 px-4 py-1.5 text-xs font-bold uppercase tracking-widest text-[#00D4FF]">
                            <span class="h-2 w-2 animate-pulse rounded-full bg-[#00FF9D]"></span>
                            {move || format!("Rust + WASM + Bevy 3D • {}", db_status.get())}
                        </div>

                        <h1 class="text-4xl font-black tracking-tight text-white sm:text-6xl leading-[1.06]">
                            "DROP INTO THE "
                            <span class="bg-gradient-to-r from-[#00D4FF] via-[#00FF9D] to-[#FF6B00] bg-clip-text text-transparent">
                                "CAMPUS BATTLE ARENA"
                            </span>
                        </h1>

                        <p class="max-w-2xl text-base leading-relaxed text-slate-300 sm:text-lg">
                            "Compete against classmates across every semester and engineering branch in a real-time browser-based 3D third-person arena shooter. Zero email logins, zero installs — register with your student details and deploy straight from desktop or mobile."
                        </p>

                        <div class="flex flex-wrap items-center gap-4 pt-2">
                            {move || if current_student.get().is_some() {
                                view! {
                                    <a href="/play" rel="external" class="inline-flex items-center gap-2 rounded-xl bg-gradient-to-r from-[#00D4FF] to-[#00FF9D] px-7 py-3.5 text-sm font-black uppercase tracking-wider text-slate-950 shadow-xl shadow-[#00D4FF]/25 hover:brightness-110 transition">
                                        "Launch 3D Arena"
                                    </a>
                                }.into_any()
                            } else {
                                view! {
                                    <A href="/register" attr:class="inline-flex items-center gap-2 rounded-xl bg-gradient-to-r from-[#00D4FF] to-[#00FF9D] px-7 py-3.5 text-sm font-black uppercase tracking-wider text-slate-950 shadow-xl shadow-[#00D4FF]/25 hover:brightness-110 transition">
                                        "Play Now"
                                    </A>
                                }.into_any()
                            }}
                            <A href="/lobby" attr:class="inline-flex items-center gap-2 rounded-xl border border-white/15 bg-white/5 px-6 py-3.5 text-sm font-bold uppercase tracking-wider text-white hover:border-[#00D4FF]/50 hover:bg-white/10 transition">
                                "Explore Lobby"
                            </A>
                            <a href="/play" rel="external" class="inline-flex items-center gap-2 rounded-xl border border-[#FF6B00]/40 bg-[#FF6B00]/10 px-5 py-3.5 text-sm font-bold uppercase tracking-wider text-[#FF6B00] hover:bg-[#FF6B00]/20 transition">
                                "3D Arena Demo"
                            </a>
                        </div>

                        <div class="grid grid-cols-3 gap-4 pt-4 sm:max-w-lg">
                            <StatBadge value="20" label="Max Players / Match" accent="text-[#00D4FF]" />
                            <StatBadge value="60 FPS" label="WebGL2 / Bevy PBR" accent="text-[#00FF9D]" />
                            <StatBadge value="0" label="Emails or Passwords" accent="text-[#FF6B00]" />
                        </div>
                    </div>

                    <div class="lg:col-span-5">
                        <div class="gaming-card neon-border-blue rounded-2xl p-6 space-y-5">
                            <div class="flex items-center justify-between border-b border-white/10 pb-4">
                                <div>
                                    <div class="text-xs font-bold uppercase tracking-widest text-[#00D4FF]">"Arena Preview"</div>
                                    <div class="text-lg font-extrabold text-white">"Campus Sector 01"</div>
                                </div>
                                <span class="rounded-full bg-[#00FF9D]/15 px-3 py-1 text-xs font-bold text-[#00FF9D]">
                                    "MILESTONE 1 LIVE"
                                </span>
                            </div>

                            <div class="space-y-3 text-sm text-slate-300">
                                <FeatureLine title="3D Battlefield" desc="Town buildings, warehouse, elevated hills, tactical cover & spawn pads" />
                                <FeatureLine title="Over-the-Shoulder Camera" desc="Smooth third-person orbit, aim zoom, wall collision & sensitivity" />
                                <FeatureLine title="Desktop + Mobile Ready" desc="WASD + Mouse pointer lock on desktop, dual touch HUD on mobile" />
                                <FeatureLine title="Pure Rust Architecture" desc="Axum + SQLx + PostgreSQL backend with Leptos & Bevy WASM" />
                            </div>

                            <div class="rounded-xl border border-white/10 bg-black/30 p-4 text-xs text-slate-400">
                                <span class="font-bold text-white">"Controls: "</span>
                                "WASD Move • Shift Sprint • Space Jump • Right-Click Aim • Mouse Orbit • Esc Release Cursor"
                            </div>
                        </div>
                    </div>
                </div>
            </section>

            // How To Play + Live Leaderboard Preview
            <section class="mx-auto max-w-7xl px-4 pb-16 sm:px-6">
                <div class="grid gap-8 lg:grid-cols-12">
                    <div class="lg:col-span-5 gaming-card rounded-2xl p-6 space-y-5">
                        <h2 class="text-xl font-extrabold tracking-wide text-white">
                            "HOW TO PLAY"
                        </h2>
                        <div class="space-y-4">
                            <StepCard num="01" title="Student Check-In" body="Enter your Full Name, 10-digit Indian mobile number, Semester (S1–S8), and Branch." />
                            <StepCard num="02" title="Enter Gaming Lobby" body="Inspect your ranking, select graphics preset (Low/Medium/High), and prepare for deployment." />
                            <StepCard num="03" title="Battle in 3D" body="Navigate the 3D campus arena using third-person movement, sprint, jump, and tactical cover." />
                        </div>
                    </div>

                    <div class="lg:col-span-7 gaming-card neon-border-green rounded-2xl p-6 space-y-4">
                        <div class="flex items-center justify-between">
                            <div>
                                <div class="text-xs font-bold uppercase tracking-widest text-[#00FF9D]">"Standings"</div>
                                <h2 class="text-xl font-extrabold text-white">"Top Campus Competitors"</h2>
                            </div>
                            <A href="/register" attr:class="text-xs font-bold uppercase tracking-wider text-[#00D4FF] hover:underline">
                                "Join Rankings →"
                            </A>
                        </div>

                        <Show
                            when=move || !loading_lb.get()
                            fallback=|| view! { <p class="py-8 text-center text-sm text-slate-400">"Loading campus leaderboard..."</p> }
                        >
                            <Show
                                when=move || !leaderboard.get().is_empty()
                                fallback=|| view! {
                                    <div class="rounded-xl border border-dashed border-white/15 bg-black/20 p-8 text-center text-sm text-slate-400">
                                        "No students registered yet. Be the first competitor on the board!"
                                    </div>
                                }
                            >
                                <div class="overflow-x-auto">
                                    <table class="w-full text-left text-sm">
                                        <thead class="border-b border-white/10 text-xs uppercase tracking-wider text-slate-400">
                                            <tr>
                                                <th class="py-2.5 pr-3">"Rank"</th>
                                                <th class="py-2.5 pr-3">"Student"</th>
                                                <th class="py-2.5 pr-3">"Branch"</th>
                                                <th class="py-2.5 pr-3">"Sem"</th>
                                                <th class="py-2.5 text-right">"Score"</th>
                                            </tr>
                                        </thead>
                                        <tbody class="divide-y divide-white/5">
                                            {move || leaderboard.get().into_iter().map(|entry| {
                                                view! {
                                                    <tr class="hover:bg-white/5">
                                                        <td class="py-3 pr-3 font-black text-[#00D4FF]">{format!("#{}", entry.rank)}</td>
                                                        <td class="py-3 pr-3 font-semibold text-white">{entry.full_name}</td>
                                                        <td class="py-3 pr-3 text-slate-300">{entry.branch_code}</td>
                                                        <td class="py-3 pr-3 text-slate-400">{entry.semester}</td>
                                                        <td class="py-3 text-right font-mono font-bold text-[#00FF9D]">{entry.score}</td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </div>
                            </Show>
                        </Show>
                    </div>
                </div>
            </section>

            // Upcoming Competitions & Recent Winners Preview
            <section class="mx-auto max-w-7xl px-4 pb-20 sm:px-6">
                <div class="grid gap-6 md:grid-cols-2">
                    <div class="gaming-card rounded-2xl p-6 space-y-3">
                        <div class="text-xs font-bold uppercase tracking-widest text-[#FF6B00]">"Upcoming Competitions"</div>
                        <h3 class="text-lg font-extrabold text-white">"Inter-Branch Solo Showdown"</h3>
                        <p class="text-sm text-slate-400">
                            "20-player rooms • 10-minute match timer • Server-authoritative scoring & branch-wise rankings launching in Phase 5–8."
                        </p>
                    </div>
                    <div class="gaming-card rounded-2xl p-6 space-y-3">
                        <div class="text-xs font-bold uppercase tracking-widest text-[#00D4FF]">"Platform Highlights"</div>
                        <h3 class="text-lg font-extrabold text-white">"Built 100% in Rust"</h3>
                        <p class="text-sm text-slate-400">
                            "Shared Rust validation, Axum REST APIs, PostgreSQL migrations, Leptos WASM UI, and Bevy 3D WebGL2 engine."
                        </p>
                    </div>
                </div>
            </section>
        </div>
    }
}

#[component]
fn StatBadge(value: &'static str, label: &'static str, accent: &'static str) -> impl IntoView {
    view! {
        <div class="rounded-xl border border-white/10 bg-[#0D131F]/80 p-3.5">
            <div class=format!("text-2xl font-black {accent}")>{value}</div>
            <div class="text-[11px] font-medium text-slate-400">{label}</div>
        </div>
    }
}

#[component]
fn FeatureLine(title: &'static str, desc: &'static str) -> impl IntoView {
    view! {
        <div class="flex items-start gap-3">
            <span class="mt-1.5 h-2 w-2 shrink-0 rounded-full bg-[#00D4FF]"></span>
            <div>
                <div class="font-bold text-white">{title}</div>
                <div class="text-xs text-slate-400">{desc}</div>
            </div>
        </div>
    }
}

#[component]
fn StepCard(num: &'static str, title: &'static str, body: &'static str) -> impl IntoView {
    view! {
        <div class="flex gap-4 rounded-xl border border-white/10 bg-black/25 p-4">
            <div class="text-lg font-black text-[#00D4FF]">{num}</div>
            <div>
                <div class="text-sm font-bold text-white">{title}</div>
                <div class="mt-1 text-xs leading-relaxed text-slate-400">{body}</div>
            </div>
        </div>
    }
}
