use crate::components::icons::{IconExpand, IconX};
use leptos::prelude::*;
use viz_core::engine::strip::CellStripScene;

const STRIP_W: f64 = 600.0;
const STRIP_H: f64 = 128.0;
const PAD_X: f64 = 24.0;
const CELL_Y: f64 = 42.0;
const CELL_H: f64 = 48.0;

#[component]
pub fn CellStrip(scene: Signal<CellStripScene>, aria_label: &'static str) -> impl IntoView {
    let expanded = RwSignal::new(false);

    view! {
        <div class=move || {
            if expanded.get() {
                "svg-stage-wrap svg-stage-wrap-expanded"
            } else {
                "svg-stage-wrap"
            }
        }>
            <div class="stage-zoom-bar">
                <button
                    type="button"
                    class="stage-expand-btn"
                    aria-label=move || if expanded.get() { "Close expanded view" } else { "Expand view" }
                    aria-expanded=move || if expanded.get() { "true" } else { "false" }
                    on:click=move |_| expanded.update(|v| *v = !*v)
                >
                    {move || {
                        if expanded.get() {
                            view! { <IconX /> }.into_any()
                        } else {
                            view! { <IconExpand /> }.into_any()
                        }
                    }}
                </button>
            </div>
            <svg
                class="strip-svg"
                viewBox=format!("0 0 {STRIP_W:.0} {STRIP_H:.0}")
                role="img"
                aria-label=aria_label
            >
                {move || {
                    let s = scene.get();
                    let n = s.cells.len();
                    if n == 0 {
                        return view! { <g /> }.into_any();
                    }
                    let usable_w = STRIP_W - PAD_X * 2.0;
                    let slot_w = usable_w / (n as f64);
                    let gap = (slot_w * 0.16).clamp(4.0, 10.0);
                    let cell_w = (slot_w - gap).max(20.0);
                    let slot_x = |idx: usize| PAD_X + (idx as f64) * slot_w + gap * 0.5;

                    let window_rect = s.active_window.map(|(lo, hi)| {
                        let rx = PAD_X + (lo as f64) * slot_w - 2.0;
                        let rw = ((hi.saturating_sub(lo) + 1) as f64) * slot_w + 4.0;
                        view! {
                            <rect
                                class="range-highlight"
                                x=format!("{rx:.2}")
                                y=format!("{:.2}", CELL_Y - 6.0)
                                width=format!("{rw:.2}")
                                height=format!("{:.2}", CELL_H + 12.0)
                                rx="10"
                            />
                        }
                    });

                    let cells = s
                        .cells
                        .iter()
                        .map(|cell| {
                            let x = slot_x(cell.index);
                            let cx = x + cell_w * 0.5;
                            let cls = format!("strip-cell {}", cell.tone.css_class());
                            view! {
                                <g class=cls>
                                    <rect
                                        x=format!("{x:.2}")
                                        y=format!("{CELL_Y:.2}")
                                        width=format!("{cell_w:.2}")
                                        height=format!("{CELL_H:.2}")
                                        rx="8"
                                    />
                                    <text
                                        class="strip-cell-value"
                                        x=format!("{cx:.2}")
                                        y=format!("{:.2}", CELL_Y + 29.0)
                                        text-anchor="middle"
                                    >
                                        {cell.value.clone()}
                                    </text>
                                    <text
                                        class="bar-index-label"
                                        x=format!("{cx:.2}")
                                        y=format!("{:.2}", CELL_Y + CELL_H + 20.0)
                                        text-anchor="middle"
                                    >
                                        {cell.index.to_string()}
                                    </text>
                                </g>
                            }
                        })
                        .collect_view();

                    let pointers = s
                        .pointers
                        .iter()
                        .map(|ptr| {
                            let cx = slot_x(ptr.index) + cell_w * 0.5;
                            let cls = format!("strip-pointer {}", ptr.tone.css_class());
                            view! {
                                <g class=cls transform=format!("translate({cx:.2}, 22)")>
                                    <rect x="-18" y="-12" width="36" height="20" rx="6" />
                                    <text y="2" text-anchor="middle">{ptr.label}</text>
                                </g>
                            }
                        })
                        .collect_view();

                    view! {
                        <g>
                            {window_rect}
                            {cells}
                            {pointers}
                        </g>
                    }
                    .into_any()
                }}
            </svg>
        </div>
    }
}
