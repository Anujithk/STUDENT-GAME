use leptos::prelude::*;
use leptos_router::components::A;
use sba_shared::StudentProfile;

#[component]
pub fn Navbar(
    current_student: RwSignal<Option<StudentProfile>>,
) -> impl IntoView {
    let menu_open = RwSignal::new(false);

    view! {
        <header class="sticky top-0 z-50 border-b border-white/10 bg-[#070A10]/90 backdrop-blur-xl">
            <div class="mx-auto flex max-w-7xl items-center justify-between px-4 py-3.5 sm:px-6">
                <A href="/" attr:class="flex items-center gap-3 group">
                    <div class="flex h-10 w-10 items-center justify-center rounded-xl bg-gradient-to-br from-[#00D4FF] via-[#0099FF] to-[#00FF9D] p-[1px] shadow-lg shadow-[#00D4FF]/20">
                        <div class="flex h-full w-full items-center justify-center rounded-[11px] bg-[#0B101B] text-sm font-black tracking-wider text-[#00D4FF]">
                            "SBA"
                        </div>
                    </div>
                    <div>
                        <div class="text-base font-extrabold tracking-wide text-white group-hover:text-[#00D4FF] transition-colors">
                            "STUDENT BATTLE ARENA"
                        </div>
                        <div class="text-[11px] font-medium uppercase tracking-[0.2em] text-[#00FF9D]">
                            "Campus 3D Combat League"
                        </div>
                    </div>
                </A>

                <nav class="hidden items-center gap-1 lg:flex">
                    <NavLink href="/" label="Home" />
                    <a href="/play" rel="external" class="rounded-lg px-3.5 py-2 text-sm font-semibold text-slate-300 hover:bg-white/5 hover:text-[#00D4FF] transition-colors">"Play Game"</a>
                    <NavLink href="/lobby" label="Game Rooms" />
                    <NavLink href="/leaderboard" label="Leaderboard" />
                    <NavLink href="/tournaments" label="Tournaments" />
                    <NavLink href="/profile" label="My Profile" />
                </nav>

                <div class="hidden items-center gap-3 lg:flex">
                    {move || match current_student.get() {
                        Some(student) => view! {
                            <div class="flex items-center gap-3">
                                <A href="/profile" attr:class="flex items-center gap-2 rounded-lg border border-[#00D4FF]/30 bg-[#0D1524] px-3 py-1.5 text-xs font-semibold text-slate-200 hover:border-[#00D4FF] transition">
                                    <span class="h-2 w-2 rounded-full bg-[#00FF9D]"></span>
                                    <span>{student.full_name}</span>
                                    <span class="rounded bg-white/10 px-1.5 py-0.5 text-[10px] text-[#00D4FF]">
                                        {format!("{} • {}", student.branch_code, student.semester)}
                                    </span>
                                </A>
                                <A href="/admin" attr:class="rounded-lg border border-white/10 px-3 py-1.5 text-xs font-semibold text-slate-400 hover:border-[#FF6B00]/50 hover:text-[#FF6B00] transition">
                                    "Admin"
                                </A>
                            </div>
                        }.into_any(),
                        None => view! {
                            <div class="flex items-center gap-2.5">
                                <A href="/register" attr:class="rounded-lg bg-gradient-to-r from-[#00D4FF] to-[#00FF9D] px-4 py-2 text-xs font-extrabold uppercase tracking-wider text-slate-950 shadow-lg shadow-[#00D4FF]/20 hover:brightness-110 transition">
                                    "Enter Arena"
                                </A>
                                <A href="/admin" attr:class="rounded-lg border border-white/10 px-3 py-2 text-xs font-semibold text-slate-400 hover:border-[#FF6B00]/50 hover:text-[#FF6B00] transition">
                                    "Admin"
                                </A>
                            </div>
                        }.into_any(),
                    }}
                </div>

                <button
                    type="button"
                    class="rounded-lg border border-white/15 bg-white/5 p-2 text-slate-200 lg:hidden"
                    on:click=move |_| menu_open.update(|v| *v = !*v)
                >
                    <span class="sr-only">"Toggle navigation"</span>
                    <svg class="h-5 w-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16" />
                    </svg>
                </button>
            </div>

            <Show when=move || menu_open.get()>
                <div class="border-t border-white/10 bg-[#0B101B] px-4 py-4 lg:hidden">
                    <div class="flex flex-col gap-2">
                        <MobileLink href="/" label="Home" menu_open=menu_open />
                        <a href="/play" rel="external" class="rounded-lg px-3 py-2 text-sm font-semibold text-slate-200 hover:bg-white/10 hover:text-[#00D4FF]">"Play Game (3D Arena)"</a>
                        <MobileLink href="/lobby" label="Game Rooms" menu_open=menu_open />
                        <MobileLink href="/leaderboard" label="Leaderboard" menu_open=menu_open />
                        <MobileLink href="/tournaments" label="Tournaments" menu_open=menu_open />
                        <MobileLink href="/profile" label="My Profile" menu_open=menu_open />
                        <MobileLink href="/register" label="Student Register / Access" menu_open=menu_open />
                        <MobileLink href="/admin" label="Admin Console" menu_open=menu_open />
                    </div>
                </div>
            </Show>
        </header>
    }
}

#[component]
fn NavLink(href: &'static str, label: &'static str) -> impl IntoView {
    view! {
        <A
            href=href
            attr:class="rounded-lg px-3.5 py-2 text-sm font-semibold text-slate-300 hover:bg-white/5 hover:text-[#00D4FF] transition-colors"
        >
            {label}
        </A>
    }
}

#[component]
fn MobileLink(
    href: &'static str,
    label: &'static str,
    menu_open: RwSignal<bool>,
) -> impl IntoView {
    view! {
        <A
            href=href
            on:click=move |_| menu_open.set(false)
            attr:class="rounded-lg px-3 py-2 text-sm font-semibold text-slate-200 hover:bg-white/10 hover:text-[#00D4FF]"
        >
            {label}
        </A>
    }
}
