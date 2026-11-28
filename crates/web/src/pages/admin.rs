use leptos::prelude::*;
use sba_shared::{
    AccountStatus, AdminCreateStudentRequest, AdminDashboardOverview, AdminLoginRequest,
    AdminSessionResponse, AdminStudentRecord, AdminUpdateStudentRequest, BranchOption,
    CreateBranchRequest, SemesterOption, UpdateBranchRequest, UpdateSemesterRequest,
};
use uuid::Uuid;

use crate::api::{
    admin_create_branch, admin_create_student, admin_dashboard, admin_list_branches,
    admin_list_semesters, admin_list_students, admin_login, admin_logout, admin_me,
    admin_update_branch, admin_update_semester, admin_update_student,
};

#[component]
pub fn AdminPage() -> impl IntoView {
    let admin_session = RwSignal::new(Option::<AdminSessionResponse>::None);
    let checking = RwSignal::new(true);

    let username = RwSignal::new("admin".to_string());
    let password = RwSignal::new(String::new());
    let login_error = RwSignal::new(Option::<String>::None);

    let overview = RwSignal::new(Option::<AdminDashboardOverview>::None);
    let students = RwSignal::new(Vec::<AdminStudentRecord>::new());
    let branches = RwSignal::new(Vec::<BranchOption>::new());
    let semesters = RwSignal::new(Vec::<SemesterOption>::new());
    let action_msg = RwSignal::new(Option::<String>::None);

    // Filters & Add Forms
    let search_q = RwSignal::new(String::new());
    let filter_branch = RwSignal::new(String::new());
    let filter_sem = RwSignal::new(String::new());

    let new_student_name = RwSignal::new(String::new());
    let new_student_phone = RwSignal::new(String::new());
    let new_student_sem = RwSignal::new("S1".to_string());
    let new_student_branch = RwSignal::new(String::new());

    let new_branch_code = RwSignal::new(String::new());
    let new_branch_name = RwSignal::new(String::new());

    let refresh_all = move || {
        let q = search_q.get_untracked();
        let b_uuid = Uuid::parse_str(&filter_branch.get_untracked()).ok();
        let sem = filter_sem.get_untracked();
        leptos::task::spawn_local(async move {
            if let Ok(ov) = admin_dashboard().await {
                overview.set(Some(ov));
            }
            if let Ok(st) = admin_list_students(&q, b_uuid, &sem).await {
                students.set(st);
            }
            if let Ok(br) = admin_list_branches().await {
                if new_student_branch.get_untracked().is_empty() {
                    if let Some(first) = br.first() {
                        new_student_branch.set(first.id.to_string());
                    }
                }
                branches.set(br);
            }
            if let Ok(sm) = admin_list_semesters().await {
                semesters.set(sm);
            }
        });
    };

    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            match admin_me().await {
                Ok(sess) => {
                    admin_session.set(Some(sess));
                    refresh_all();
                }
                Err(err) => {
                    if !err.contains("Administrator authentication required")
                        && !err.contains("session is invalid")
                    {
                        login_error.set(Some(err));
                    }
                }
            }
            checking.set(false);
        });
    });

    let on_login = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        login_error.set(None);
        let req = AdminLoginRequest {
            username: username.get_untracked(),
            password: password.get_untracked(),
        };
        leptos::task::spawn_local(async move {
            match admin_login(req).await {
                Ok(sess) => {
                    admin_session.set(Some(sess));
                    password.set(String::new());
                    refresh_all();
                }
                Err(err) => login_error.set(Some(err)),
            }
        });
    };

    let on_logout = move |_| {
        leptos::task::spawn_local(async move {
            let _ = admin_logout().await;
            admin_session.set(None);
        });
    };

    let on_add_student = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        action_msg.set(None);
        let Ok(branch_id) = Uuid::parse_str(&new_student_branch.get_untracked()) else {
            action_msg.set(Some("Select a branch for the new student.".to_string()));
            return;
        };
        let req = AdminCreateStudentRequest {
            full_name: new_student_name.get_untracked(),
            phone_number: new_student_phone.get_untracked(),
            semester: new_student_sem.get_untracked(),
            branch_id,
        };
        leptos::task::spawn_local(async move {
            match admin_create_student(req).await {
                Ok(created) => {
                    new_student_name.set(String::new());
                    new_student_phone.set(String::new());
                    action_msg.set(Some(format!("Added student {}", created.full_name)));
                    refresh_all();
                }
                Err(err) => action_msg.set(Some(err)),
            }
        });
    };

    let on_add_branch = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        action_msg.set(None);
        let req = CreateBranchRequest {
            code: new_branch_code.get_untracked(),
            name: new_branch_name.get_untracked(),
        };
        leptos::task::spawn_local(async move {
            match admin_create_branch(req).await {
                Ok(b) => {
                    new_branch_code.set(String::new());
                    new_branch_name.set(String::new());
                    action_msg.set(Some(format!("Added branch {} — {}", b.code, b.name)));
                    refresh_all();
                }
                Err(err) => action_msg.set(Some(err)),
            }
        });
    };

    view! {
        <div class="arena-grid-bg min-h-screen px-4 py-10 sm:px-6">
            <div class="mx-auto max-w-7xl space-y-6">
                <Show
                    when=move || !checking.get()
                    fallback=|| view! { <div class="py-12 text-center text-sm text-slate-400">"Checking administrator session..."</div> }
                >
                    {move || match admin_session.get() {
                        None => view! {
                            <div class="mx-auto max-w-md gaming-card rounded-2xl p-6 sm:p-8 space-y-5 border-[#FF6B00]/30">
                                <div>
                                    <div class="text-xs font-bold uppercase tracking-widest text-[#FF6B00]">"Restricted Console"</div>
                                    <h1 class="text-2xl font-black text-white">"Administrator Sign-In"</h1>
                                    <p class="mt-1 text-xs text-slate-400">"Separate from student registration. Audit-logged administration portal."</p>
                                </div>

                                <Show when=move || login_error.get().is_some()>
                                    <div class="rounded-xl border border-red-500/40 bg-red-500/10 px-4 py-2.5 text-xs text-red-200">
                                        {move || login_error.get().unwrap_or_default()}
                                    </div>
                                </Show>

                                <form on:submit=on_login class="space-y-4">
                                    <div>
                                        <label class="mb-1 block text-xs font-bold uppercase text-slate-400">"Admin Username"</label>
                                        <input
                                            type="text"
                                            required
                                            class="w-full rounded-xl border border-white/15 bg-[#080C14] px-3.5 py-2.5 text-sm text-white focus:border-[#FF6B00] focus:outline-none"
                                            prop:value=move || username.get()
                                            on:input=move |ev| username.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <div>
                                        <label class="mb-1 block text-xs font-bold uppercase text-slate-400">"Password"</label>
                                        <input
                                            type="password"
                                            required
                                            placeholder="Enter admin password"
                                            class="w-full rounded-xl border border-white/15 bg-[#080C14] px-3.5 py-2.5 text-sm text-white focus:border-[#FF6B00] focus:outline-none"
                                            prop:value=move || password.get()
                                            on:input=move |ev| password.set(event_target_value(&ev))
                                        />
                                    </div>
                                    <button
                                        type="submit"
                                        class="w-full rounded-xl bg-[#FF6B00] py-3 text-xs font-black uppercase tracking-wider text-slate-950 hover:brightness-110"
                                    >
                                        "Unlock Admin Console"
                                    </button>
                                </form>
                            </div>
                        }.into_any(),
                        Some(sess) => view! {
                            <div class="space-y-8">
                                <div class="flex flex-wrap items-center justify-between gap-4">
                                    <div>
                                        <div class="text-xs font-bold uppercase tracking-widest text-[#FF6B00]">
                                            {format!("{} • {}", sess.username, sess.role)}
                                        </div>
                                        <h1 class="text-3xl font-black text-white">"Admin Management Dashboard"</h1>
                                    </div>
                                    <div class="flex items-center gap-3">
                                        <button
                                            type="button"
                                            class="rounded-xl border border-white/15 bg-white/5 px-4 py-2 text-xs font-bold uppercase text-slate-200 hover:border-[#00D4FF]/50"
                                            on:click=move |_| refresh_all()
                                        >
                                            "Refresh"
                                        </button>
                                        <button
                                            type="button"
                                            class="rounded-xl border border-red-500/40 bg-red-500/10 px-4 py-2 text-xs font-bold uppercase text-red-300"
                                            on:click=on_logout
                                        >
                                            "Sign Out"
                                        </button>
                                    </div>
                                </div>

                                <Show when=move || action_msg.get().is_some()>
                                    <div class="rounded-xl border border-[#00D4FF]/40 bg-[#00D4FF]/10 px-4 py-2.5 text-xs text-[#00D4FF]">
                                        {move || action_msg.get().unwrap_or_default()}
                                    </div>
                                </Show>

                                // Overview Cards
                                <Show when=move || overview.get().is_some()>
                                    {move || {
                                        let ov = overview.get().unwrap();
                                        view! {
                                            <div class="grid grid-cols-2 gap-4 sm:grid-cols-5">
                                                <AdminStat title="Total Students" value=ov.total_students.to_string() color="text-white" />
                                                <AdminStat title="Active Students" value=ov.active_students.to_string() color="text-[#00FF9D]" />
                                                <AdminStat title="Blocked" value=ov.blocked_students.to_string() color="text-red-400" />
                                                <AdminStat title="Active Branches" value=ov.active_branches.to_string() color="text-[#00D4FF]" />
                                                <AdminStat title="Active Semesters" value=ov.active_semesters.to_string() color="text-[#FF6B00]" />
                                            </div>
                                        }
                                    }}
                                </Show>

                                // Student Management
                                <div class="gaming-card rounded-2xl p-6 space-y-5">
                                    <div class="flex flex-wrap items-center justify-between gap-4">
                                        <h2 class="text-xl font-extrabold text-white">"Student Management"</h2>
                                        <div class="flex flex-wrap gap-2">
                                            <input
                                                type="text"
                                                placeholder="Search name or phone..."
                                                class="rounded-lg border border-white/15 bg-[#080C14] px-3 py-1.5 text-xs text-white focus:border-[#00D4FF] focus:outline-none"
                                                prop:value=move || search_q.get()
                                                on:input=move |ev| {
                                                    search_q.set(event_target_value(&ev));
                                                    refresh_all();
                                                }
                                            />
                                            <select
                                                class="rounded-lg border border-white/15 bg-[#080C14] px-3 py-1.5 text-xs text-white"
                                                on:change=move |ev| {
                                                    filter_branch.set(event_target_value(&ev));
                                                    refresh_all();
                                                }
                                            >
                                                <option value="">"All Branches"</option>
                                                {move || branches.get().into_iter().map(|b| {
                                                    view! { <option value=b.id.to_string()>{b.code}</option> }
                                                }).collect_view()}
                                            </select>
                                            <select
                                                class="rounded-lg border border-white/15 bg-[#080C14] px-3 py-1.5 text-xs text-white"
                                                on:change=move |ev| {
                                                    filter_sem.set(event_target_value(&ev));
                                                    refresh_all();
                                                }
                                            >
                                                <option value="">"All Semesters"</option>
                                                {move || semesters.get().into_iter().map(|s| {
                                                    let val = s.code.clone();
                                                    let label = s.code;
                                                    view! { <option value=val>{label}</option> }
                                                }).collect_view()}
                                            </select>
                                        </div>
                                    </div>

                                    // Quick Add Student
                                    <form on:submit=on_add_student class="grid gap-3 rounded-xl border border-white/10 bg-black/30 p-4 sm:grid-cols-5">
                                        <input
                                            type="text"
                                            required
                                            placeholder="Full Name"
                                            class="rounded-lg border border-white/15 bg-[#080C14] px-3 py-2 text-xs text-white"
                                            prop:value=move || new_student_name.get()
                                            on:input=move |ev| new_student_name.set(event_target_value(&ev))
                                        />
                                        <input
                                            type="tel"
                                            required
                                            maxlength="10"
                                            placeholder="10-digit Mobile"
                                            class="rounded-lg border border-white/15 bg-[#080C14] px-3 py-2 text-xs text-white"
                                            prop:value=move || new_student_phone.get()
                                            on:input=move |ev| new_student_phone.set(event_target_value(&ev))
                                        />
                                        <select
                                            class="rounded-lg border border-white/15 bg-[#080C14] px-3 py-2 text-xs text-white"
                                            prop:value=move || new_student_sem.get()
                                            on:change=move |ev| new_student_sem.set(event_target_value(&ev))
                                        >
                                            {move || semesters.get().into_iter().map(|s| {
                                                let val = s.code.clone();
                                                let label = s.code;
                                                view! { <option value=val>{label}</option> }
                                            }).collect_view()}
                                        </select>
                                        <select
                                            class="rounded-lg border border-white/15 bg-[#080C14] px-3 py-2 text-xs text-white"
                                            prop:value=move || new_student_branch.get()
                                            on:change=move |ev| new_student_branch.set(event_target_value(&ev))
                                        >
                                            {move || branches.get().into_iter().map(|b| {
                                                view! { <option value=b.id.to_string()>{b.code}</option> }
                                            }).collect_view()}
                                        </select>
                                        <button
                                            type="submit"
                                            class="rounded-lg bg-[#00FF9D] px-3 py-2 text-xs font-black uppercase text-slate-950"
                                        >
                                            "+ Add Student"
                                        </button>
                                    </form>

                                    <div class="overflow-x-auto">
                                        <table class="w-full text-left text-xs">
                                            <thead class="border-b border-white/10 uppercase tracking-wider text-slate-400">
                                                <tr>
                                                    <th class="py-2.5 pr-3">"Name"</th>
                                                    <th class="py-2.5 pr-3">"Phone"</th>
                                                    <th class="py-2.5 pr-3">"Branch"</th>
                                                    <th class="py-2.5 pr-3">"Sem"</th>
                                                    <th class="py-2.5 pr-3">"Score"</th>
                                                    <th class="py-2.5 pr-3">"Status"</th>
                                                    <th class="py-2.5 text-right">"Action"</th>
                                                </tr>
                                            </thead>
                                            <tbody class="divide-y divide-white/5">
                                                {move || students.get().into_iter().map(|st| {
                                                    let st_id = st.id;
                                                    let is_active = st.account_status == AccountStatus::Active;
                                                    let next_status = if is_active { AccountStatus::Blocked } else { AccountStatus::Active };
                                                    view! {
                                                        <tr class="hover:bg-white/5">
                                                            <td class="py-3 pr-3 font-semibold text-white">{st.full_name}</td>
                                                            <td class="py-3 pr-3 font-mono text-slate-400">{st.masked_phone}</td>
                                                            <td class="py-3 pr-3 text-slate-300">{st.branch_code}</td>
                                                            <td class="py-3 pr-3 text-slate-300">{st.semester}</td>
                                                            <td class="py-3 pr-3 font-mono text-[#00D4FF]">{st.total_score}</td>
                                                            <td class="py-3 pr-3">
                                                                {if is_active {
                                                                    view! { <span class="rounded bg-[#00FF9D]/15 px-2 py-0.5 font-bold text-[#00FF9D]">"ACTIVE"</span> }.into_any()
                                                                } else {
                                                                    view! { <span class="rounded bg-red-500/20 px-2 py-0.5 font-bold text-red-300]">"BLOCKED"</span> }.into_any()
                                                                }}
                                                            </td>
                                                            <td class="py-3 text-right">
                                                                <button
                                                                    type="button"
                                                                    class="rounded-lg border border-white/15 bg-white/5 px-2.5 py-1 font-bold text-slate-200 hover:border-[#FF6B00]/60"
                                                                    on:click=move |_| {
                                                                        leptos::task::spawn_local(async move {
                                                                            let _ = admin_update_student(
                                                                                st_id,
                                                                                AdminUpdateStudentRequest {
                                                                                    full_name: None,
                                                                                    semester: None,
                                                                                    branch_id: None,
                                                                                    account_status: Some(next_status),
                                                                                },
                                                                            ).await;
                                                                            refresh_all();
                                                                        });
                                                                    }
                                                                >
                                                                    {if is_active { "Block" } else { "Activate" }}
                                                                </button>
                                                            </td>
                                                        </tr>
                                                    }
                                                }).collect_view()}
                                            </tbody>
                                        </table>
                                    </div>
                                </div>

                                // Branch & Semester Configuration
                                <div class="grid gap-6 lg:grid-cols-2">
                                    <div class="gaming-card rounded-2xl p-6 space-y-4">
                                        <h2 class="text-lg font-extrabold text-white">"Branch Management"</h2>
                                        <form on:submit=on_add_branch class="flex flex-wrap gap-2">
                                            <input
                                                type="text"
                                                required
                                                placeholder="Code (e.g.AIML)"
                                                class="w-28 rounded-lg border border-white/15 bg-[#080C14] px-3 py-2 text-xs text-white"
                                                prop:value=move || new_branch_code.get()
                                                on:input=move |ev| new_branch_code.set(event_target_value(&ev))
                                            />
                                            <input
                                                type="text"
                                                required
                                                placeholder="Full Branch Name"
                                                class="flex-1 rounded-lg border border-white/15 bg-[#080C14] px-3 py-2 text-xs text-white"
                                                prop:value=move || new_branch_name.get()
                                                on:input=move |ev| new_branch_name.set(event_target_value(&ev))
                                            />
                                            <button type="submit" class="rounded-lg bg-[#00D4FF] px-4 py-2 text-xs font-black uppercase text-slate-950">
                                                "Add"
                                            </button>
                                        </form>

                                        <div class="divide-y divide-white/10">
                                            {move || branches.get().into_iter().map(|b| {
                                                let bid = b.id;
                                                let next_active = !b.is_active;
                                                view! {
                                                    <div class="flex items-center justify-between py-2.5 text-xs">
                                                        <div>
                                                            <span class="font-bold text-white">{b.code}</span>
                                                            <span class="ml-2 text-slate-400">{b.name}</span>
                                                        </div>
                                                        <button
                                                            type="button"
                                                            class=if b.is_active {
                                                                "rounded bg-[#00FF9D]/15 px-2.5 py-1 font-bold text-[#00FF9D]"
                                                            } else {
                                                                "rounded bg-slate-700/50 px-2.5 py-1 font-bold text-slate-400"
                                                            }
                                                            on:click=move |_| {
                                                                leptos::task::spawn_local(async move {
                                                                    let _ = admin_update_branch(bid, UpdateBranchRequest {
                                                                        code: None,
                                                                        name: None,
                                                                        is_active: Some(next_active),
                                                                    }).await;
                                                                    refresh_all();
                                                                });
                                                            }
                                                        >
                                                            {if b.is_active { "Enabled" } else { "Disabled" }}
                                                        </button>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>

                                    <div class="gaming-card rounded-2xl p-6 space-y-4">
                                        <h2 class="text-lg font-extrabold text-white">"Semester Configuration"</h2>
                                        <div class="divide-y divide-white/10">
                                            {move || semesters.get().into_iter().map(|s| {
                                                let sid = s.id;
                                                let next_active = !s.is_active;
                                                view! {
                                                    <div class="flex items-center justify-between py-2.5 text-xs">
                                                        <div>
                                                            <span class="font-bold text-[#00D4FF]">{s.code}</span>
                                                            <span class="ml-2 text-slate-300">{s.label}</span>
                                                        </div>
                                                        <button
                                                            type="button"
                                                            class=if s.is_active {
                                                                "rounded bg-[#00FF9D]/15 px-2.5 py-1 font-bold text-[#00FF9D]"
                                                            } else {
                                                                "rounded bg-slate-700/50 px-2.5 py-1 font-bold text-slate-400"
                                                            }
                                                            on:click=move |_| {
                                                                leptos::task::spawn_local(async move {
                                                                    let _ = admin_update_semester(sid, UpdateSemesterRequest {
                                                                        label: None,
                                                                        is_active: Some(next_active),
                                                                    }).await;
                                                                    refresh_all();
                                                                });
                                                            }
                                                        >
                                                            {if s.is_active { "Enabled" } else { "Disabled" }}
                                                        </button>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    </div>
                                </div>
                            </div>
                        }.into_any(),
                    }}
                </Show>
            </div>
        </div>
    }
}

#[component]
fn AdminStat(title: &'static str, value: String, color: &'static str) -> impl IntoView {
    view! {
        <div class="gaming-card rounded-xl p-4">
            <div class="text-[11px] font-bold uppercase tracking-wider text-slate-400">{title}</div>
            <div class=format!("mt-1 text-2xl font-black {color}")>{value}</div>
        </div>
    }
}
