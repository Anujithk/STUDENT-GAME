use leptos::prelude::*;
use leptos_router::components::A;
use sba_shared::StudentProfile;

#[component]
pub fn LobbyPage(current_student: RwSignal<Option<StudentProfile>>) -> impl IntoView {
    view! {
        <div class="arena-grid-bg min-h-screen px-4 py-10 sm:px-6">
            <div class="mx-auto max-w-6xl space-y-8">
                <div class="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <div class="text-xs font-bold uppercase tracking-widest text-[#00D4FF]">"Battle Ready"</div>
                        <h1 class="text-3xl font-black text-white">"Gaming Lobby"</h1>
                    </div>
                    <A href="/play" attr:class="rounded-xl bg-gradient-to-r from-[#00D4FF] to-[#00FF9D] px-6 py-3 text-sm font-black uppercase tracking-wider text-slate-950 shadow-lg shadow-[#00D4FF]/20 hover:brightness-110 transition">
                        "Deploy to 3D Arena →"
                    </A>
                </div>

                {move || match current_student.get() {
                    Some(student) => view! {
                        <div class="grid gap-6 lg:grid-cols-12">
                            <div class="lg:col-span-4 gaming-card neon-border-blue rounded-2xl p-6 space-y-5">
                                <div class="flex items-center gap-4">
                                    <div class="flex h-14 w-14 items-center justify-center rounded-2xl bg-gradient-to-br from-[#00D4FF] to-[#00FF9D] text-xl font-black text-slate-950">
                                        {student.full_name.chars().next().unwrap_or('S').to_uppercase().to_string()}
                                    </div>
                                    <div>
                                        <div class="text-lg font-extrabold text-white">{student.full_name}</div>
                                        <div class="text-xs font-semibold text-[#00D4FF]">
                                            {format!("{} • {}", student.branch_code, student.semester)}
                                        </div>
                                    </div>
                                </div>

                                <div class="grid grid-cols-3 gap-3 text-center">
                                    <div class="rounded-xl border border-white/10 bg-black/30 p-3">
                                        <div class="text-lg font-black text-[#00D4FF]">
                                            {student.current_rank.map(|r| format!("#{r}")).unwrap_or_else(|| "—".to_string())}
                                        </div>
                                        <div class="text-[10px] uppercase tracking-wider text-slate-400">"Rank"</div>
                                    </div>
                                    <div class="rounded-xl border border-white/10 bg-black/30 p-3">
                                        <div class="text-lg font-black text-[#00FF9D]">{student.total_score}</div>
                                        <div class="text-[10px] uppercase tracking-wider text-slate-400">"Score"</div>
                                    </div>
                                    <div class="rounded-xl border border-white/10 bg-black/30 p-3">
                                        <div class="text-lg font-black text-[#FF6B00]">{student.total_kills}</div>
                                        <div class="text-[10px] uppercase tracking-wider text-slate-400">"Kills"</div>
                                    </div>
                                </div>

                                <A href="/profile" attr:class="block w-full rounded-xl border border-white/15 bg-white/5 py-2.5 text-center text-xs font-bold uppercase tracking-wider text-slate-200 hover:border-[#00D4FF]/50 transition">
                                    "View Full Stats & Profile"
                                </A>
                            </div>

                            <div class="lg:col-span-8 gaming-card rounded-2xl p-6 space-y-5">
                                <div class="flex items-center justify-between border-b border-white/10 pb-4">
                                    <div>
                                        <div class="text-xs font-bold uppercase tracking-widest text-[#00FF9D]">"Available Arena"</div>
                                        <h2 class="text-xl font-extrabold text-white">"Campus Sector 01 — 3D Training Ground"</h2>
                                    </div>
                                    <span class="rounded-full border border-[#00FF9D]/30 bg-[#00FF9D]/10 px-3 py-1 text-xs font-bold text-[#00FF9D]">
                                        "READY NOW"
                                    </span>
                                </div>

                                <div class="grid gap-4 sm:grid-cols-2">
                                    <div class="rounded-xl border border-white/10 bg-black/30 p-4 space-y-2">
                                        <div class="text-xs font-bold uppercase tracking-wider text-slate-400">"Milestone 1 Playable Build"</div>
                                        <div class="text-sm font-bold text-white">"Bevy 3D Third-Person Arena"</div>
                                        <p class="text-xs text-slate-400">
                                            "Explore the town, warehouse, elevated hills, tactical cover, over-the-shoulder aim camera, and mobile touch HUD."
                                        </p>
                                        <A href="/play" attr:class="mt-2 inline-block rounded-lg bg-[#00D4FF] px-4 py-2 text-xs font-extrabold uppercase tracking-wider text-slate-950">
                                            "Enter 3D Arena"
                                        </A>
                                    </div>

                                    <div class="rounded-xl border border-dashed border-white/15 bg-black/20 p-4 space-y-2">
                                        <div class="text-xs font-bold uppercase tracking-wider text-[#FF6B00]">"Coming in Phase 4–5"</div>
                                        <div class="text-sm font-bold text-white">"20-Player Multiplayer Rooms"</div>
                                        <p class="text-xs text-slate-400">
                                            "Real-time WebSocket 20Hz authoritative combat, room codes, 30-second match countdowns, and live Redis leaderboards."
                                        </p>
                                        <div class="text-xs font-mono text-slate-500">"Target Capacity: 0 / 20 players"</div>
                                    </div>
                                </div>
                            </div>
                        </div>
                    }.into_any(),
                    None => view! {
                        <div class="gaming-card neon-border-blue rounded-2xl p-8 text-center space-y-4">
                            <h2 class="text-2xl font-extrabold text-white">"Register or Access Your Student Profile"</h2>
                            <p class="mx-auto max-w-md text-sm text-slate-400">
                                "Sign in with your Name, 10-digit Mobile Number, Semester, and Branch to unlock your lobby card — or jump directly into the 3D Arena preview."
                            </p>
                            <div class="flex flex-wrap justify-center gap-3 pt-2">
                                <A href="/register" attr:class="rounded-xl bg-gradient-to-r from-[#00D4FF] to-[#00FF9D] px-6 py-3 text-xs font-black uppercase tracking-wider text-slate-950">
                                    "Student Check-In"
                                </A>
                                <A href="/play" attr:class="rounded-xl border border-white/15 bg-white/5 px-6 py-3 text-xs font-bold uppercase tracking-wider text-white">
                                    "Preview 3D Arena"
                                </A>
                            </div>
                        </div>
                    }.into_any(),
                }}
            </div>
        </div>
    }
}
