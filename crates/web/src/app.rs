use leptos::prelude::*;
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};
use sba_shared::StudentProfile;

use crate::{
    api::fetch_me,
    components::navbar::Navbar,
    pages::{
        admin::AdminPage, home::HomePage, lobby::LobbyPage, play::PlayPage, profile::ProfilePage,
        register::RegisterPage,
    },
};

#[component]
pub fn App() -> impl IntoView {
    let current_student = RwSignal::new(Option::<StudentProfile>::None);

    Effect::new(move |_| {
        leptos::task::spawn_local(async move {
            if let Ok(profile) = fetch_me().await {
                current_student.set(Some(profile));
            }
        });
    });

    view! {
        <Router>
            <div class="min-h-screen flex flex-col bg-[#070A10] text-slate-100">
                <Navbar current_student=current_student />
                <main class="flex-1">
                    <Routes fallback=|| view! {
                        <div class="p-12 text-center">
                            <h1 class="text-2xl font-black text-white">"404 — Sector Not Found"</h1>
                        </div>
                    }>
                        <Route path=path!("/") view=move || view! { <HomePage current_student=current_student /> } />
                        <Route path=path!("/register") view=move || view! { <RegisterPage current_student=current_student /> } />
                        <Route path=path!("/lobby") view=move || view! { <LobbyPage current_student=current_student /> } />
                        <Route path=path!("/play") view=move || view! { <PlayPage current_student=current_student /> } />
                        <Route path=path!("/profile") view=move || view! { <ProfilePage current_student=current_student /> } />
                        <Route path=path!("/leaderboard") view=move || view! { <HomePage current_student=current_student /> } />
                        <Route path=path!("/tournaments") view=move || view! { <LobbyPage current_student=current_student /> } />
                        <Route path=path!("/admin") view=AdminPage />
                    </Routes>
                </main>
            </div>
        </Router>
    }
}
