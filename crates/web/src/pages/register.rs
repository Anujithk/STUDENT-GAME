use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use sba_shared::{
    BranchOption, RegisterStudentRequest, SemesterOption, StudentAccessRequest, StudentProfile,
    validate_full_name, validate_indian_phone, validate_semester_code,
};
use uuid::Uuid;

use crate::api::{access_student, fetch_options, register_student};

#[component]
pub fn RegisterPage(current_student: RwSignal<Option<StudentProfile>>) -> impl IntoView {
    let navigate = use_navigate();
    let mode_returning = RwSignal::new(false);

    let full_name = RwSignal::new(String::new());
    let phone_number = RwSignal::new(String::new());
    let semester = RwSignal::new("S1".to_string());
    let branch_id = RwSignal::new(String::new());

    let branches = RwSignal::new(Vec::<BranchOption>::new());
    let semesters = RwSignal::new(Vec::<SemesterOption>::new());
    let loading_options = RwSignal::new(true);
    let submitting = RwSignal::new(false);
    let error_msg = RwSignal::new(Option::<String>::None);
    let success_msg = RwSignal::new(Option::<String>::None);

    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            match fetch_options().await {
                Ok(opts) => {
                    if let Some(first_branch) = opts.branches.first() {
                        branch_id.set(first_branch.id.to_string());
                    }
                    if let Some(first_sem) = opts.semesters.first() {
                        semester.set(first_sem.code.clone());
                    }
                    branches.set(opts.branches);
                    semesters.set(opts.semesters);
                }
                Err(err) => {
                    error_msg.set(Some(format!("Could not load branches/semesters: {err}")));
                }
            }
            loading_options.set(false);
        });
    });

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        error_msg.set(None);
        success_msg.set(None);

        let name_val = full_name.get_untracked();
        let phone_val = phone_number.get_untracked();
        let sem_val = semester.get_untracked();
        let branch_str = branch_id.get_untracked();

        if let Err(e) = validate_full_name(&name_val) {
            error_msg.set(Some(e));
            return;
        }
        if let Err(e) = validate_indian_phone(&phone_val) {
            error_msg.set(Some(e));
            return;
        }
        if let Err(e) = validate_semester_code(&sem_val) {
            error_msg.set(Some(e));
            return;
        }
        let Ok(parsed_branch) = Uuid::parse_str(&branch_str) else {
            error_msg.set(Some("Please select a valid branch.".to_string()));
            return;
        };

        let is_returning = mode_returning.get_untracked();
        submitting.set(true);
        let nav = navigate.clone();

        leptos::task::spawn_local(async move {
            let res = if is_returning {
                access_student(StudentAccessRequest {
                    full_name: name_val,
                    phone_number: phone_val,
                    semester: sem_val,
                    branch_id: parsed_branch,
                })
                .await
            } else {
                register_student(RegisterStudentRequest {
                    full_name: name_val,
                    phone_number: phone_val,
                    semester: sem_val,
                    branch_id: parsed_branch,
                })
                .await
            };

            submitting.set(false);
            match res {
                Ok(auth) => {
                    current_student.set(Some(auth.student));
                    success_msg.set(Some("Session activated! Redirecting to lobby...".to_string()));
                    nav("/lobby", Default::default());
                }
                Err(err) => {
                    error_msg.set(Some(err));
                }
            }
        });
    };

    view! {
        <div class="arena-grid-bg min-h-screen px-4 py-12 sm:px-6">
            <div class="mx-auto max-w-xl">
                <div class="gaming-card neon-border-blue rounded-2xl p-6 sm:p-8 space-y-6">
                    <div class="space-y-2 text-center">
                        <div class="inline-flex rounded-full border border-[#00D4FF]/30 bg-[#00D4FF]/10 px-3 py-1 text-[11px] font-bold uppercase tracking-widest text-[#00D4FF]">
                            "Campus Player Check-In"
                        </div>
                        <h1 class="text-2xl font-black text-white sm:text-3xl">
                            {move || if mode_returning.get() { "Returning Student Access" } else { "Student Registration" }}
                        </h1>
                        <p class="text-xs leading-relaxed text-slate-400">
                            "No email or password required. Enter your official student details to join the Student Battle Arena lobby."
                        </p>
                    </div>

                    // Mode Switcher
                    <div class="grid grid-cols-2 gap-2 rounded-xl border border-white/10 bg-black/40 p-1">
                        <button
                            type="button"
                            class=move || if !mode_returning.get() {
                                "rounded-lg bg-[#00D4FF] py-2 text-xs font-extrabold uppercase tracking-wider text-slate-950 transition"
                            } else {
                                "rounded-lg py-2 text-xs font-bold uppercase tracking-wider text-slate-400 hover:text-white transition"
                            }
                            on:click=move |_| {
                                mode_returning.set(false);
                                error_msg.set(None);
                            }
                        >
                            "New Student"
                        </button>
                        <button
                            type="button"
                            class=move || if mode_returning.get() {
                                "rounded-lg bg-[#00FF9D] py-2 text-xs font-extrabold uppercase tracking-wider text-slate-950 transition"
                            } else {
                                "rounded-lg py-2 text-xs font-bold uppercase tracking-wider text-slate-400 hover:text-white transition"
                            }
                            on:click=move |_| {
                                mode_returning.set(true);
                                error_msg.set(None);
                            }
                        >
                            "Returning Student"
                        </button>
                    </div>

                    <Show when=move || error_msg.get().is_some()>
                        <div class="rounded-xl border border-red-500/40 bg-red-500/10 px-4 py-3 text-sm text-red-200">
                            {move || error_msg.get().unwrap_or_default()}
                        </div>
                    </Show>

                    <Show when=move || success_msg.get().is_some()>
                        <div class="rounded-xl border border-[#00FF9D]/40 bg-[#00FF9D]/10 px-4 py-3 text-sm text-[#00FF9D]">
                            {move || success_msg.get().unwrap_or_default()}
                        </div>
                    </Show>

                    <form on:submit=on_submit class="space-y-4">
                        <div>
                            <label class="mb-1.5 block text-xs font-bold uppercase tracking-wider text-slate-300">
                                "Full Name"
                            </label>
                            <input
                                type="text"
                                required
                                minlength="2"
                                maxlength="80"
                                placeholder="e.g. Aarav Sharma"
                                class="w-full rounded-xl border border-white/15 bg-[#080C14] px-4 py-3 text-sm text-white placeholder-slate-500 focus:border-[#00D4FF] focus:outline-none"
                                prop:value=move || full_name.get()
                                on:input=move |ev| full_name.set(event_target_value(&ev))
                            />
                        </div>

                        <div>
                            <label class="mb-1.5 block text-xs font-bold uppercase tracking-wider text-slate-300">
                                "10-Digit Indian Mobile Number"
                            </label>
                            <input
                                type="tel"
                                required
                                maxlength="10"
                                pattern="[6-9][0-9]{9}"
                                placeholder="e.g. 9876543210"
                                class="w-full rounded-xl border border-white/15 bg-[#080C14] px-4 py-3 font-mono text-sm text-white placeholder-slate-500 focus:border-[#00D4FF] focus:outline-none"
                                prop:value=move || phone_number.get()
                                on:input=move |ev| phone_number.set(event_target_value(&ev))
                            />
                            <p class="mt-1 text-[11px] text-slate-500">
                                "Stored privately. Full phone numbers are never shown to other players."
                            </p>
                        </div>

                        <div class="grid gap-4 sm:grid-cols-2">
                            <div>
                                <label class="mb-1.5 block text-xs font-bold uppercase tracking-wider text-slate-300">
                                    "Semester"
                                </label>
                                <select
                                    class="w-full rounded-xl border border-white/15 bg-[#080C14] px-4 py-3 text-sm text-white focus:border-[#00D4FF] focus:outline-none"
                                    disabled=move || loading_options.get()
                                    prop:value=move || semester.get()
                                    on:change=move |ev| semester.set(event_target_value(&ev))
                                >
                                    {move || semesters.get().into_iter().map(|s| {
                                        let code = s.code.clone();
                                        let label = format!("{} — {}", s.code, s.label);
                                        view! { <option value=code>{label}</option> }
                                    }).collect_view()}
                                </select>
                            </div>

                            <div>
                                <label class="mb-1.5 block text-xs font-bold uppercase tracking-wider text-slate-300">
                                    "Branch"
                                </label>
                                <select
                                    class="w-full rounded-xl border border-white/15 bg-[#080C14] px-4 py-3 text-sm text-white focus:border-[#00D4FF] focus:outline-none"
                                    disabled=move || loading_options.get()
                                    prop:value=move || branch_id.get()
                                    on:change=move |ev| branch_id.set(event_target_value(&ev))
                                >
                                    {move || branches.get().into_iter().map(|b| {
                                        let id_str = b.id.to_string();
                                        let label = format!("{} — {}", b.code, b.name);
                                        view! { <option value=id_str>{label}</option> }
                                    }).collect_view()}
                                </select>
                            </div>
                        </div>

                        <div class="rounded-xl border border-white/10 bg-black/30 p-3 text-[11px] leading-relaxed text-slate-400">
                            "Note: Student check-in uses self-declared campus details with a server-issued temporary session token and is intended for organized college competitions rather than verified identity authentication."
                        </div>

                        <button
                            type="submit"
                            disabled=move || submitting.get() || loading_options.get()
                            class="w-full rounded-xl bg-gradient-to-r from-[#00D4FF] to-[#00FF9D] py-3.5 text-sm font-black uppercase tracking-wider text-slate-950 shadow-lg shadow-[#00D4FF]/25 hover:brightness-110 disabled:opacity-50 transition"
                        >
                            {move || {
                                if submitting.get() {
                                    "Validating & Issuing Session..."
                                } else if mode_returning.get() {
                                    "Resume Profile & Enter Lobby"
                                } else {
                                    "Create Profile & Enter Lobby"
                                }
                            }}
                        </button>
                    </form>
                </div>
            </div>
        </div>
    }
}
