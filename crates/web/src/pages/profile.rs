use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use sba_shared::{BranchOption, SemesterOption, StudentProfile, UpdateProfileRequest};
use uuid::Uuid;

use crate::api::{fetch_options, logout_student, update_me};

#[component]
pub fn ProfilePage(current_student: RwSignal<Option<StudentProfile>>) -> impl IntoView {
    let navigate = use_navigate();
    let branches = RwSignal::new(Vec::<BranchOption>::new());
    let semesters = RwSignal::new(Vec::<SemesterOption>::new());

    let edit_name = RwSignal::new(String::new());
    let edit_sem = RwSignal::new(String::new());
    let edit_branch = RwSignal::new(String::new());
    let feedback = RwSignal::new(Option::<(bool, String)>::None);
    let saving = RwSignal::new(false);

    Effect::new(move |_| {
        if let Some(s) = current_student.get() {
            edit_name.set(s.full_name);
            edit_sem.set(s.semester);
            edit_branch.set(s.branch_id.to_string());
        }
    });

    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            if let Ok(opts) = fetch_options().await {
                branches.set(opts.branches);
                semesters.set(opts.semesters);
            }
        });
    });

    let on_save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        feedback.set(None);
        let Ok(branch_uuid) = Uuid::parse_str(&edit_branch.get_untracked()) else {
            feedback.set(Some((false, "Please select a valid branch.".to_string())));
            return;
        };
        saving.set(true);
        let req = UpdateProfileRequest {
            full_name: edit_name.get_untracked(),
            semester: edit_sem.get_untracked(),
            branch_id: branch_uuid,
        };
        leptos::task::spawn_local(async move {
            match update_me(req).await {
                Ok(updated) => {
                    current_student.set(Some(updated));
                    feedback.set(Some((true, "Profile updated successfully.".to_string())));
                }
                Err(err) => {
                    feedback.set(Some((false, err)));
                }
            }
            saving.set(false);
        });
    };

    let on_logout = move |_| {
        let nav = navigate.clone();
        leptos::task::spawn_local(async move {
            let _ = logout_student().await;
            current_student.set(None);
            nav("/", Default::default());
        });
    };

    view! {
        <div class="arena-grid-bg min-h-screen px-4 py-10 sm:px-6">
            <div class="mx-auto max-w-5xl space-y-8">
                {move || match current_student.get() {
                    Some(student) => {
                        let win_pct = if student.total_matches > 0 {
                            format!("{:.1}%", (student.total_wins as f64 / student.total_matches as f64) * 100.0)
                        } else {
                            "0.0%".to_string()
                        };
                        view! {
                            <div class="space-y-8">
                                // Profile Header
                                <div class="gaming-card neon-border-blue flex flex-wrap items-center justify-between gap-6 rounded-2xl p-6">
                                    <div class="flex items-center gap-4">
                                        <div class="flex h-16 w-16 items-center justify-center rounded-2xl bg-gradient-to-br from-[#00D4FF] to-[#00FF9D] text-2xl font-black text-slate-950">
                                            {student.full_name.chars().next().unwrap_or('S').to_uppercase().to_string()}
                                        </div>
                                        <div>
                                            <h1 class="text-2xl font-black text-white">{student.full_name.clone()}</h1>
                                            <div class="mt-1 flex flex-wrap items-center gap-2 text-xs">
                                                <span class="rounded bg-[#00D4FF]/15 px-2.5 py-0.5 font-bold text-[#00D4FF]">
                                                    {format!("{} ({})", student.branch_code, student.branch_name)}
                                                </span>
                                                <span class="rounded bg-[#00FF9D]/15 px-2.5 py-0.5 font-bold text-[#00FF9D]">
                                                    {student.semester.clone()}
                                                </span>
                                                <span class="font-mono text-slate-400">{student.masked_phone.clone()}</span>
                                            </div>
                                        </div>
                                    </div>

                                    <div class="flex items-center gap-3">
                                        <a href="/play" rel="external" class="rounded-xl bg-gradient-to-r from-[#00D4FF] to-[#00FF9D] px-5 py-2.5 text-xs font-black uppercase tracking-wider text-slate-950">
                                            "Play Arena"
                                        </a>
                                        <button
                                            type="button"
                                            class="rounded-xl border border-red-500/40 bg-red-500/10 px-4 py-2.5 text-xs font-bold uppercase tracking-wider text-red-300 hover:bg-red-500/20"
                                            on:click=on_logout.clone()
                                        >
                                            "Log Out"
                                        </button>
                                    </div>
                                </div>

                                // Stats Grid
                                <div class="grid grid-cols-2 gap-4 sm:grid-cols-4">
                                    <StatCard label="Current Rank" value=student.current_rank.map(|r| format!("#{r}")).unwrap_or_else(|| "—".into()) accent="text-[#00D4FF]" />
                                    <StatCard label="Total Score" value=student.total_score.to_string() accent="text-[#00FF9D]" />
                                    <StatCard label="Total Matches" value=student.total_matches.to_string() accent="text-white" />
                                    <StatCard label="Total Wins" value=student.total_wins.to_string() accent="text-[#FF6B00]" />
                                    <StatCard label="Total Kills" value=student.total_kills.to_string() accent="text-[#00FF9D]" />
                                    <StatCard label="Total Deaths" value=student.total_deaths.to_string() accent="text-slate-300" />
                                    <StatCard label="Highest Score" value=student.highest_score.to_string() accent="text-[#00D4FF]" />
                                    <StatCard label="Win Percentage" value=win_pct accent="text-[#FF6B00]" />
                                </div>

                                // Edit Profile Card
                                <div class="gaming-card rounded-2xl p-6 space-y-4">
                                    <h2 class="text-lg font-extrabold text-white">"Update Student Details"</h2>
                                    <Show when=move || feedback.get().is_some()>
                                        {move || {
                                            let (ok, msg) = feedback.get().unwrap();
                                            let cls = if ok {
                                                "rounded-xl border border-[#00FF9D]/40 bg-[#00FF9D]/10 px-4 py-2.5 text-xs text-[#00FF9D]"
                                            } else {
                                                "rounded-xl border border-red-500/40 bg-red-500/10 px-4 py-2.5 text-xs text-red-300"
                                            };
                                            view! { <div class=cls>{msg}</div> }
                                        }}
                                    </Show>
                                    <form on:submit=on_save.clone() class="grid gap-4 sm:grid-cols-3">
                                        <div>
                                            <label class="mb-1 block text-xs font-bold uppercase text-slate-400">"Full Name"</label>
                                            <input
                                                type="text"
                                                required
                                                class="w-full rounded-xl border border-white/15 bg-[#080C14] px-3 py-2.5 text-sm text-white focus:border-[#00D4FF] focus:outline-none"
                                                prop:value=move || edit_name.get()
                                                on:input=move |ev| edit_name.set(event_target_value(&ev))
                                            />
                                        </div>
                                        <div>
                                            <label class="mb-1 block text-xs font-bold uppercase text-slate-400">"Semester"</label>
                                            <select
                                                class="w-full rounded-xl border border-white/15 bg-[#080C14] px-3 py-2.5 text-sm text-white focus:border-[#00D4FF] focus:outline-none"
                                                prop:value=move || edit_sem.get()
                                                on:change=move |ev| edit_sem.set(event_target_value(&ev))
                                            >
                                                {move || semesters.get().into_iter().map(|s| {
                                                    let code = s.code.clone();
                                                    view! { <option value=code.clone()>{format!("{} — {}", code, s.label)}</option> }
                                                }).collect_view()}
                                            </select>
                                        </div>
                                        <div>
                                            <label class="mb-1 block text-xs font-bold uppercase text-slate-400">"Branch"</label>
                                            <select
                                                class="w-full rounded-xl border border-white/15 bg-[#080C14] px-3 py-2.5 text-sm text-white focus:border-[#00D4FF] focus:outline-none"
                                                prop:value=move || edit_branch.get()
                                                on:change=move |ev| edit_branch.set(event_target_value(&ev))
                                            >
                                                {move || branches.get().into_iter().map(|b| {
                                                    let id = b.id.to_string();
                                                    view! { <option value=id>{format!("{} — {}", b.code, b.name)}</option> }
                                                }).collect_view()}
                                            </select>
                                        </div>
                                        <div class="sm:col-span-3 flex justify-end">
                                            <button
                                                type="submit"
                                                disabled=move || saving.get()
                                                class="rounded-xl bg-[#00D4FF] px-5 py-2.5 text-xs font-black uppercase tracking-wider text-slate-950 hover:brightness-110 disabled:opacity-50"
                                            >
                                                {move || if saving.get() { "Saving..." } else { "Save Changes" }}
                                            </button>
                                        </div>
                                    </form>
                                </div>
                            </div>
                        }.into_any()
                    }
                    None => view! {
                        <div class="gaming-card rounded-2xl p-10 text-center space-y-4">
                            <h1 class="text-2xl font-black text-white">"Not Signed In"</h1>
                            <p class="text-sm text-slate-400">"Register or check in as a returning student to view your profile and statistics."</p>
                            <A href="/register" attr:class="inline-block rounded-xl bg-gradient-to-r from-[#00D4FF] to-[#00FF9D] px-6 py-3 text-xs font-black uppercase tracking-wider text-slate-950">
                                "Go to Student Check-In"
                            </A>
                        </div>
                    }.into_any(),
                }}
            </div>
        </div>
    }
}

#[component]
fn StatCard(label: &'static str, value: String, accent: &'static str) -> impl IntoView {
    view! {
        <div class="gaming-card rounded-xl p-4">
            <div class="text-[11px] font-bold uppercase tracking-wider text-slate-400">{label}</div>
            <div class=format!("mt-1 text-2xl font-black {accent}")>{value}</div>
        </div>
    }
}
