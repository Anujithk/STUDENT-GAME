use leptos::prelude::*;
use leptos_router::components::A;
use sba_shared::StudentProfile;

#[component]
pub fn PlayPage(current_student: RwSignal<Option<StudentProfile>>) -> impl IntoView {
    let quality = RwSignal::new("medium".to_string());
    let sensitivity = RwSignal::new("1.0".to_string());
    let show_controls = RwSignal::new(false);
    let room_param = RwSignal::new(Option::<String>::None);

    Effect::new(move |_| {
        // Persist user graphics/sensitivity selection for the Bevy 3D WASM client
        if let Some(window) = web_sys::window() {
            if let Ok(search) = window.location().search() {
                if let Ok(params) = web_sys::UrlSearchParams::new_with_str(&search) {
                    room_param.set(params.get("room"));
                }
            }
            if let Ok(Some(storage)) = window.local_storage() {
                if let Ok(Some(saved_q)) = storage.get_item("sba_graphics_quality") {
                    quality.set(saved_q);
                }
                if let Ok(Some(saved_s)) = storage.get_item("sba_sensitivity") {
                    sensitivity.set(saved_s);
                }
            }
        }
    });

    let on_quality_change = move |val: String| {
        quality.set(val.clone());
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item("sba_graphics_quality", &val);
            }
        }
    };

    let on_sensitivity_change = move |val: String| {
        sensitivity.set(val.clone());
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item("sba_sensitivity", &val);
            }
        }
    };

    view! {
        <div class="min-h-screen bg-[#06090F] px-3 py-4 sm:px-6">
            <div class="mx-auto max-w-7xl space-y-4">
                // Top Arena Bar
                <div class="gaming-card flex flex-wrap items-center justify-between gap-3 rounded-xl px-4 py-3">
                    <div class="flex items-center gap-3">
                        <span class="h-2.5 w-2.5 animate-pulse rounded-full bg-[#00FF9D]"></span>
                        <div>
                            <div class="text-sm font-black tracking-wide text-white">
                                {move || match room_param.get() {
                                    Some(rid) => format!("MULTIPLAYER ARENA — ROOM {}", &rid[..rid.len().min(8)]),
                                    None => "CAMPUS SECTOR 01 — SOLO PRACTICE ARENA".to_string(),
                                }}
                            </div>
                            <div class="text-[11px] text-slate-400">
                                {move || match current_student.get() {
                                    Some(s) => format!("Deployed as {} ({} • {})", s.full_name, s.branch_code, s.semester),
                                    None => "Guest Preview Mode — Register to join multiplayer rooms".to_string(),
                                }}
                            </div>
                        </div>
                    </div>

                    <div class="flex flex-wrap items-center gap-3">
                        <div class="flex items-center gap-1.5 rounded-lg border border-white/10 bg-black/40 p-1 text-xs">
                            <span class="px-2 text-slate-400">"Graphics:"</span>
                            {["low", "medium", "high"].into_iter().map(|preset| {
                                let p = preset.to_string();
                                let p_click = p.clone();
                                view! {
                                    <button
                                        type="button"
                                        class=move || if quality.get() == preset {
                                            "rounded-md bg-[#00D4FF] px-2.5 py-1 font-bold uppercase text-slate-950"
                                        } else {
                                            "rounded-md px-2.5 py-1 font-semibold uppercase text-slate-300 hover:bg-white/10"
                                        }
                                        on:click=move |_| on_quality_change(p_click.clone())
                                    >
                                        {preset}
                                    </button>
                                }
                            }).collect_view()}
                        </div>

                        <label class="flex items-center gap-2 rounded-lg border border-white/10 bg-black/40 px-3 py-1.5 text-xs text-slate-300">
                            <span>"Sens"</span>
                            <input
                                type="range"
                                min="0.3"
                                max="2.5"
                                step="0.1"
                                class="w-20 accent-[#00D4FF]"
                                prop:value=move || sensitivity.get()
                                on:input=move |ev| on_sensitivity_change(event_target_value(&ev))
                            />
                            <span class="font-mono text-[#00D4FF]">{move || sensitivity.get()}</span>
                        </label>

                        <button
                            type="button"
                            class="rounded-lg border border-white/15 bg-white/5 px-3 py-1.5 text-xs font-bold text-slate-200 hover:border-[#00D4FF]/50"
                            on:click=move |_| show_controls.update(|v| *v = !*v)
                        >
                            {move || if show_controls.get() { "Hide Controls" } else { "Controls" }}
                        </button>

                        <A href="/lobby" attr:class="rounded-lg border border-[#FF6B00]/40 bg-[#FF6B00]/10 px-3 py-1.5 text-xs font-bold text-[#FF6B00] hover:bg-[#FF6B00]/20">
                            "Exit to Lobby"
                        </A>
                    </div>
                </div>

                <Show when=move || show_controls.get()>
                    <div class="gaming-card grid gap-4 rounded-xl p-4 text-xs text-slate-300 sm:grid-cols-2">
                        <div>
                            <div class="mb-1.5 font-extrabold uppercase tracking-wider text-[#00D4FF]">"Desktop Controls"</div>
                            <p>"Click inside the 3D viewport to lock mouse cursor. WASD to move, Shift to Sprint, Space to Jump, Left Mouse to Shoot, Right Mouse to Aim/Zoom, R to Reload, 1–4 to Switch Weapons, Esc to pause."</p>
                        </div>
                        <div>
                            <div class="mb-1.5 font-extrabold uppercase tracking-wider text-[#00FF9D]">"Mobile & Touch Controls"</div>
                            <p>"Use the on-screen left virtual joystick to move, drag the right side of the screen to orbit camera, and tap Jump, Sprint, Aim, Reload, or Fire HUD buttons. Landscape orientation recommended."</p>
                        </div>
                    </div>
                </Show>

                // 3D Viewport Container
                <div class="relative overflow-hidden rounded-2xl border border-[#00D4FF]/25 bg-[#0A0F18] shadow-2xl" style="height: min(76vh, 720px); min-height: 400px;">
                    <canvas
                        id="sba-game-canvas"
                        class="block h-full w-full touch-none outline-none"
                        tabindex="0"
                    ></canvas>

                    <div id="sba-game-status" class="pointer-events-none absolute inset-0 flex flex-col items-center justify-center gap-3 bg-[#070A10]/90 p-6 text-center transition-opacity duration-300">
                        <div class="h-10 w-10 animate-spin rounded-full border-4 border-[#00D4FF]/25 border-t-[#00D4FF]"></div>
                        <div class="text-base font-extrabold tracking-wide text-white">"INITIALIZING BEVY 3D ARENA..."</div>
                        <div id="sba-game-status-detail" class="max-w-md text-xs text-slate-400">
                            "Loading WebAssembly 3D engine & Campus Sector 01 battlefield"
                        </div>
                    </div>
                </div>

                // Dynamic WebAssembly Game Loader (only minimal browser bridge for Bevy WASM module)
                <script type="module">
                    r#"
                    (async () => {
                        const statusEl = document.getElementById('sba-game-status');
                        const detailEl = document.getElementById('sba-game-status-detail');
                        const canvas = document.getElementById('sba-game-canvas');
                        if (!canvas) return;

                        // Check WebGL2 availability before launching engine
                        const gl = canvas.getContext('webgl2');
                        if (!gl) {
                            if (detailEl) {
                                detailEl.textContent = 'WebGL2 is unavailable on this browser or device. Please enable hardware acceleration or switch to a supported browser.';
                                detailEl.className = 'max-w-md text-xs text-red-300';
                            }
                            return;
                        }

                        try {
                            if (window.__sbaBevyStarted) {
                                if (statusEl) statusEl.style.display = 'none';
                                return;
                            }
                            window.__sbaBevyStarted = true;
                            const mod = await import('/game/sba_game.js');
                            await mod.default();
                            if (statusEl) {
                                statusEl.style.opacity = '0';
                                setTimeout(() => { statusEl.style.display = 'none'; }, 350);
                            }
                        } catch (err) {
                            // Bevy throws a control-flow exception in wasm-bindgen when starting the event loop
                            if (err && String(err).includes('Using exceptions for control flow')) {
                                if (statusEl) {
                                    statusEl.style.opacity = '0';
                                    setTimeout(() => { statusEl.style.display = 'none'; }, 350);
                                }
                            } else {
                                console.error('Failed to start 3D arena:', err);
                                if (detailEl) {
                                    detailEl.textContent = 'Could not load 3D arena WebAssembly bundle (/game/sba_game.js). Run the WASM build script or switch to Low graphics mode.';
                                    detailEl.className = 'max-w-md text-xs text-amber-300';
                                }
                            }
                        }
                    })();
                    "#
                </script>
            </div>
        </div>
    }
}
