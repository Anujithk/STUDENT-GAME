use leptos::prelude::*;
use leptos_router::components::A;
use sba_shared::{
    CreateRoomRequest, GameMode, MatchState, RoomDetailResponse, RoomSummary, StudentProfile,
};

use crate::api::{
    create_room, get_room, join_room, join_room_by_code, leave_room, list_rooms, start_room,
};

#[component]
pub fn LobbyPage(current_student: RwSignal<Option<StudentProfile>>) -> impl IntoView {
    let rooms = RwSignal::new(Vec::<RoomSummary>::new());
    let active_room = RwSignal::new(Option::<RoomDetailResponse>::None);
    let loading = RwSignal::new(true);
    let error_msg = RwSignal::new(Option::<String>::None);
    let status_msg = RwSignal::new(Option::<String>::None);

    // Create Room fields
    let room_name = RwSignal::new("Campus Sector 01 Showdown".to_string());
    let game_mode = RwSignal::new("FREE_FOR_ALL".to_string());
    let max_players = RwSignal::new("20".to_string());
    let duration_mins = RwSignal::new("10".to_string());
    let join_code = RwSignal::new(String::new());
    let creating = RwSignal::new(false);

    let refresh_rooms = move || {
        let current_active_id = active_room.get_untracked().map(|d| d.room.id);
        leptos::task::spawn_local(async move {
            if let Ok(list) = list_rooms().await {
                rooms.set(list);
            }
            if let Some(rid) = current_active_id {
                if let Ok(detail) = get_room(rid).await {
                    active_room.set(Some(detail));
                }
            }
            loading.set(false);
        });
    };

    Effect::new(move |_| {
        refresh_rooms();
    });

    let on_create_room = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error_msg.set(None);
        status_msg.set(None);
        creating.set(true);

        let mode = match game_mode.get_untracked().as_str() {
            "SOLO_BATTLE_ROYALE" => GameMode::SoloBattleRoyale,
            "TEAM_DEATHMATCH" => GameMode::TeamDeathmatch,
            "SURVIVAL_CHALLENGE" => GameMode::SurvivalChallenge,
            _ => GameMode::FreeForAll,
        };
        let max_p = max_players.get_untracked().parse::<u8>().unwrap_or(20);
        let dur_m = duration_mins.get_untracked().parse::<u32>().unwrap_or(10);

        let req = CreateRoomRequest {
            name: room_name.get_untracked(),
            game_mode: mode,
            max_players: Some(max_p),
            min_players: Some(2),
            match_duration_mins: Some(dur_m),
        };

        leptos::task::spawn_local(async move {
            match create_room(req).await {
                Ok(created) => {
                    status_msg.set(Some(format!(
                        "Created room '{}' (Code: {})",
                        created.name, created.room_code
                    )));
                    if let Ok(detail) = get_room(created.id).await {
                        active_room.set(Some(detail));
                    }
                    if let Ok(list) = list_rooms().await {
                        rooms.set(list);
                    }
                }
                Err(err) => error_msg.set(Some(err)),
            }
            creating.set(false);
        });
    };

    let on_join_code = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error_msg.set(None);
        status_msg.set(None);
        let code = join_code.get_untracked();
        if code.trim().is_empty() {
            return;
        }
        leptos::task::spawn_local(async move {
            match join_room_by_code(code).await {
                Ok(detail) => {
                    status_msg.set(Some(format!("Joined room {}", detail.room.name)));
                    active_room.set(Some(detail));
                    join_code.set(String::new());
                    if let Ok(list) = list_rooms().await {
                        rooms.set(list);
                    }
                }
                Err(err) => error_msg.set(Some(err)),
            }
        });
    };

    view! {
        <div class="arena-grid-bg min-h-screen px-4 py-10 sm:px-6">
            <div class="mx-auto max-w-7xl space-y-6">
                <div class="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <div class="text-xs font-bold uppercase tracking-widest text-[#00D4FF]">"20-Player Multiplayer"</div>
                        <h1 class="text-3xl font-black text-white">"Gaming Lobby & Match Rooms"</h1>
                    </div>
                    <div class="flex flex-wrap items-center gap-3">
                        <button
                            type="button"
                            class="rounded-xl border border-white/15 bg-white/5 px-4 py-2.5 text-xs font-bold uppercase tracking-wider text-slate-200 hover:border-[#00D4FF]/50"
                            on:click=move |_| refresh_rooms()
                        >
                            "Refresh Rooms"
                        </button>
                        <a
                            href="/play"
                            rel="external"
                            class="rounded-xl border border-[#00FF9D]/40 bg-[#00FF9D]/10 px-5 py-2.5 text-xs font-extrabold uppercase tracking-wider text-[#00FF9D] hover:bg-[#00FF9D]/20 transition"
                        >
                            "Solo Bot Practice"
                        </a>
                    </div>
                </div>

                <Show when=move || error_msg.get().is_some()>
                    <div class="rounded-xl border border-red-500/40 bg-red-500/10 px-4 py-3 text-sm text-red-200">
                        {move || error_msg.get().unwrap_or_default()}
                    </div>
                </Show>

                <Show when=move || status_msg.get().is_some()>
                    <div class="rounded-xl border border-[#00FF9D]/40 bg-[#00FF9D]/10 px-4 py-3 text-sm text-[#00FF9D]">
                        {move || status_msg.get().unwrap_or_default()}
                    </div>
                </Show>

                {move || match current_student.get() {
                    Some(student) => {
                        let student_id = student.id;
                        view! {
                            <div class="grid gap-6 lg:grid-cols-12">
                                // Left Sidebar: Player Card + Join Code + Create Room
                                <div class="lg:col-span-4 space-y-6">
                                    <div class="gaming-card neon-border-blue rounded-2xl p-6 space-y-5">
                                        <div class="flex items-center gap-4">
                                            <div class="flex h-14 w-14 items-center justify-center rounded-2xl bg-gradient-to-br from-[#00D4FF] to-[#00FF9D] text-xl font-black text-slate-950">
                                                {student.full_name.chars().next().unwrap_or('S').to_uppercase().to_string()}
                                            </div>
                                            <div>
                                                <div class="text-lg font-extrabold text-white">{student.full_name.clone()}</div>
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
                                    </div>

                                    // Enter Room Code
                                    <div class="gaming-card rounded-2xl p-5 space-y-3">
                                        <h2 class="text-sm font-extrabold uppercase tracking-wider text-white">"Enter Room Code"</h2>
                                        <form on:submit=on_join_code class="flex gap-2">
                                            <input
                                                type="text"
                                                required
                                                maxlength="10"
                                                placeholder="e.g. SBA4X9"
                                                class="flex-1 rounded-xl border border-white/15 bg-[#080C14] px-3 py-2 font-mono text-sm uppercase text-white focus:border-[#00D4FF] focus:outline-none"
                                                prop:value=move || join_code.get()
                                                on:input=move |ev| join_code.set(event_target_value(&ev))
                                            />
                                            <button
                                                type="submit"
                                                class="rounded-xl bg-[#00D4FF] px-4 py-2 text-xs font-black uppercase text-slate-950 hover:brightness-110"
                                            >
                                                "Join"
                                            </button>
                                        </form>
                                    </div>

                                    // Create Room Form
                                    <div class="gaming-card rounded-2xl p-5 space-y-4">
                                        <h2 class="text-sm font-extrabold uppercase tracking-wider text-[#00FF9D]">"Create Game Room"</h2>
                                        <form on:submit=on_create_room class="space-y-3">
                                            <div>
                                                <label class="mb-1 block text-[11px] font-bold uppercase text-slate-400">"Room Name"</label>
                                                <input
                                                    type="text"
                                                    required
                                                    minlength="3"
                                                    maxlength="60"
                                                    class="w-full rounded-xl border border-white/15 bg-[#080C14] px-3 py-2 text-xs text-white focus:border-[#00D4FF] focus:outline-none"
                                                    prop:value=move || room_name.get()
                                                    on:input=move |ev| room_name.set(event_target_value(&ev))
                                                />
                                            </div>
                                            <div class="grid grid-cols-2 gap-2">
                                                <div>
                                                    <label class="mb-1 block text-[11px] font-bold uppercase text-slate-400">"Mode"</label>
                                                    <select
                                                        class="w-full rounded-xl border border-white/15 bg-[#080C14] px-2.5 py-2 text-xs text-white"
                                                        prop:value=move || game_mode.get()
                                                        on:change=move |ev| game_mode.set(event_target_value(&ev))
                                                    >
                                                        <option value="FREE_FOR_ALL">"Free For All"</option>
                                                        <option value="SOLO_BATTLE_ROYALE">"Solo Battle Royale"</option>
                                                    </select>
                                                </div>
                                                <div>
                                                    <label class="mb-1 block text-[11px] font-bold uppercase text-slate-400">"Duration"</label>
                                                    <select
                                                        class="w-full rounded-xl border border-white/15 bg-[#080C14] px-2.5 py-2 text-xs text-white"
                                                        prop:value=move || duration_mins.get()
                                                        on:change=move |ev| duration_mins.set(event_target_value(&ev))
                                                    >
                                                        <option value="3">"3 mins"</option>
                                                        <option value="5">"5 mins"</option>
                                                        <option value="10">"10 mins"</option>
                                                        <option value="15">"15 mins"</option>
                                                        <option value="20">"20 mins"</option>
                                                    </select>
                                                </div>
                                            </div>
                                            <div>
                                                <label class="mb-1 block text-[11px] font-bold uppercase text-slate-400">"Max Players (2–20)"</label>
                                                <input
                                                    type="number"
                                                    min="2"
                                                    max="20"
                                                    class="w-full rounded-xl border border-white/15 bg-[#080C14] px-3 py-2 text-xs text-white"
                                                    prop:value=move || max_players.get()
                                                    on:input=move |ev| max_players.set(event_target_value(&ev))
                                                />
                                            </div>
                                            <button
                                                type="submit"
                                                disabled=move || creating.get()
                                                class="w-full rounded-xl bg-gradient-to-r from-[#00D4FF] to-[#00FF9D] py-2.5 text-xs font-black uppercase tracking-wider text-slate-950 hover:brightness-110 disabled:opacity-50"
                                            >
                                                {move || if creating.get() { "Creating Room..." } else { "+ Create Room" }}
                                            </button>
                                        </form>
                                    </div>
                                </div>

                                // Right Main Content: Active Room Waiting Panel + Available Rooms
                                <div class="lg:col-span-8 space-y-6">
                                    <Show when=move || active_room.get().is_some()>
                                        {move || {
                                            let detail = active_room.get().unwrap();
                                            let rid = detail.room.id;
                                            let is_host = detail.room.host_student_id == Some(student_id);
                                            let play_url = format!("/play?room={rid}");
                                            view! {
                                                <div class="gaming-card neon-border-green rounded-2xl p-6 space-y-4">
                                                    <div class="flex flex-wrap items-center justify-between gap-4 border-b border-white/10 pb-4">
                                                        <div>
                                                            <div class="flex items-center gap-2 text-xs font-bold uppercase tracking-widest text-[#00FF9D]">
                                                                <span>"ACTIVE ROOM"</span>
                                                                <span class="rounded bg-white/10 px-2 py-0.5 font-mono text-[#00D4FF]">{detail.room.room_code.clone()}</span>
                                                            </div>
                                                            <h2 class="text-xl font-black text-white">{detail.room.name.clone()}</h2>
                                                            <div class="text-xs text-slate-400">
                                                                {format!("{} • {} / {} players joined • {} min match • Status: {:?}",
                                                                    detail.room.game_mode.label(),
                                                                    detail.room.joined_players,
                                                                    detail.room.max_players,
                                                                    detail.room.match_duration_secs / 60,
                                                                    detail.room.status
                                                                )}
                                                            </div>
                                                        </div>

                                                        <div class="flex flex-wrap items-center gap-2">
                                                            {if is_host && detail.room.status == MatchState::Waiting {
                                                                view! {
                                                                    <button
                                                                        type="button"
                                                                        class="rounded-xl bg-[#FF6B00] px-4 py-2.5 text-xs font-black uppercase text-slate-950 hover:brightness-110"
                                                                        on:click=move |_| {
                                                                            error_msg.set(None);
                                                                            leptos::task::spawn_local(async move {
                                                                                match start_room(rid).await {
                                                                                    Ok(_) => refresh_rooms(),
                                                                                    Err(e) => error_msg.set(Some(e)),
                                                                                }
                                                                            });
                                                                        }
                                                                    >
                                                                        "Start Match Now"
                                                                    </button>
                                                                }.into_any()
                                                            } else {
                                                                view! { <span></span> }.into_any()
                                                            }}
                                                            <a
                                                                href=play_url
                                                                rel="external"
                                                                class="rounded-xl bg-gradient-to-r from-[#00D4FF] to-[#00FF9D] px-5 py-2.5 text-xs font-black uppercase tracking-wider text-slate-950 shadow-lg shadow-[#00D4FF]/20"
                                                            >
                                                                "Deploy Into 3D Match →"
                                                            </a>
                                                            <button
                                                                type="button"
                                                                class="rounded-xl border border-red-500/40 bg-red-500/10 px-3.5 py-2.5 text-xs font-bold uppercase text-red-300"
                                                                on:click=move |_| {
                                                                    leptos::task::spawn_local(async move {
                                                                        let _ = leave_room(rid).await;
                                                                        active_room.set(None);
                                                                        refresh_rooms();
                                                                    });
                                                                }
                                                            >
                                                                "Leave"
                                                            </button>
                                                        </div>
                                                    </div>

                                                    <div>
                                                        <div class="mb-2 text-xs font-bold uppercase tracking-wider text-slate-400">
                                                            {format!("Waiting / Active Players ({})", detail.players.len())}
                                                        </div>
                                                        <div class="grid gap-2 sm:grid-cols-2">
                                                            {detail.players.into_iter().map(|p| {
                                                                view! {
                                                                    <div class="flex items-center justify-between rounded-xl border border-white/10 bg-black/30 px-3 py-2 text-xs">
                                                                        <div>
                                                                            <span class="font-bold text-white">{p.full_name}</span>
                                                                            <span class="ml-2 text-slate-400">{format!("{} • {}", p.branch_code, p.semester)}</span>
                                                                        </div>
                                                                        <span class=if p.connected { "text-[#00FF9D] font-bold" } else { "text-slate-400" }>
                                                                            {if p.connected { "IN 3D" } else { "READY" }}
                                                                        </span>
                                                                    </div>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    </div>
                                                </div>
                                            }
                                        }}
                                    </Show>

                                    // Live Rooms List
                                    <div class="gaming-card rounded-2xl p-6 space-y-4">
                                        <div class="flex items-center justify-between">
                                            <div>
                                                <div class="text-xs font-bold uppercase tracking-widest text-[#00D4FF]">"Server Browser"</div>
                                                <h2 class="text-xl font-extrabold text-white">"Available Multiplayer Rooms"</h2>
                                            </div>
                                            <span class="text-xs text-slate-400">
                                                {move || format!("{} active rooms", rooms.get().len())}
                                            </span>
                                        </div>

                                        <Show
                                            when=move || !loading.get()
                                            fallback=|| view! { <p class="py-6 text-center text-sm text-slate-400">"Loading active rooms..."</p> }
                                        >
                                            <Show
                                                when=move || !rooms.get().is_empty()
                                                fallback=|| view! {
                                                    <div class="rounded-xl border border-dashed border-white/15 bg-black/20 p-8 text-center text-sm text-slate-400">
                                                        "No active multiplayer rooms yet. Create a room on the left to invite up to 20 classmates!"
                                                    </div>
                                                }
                                            >
                                                <div class="space-y-3">
                                                    {move || rooms.get().into_iter().map(|rm| {
                                                        let rid = rm.id;
                                                        let full = rm.joined_players >= rm.max_players as usize;
                                                        view! {
                                                            <div class="flex flex-wrap items-center justify-between gap-4 rounded-xl border border-white/10 bg-black/30 p-4 hover:border-[#00D4FF]/40 transition">
                                                                <div class="space-y-1">
                                                                    <div class="flex items-center gap-2">
                                                                        <span class="font-bold text-white">{rm.name}</span>
                                                                        <span class="rounded bg-white/10 px-2 py-0.5 font-mono text-[11px] text-[#00D4FF]">{rm.room_code}</span>
                                                                        <span class="rounded bg-[#00FF9D]/15 px-2 py-0.5 text-[10px] font-bold uppercase text-[#00FF9D]">
                                                                            {format!("{:?}", rm.status)}
                                                                        </span>
                                                                    </div>
                                                                    <div class="text-xs text-slate-400">
                                                                        {format!("{} • Host: {} • {} mins • {} / {} players joined",
                                                                            rm.game_mode.label(),
                                                                            rm.host_name,
                                                                            rm.match_duration_secs / 60,
                                                                            rm.joined_players,
                                                                            rm.max_players
                                                                        )}
                                                                    </div>
                                                                </div>
                                                                <div class="flex items-center gap-2">
                                                                    <button
                                                                        type="button"
                                                                        disabled=full
                                                                        class="rounded-xl bg-[#00D4FF] px-4 py-2 text-xs font-black uppercase text-slate-950 hover:brightness-110 disabled:opacity-40"
                                                                        on:click=move |_| {
                                                                            error_msg.set(None);
                                                                            leptos::task::spawn_local(async move {
                                                                                match join_room(rid).await {
                                                                                    Ok(detail) => {
                                                                                        active_room.set(Some(detail));
                                                                                        refresh_rooms();
                                                                                    }
                                                                                    Err(e) => error_msg.set(Some(e)),
                                                                                }
                                                                            });
                                                                        }
                                                                    >
                                                                        {if full { "Full" } else { "Join Room" }}
                                                                    </button>
                                                                    <a
                                                                        href=format!("/play?room={rid}")
                                                                        rel="external"
                                                                        class="rounded-xl border border-white/15 bg-white/5 px-3.5 py-2 text-xs font-bold uppercase text-white hover:border-[#00FF9D]/50"
                                                                    >
                                                                        "Enter 3D"
                                                                    </a>
                                                                </div>
                                                            </div>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </Show>
                                        </Show>
                                    </div>
                                </div>
                            </div>
                        }.into_any()
                    }
                    None => view! {
                        <div class="gaming-card neon-border-blue rounded-2xl p-8 text-center space-y-4">
                            <h2 class="text-2xl font-extrabold text-white">"Register or Check In to Join Multiplayer Rooms"</h2>
                            <p class="mx-auto max-w-md text-sm text-slate-400">
                                "Sign in with your Full Name, 10-digit Mobile Number, Semester, and Branch to create or join 20-player rooms — or try Solo Bot Practice immediately."
                            </p>
                            <div class="flex flex-wrap justify-center gap-3 pt-2">
                                <A href="/register" attr:class="rounded-xl bg-gradient-to-r from-[#00D4FF] to-[#00FF9D] px-6 py-3 text-xs font-black uppercase tracking-wider text-slate-950">
                                    "Student Check-In"
                                </A>
                                <a href="/play" rel="external" class="rounded-xl border border-white/15 bg-white/5 px-6 py-3 text-xs font-bold uppercase tracking-wider text-white">
                                    "Solo Bot Practice"
                                </a>
                            </div>
                        </div>
                    }.into_any(),
                }}
            </div>
        </div>
    }
}
