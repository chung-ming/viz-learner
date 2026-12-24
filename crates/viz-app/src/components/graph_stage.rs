use crate::components::icons::{IconExpand, IconX};
use leptos::prelude::*;
use viz_core::engine::graph::{GraphScene, bezier_point};

#[component]
pub fn GraphStage(scene: Signal<GraphScene>, aria_label: &'static str) -> impl IntoView {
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
                class="graph-svg"
                viewBox=move || {
                    scene.with(|s| {
                        let (min_x, min_y, w, h) = s.padded_viewbox(54.0, 26.0, 12.0);
                        format!("{min_x:.0} {min_y:.0} {w:.0} {h:.0}")
                    })
                }
                preserveAspectRatio="xMidYMid meet"
                role="img"
                aria-label=aria_label
            >
                <defs>
                    <marker
                        id="graph-arrow"
                        viewBox="0 0 10 10"
                        refX="8"
                        refY="5"
                        markerWidth="6"
                        markerHeight="6"
                        orient="auto-start-reverse"
                    >
                        <path d="M 0 1 L 9 5 L 0 9 z" class="graph-arrow-head" />
                    </marker>
                </defs>

                {move || {
                    let s = scene.get();

                    let edges = s
                        .edges
                        .iter()
                        .filter_map(|edge| {
                            let (p0, p1, p2) = s.edge_endpoints(edge)?;
                            let path_d = format!(
                                "M {:.2} {:.2} Q {:.2} {:.2} {:.2} {:.2}",
                                p0.x, p0.y, p1.x, p1.y, p2.x, p2.y
                            );
                            let mid = bezier_point(p0, p1, p2, 0.5);
                            let cls = if edge.active {
                                "graph-edge graph-edge-active"
                            } else {
                                "graph-edge"
                            };
                            let label_y = if edge.curve_offset < 0.0 {
                                mid.y - 18.0
                            } else {
                                mid.y + 24.0
                            };
                            let label_view = edge.label.as_ref().map(|text| {
                                view! {
                                    <text
                                        class="graph-edge-label"
                                        x=format!("{:.2}", mid.x)
                                        y=format!("{:.2}", label_y)
                                        text-anchor="middle"
                                    >
                                        {text.clone()}
                                    </text>
                                }
                            });
                            Some(view! {
                                <g>
                                    <path
                                        class=cls
                                        d=path_d
                                        marker-end="url(#graph-arrow)"
                                    />
                                    {label_view}
                                </g>
                            })
                        })
                        .collect_view();

                    let packets = s
                        .packets
                        .iter()
                        .filter_map(|packet| {
                            let pos = s.packet_position(packet)?;
                            let cls = format!("graph-packet {}", packet.tone.css_class());
                            Some(view! {
                                <g
                                    class=cls
                                    transform=format!("translate({:.2}, {:.2})", pos.x, pos.y)
                                >
                                    <rect x="-24" y="-11" width="48" height="22" rx="11" />
                                    <text y="4" text-anchor="middle">{packet.label.clone()}</text>
                                </g>
                            })
                        })
                        .collect_view();

                    let nodes = s
                        .nodes
                        .iter()
                        .map(|node| {
                            let cls = format!("graph-node {}", node.tone.css_class());
                            let sublabel = node.sublabel.as_ref().map(|sub| {
                                view! {
                                    <text
                                        class="graph-node-sublabel"
                                        y="15"
                                        text-anchor="middle"
                                    >
                                        {sub.clone()}
                                    </text>
                                }
                            });
                            let label_y = if node.sublabel.is_some() { "-2" } else { "4" };
                            view! {
                                <g
                                    class=cls
                                    transform=format!("translate({:.2}, {:.2})", node.x, node.y)
                                >
                                    <rect x="-54" y="-26" width="108" height="52" rx="10" />
                                    <text
                                        class="graph-node-label"
                                        y=label_y
                                        text-anchor="middle"
                                    >
                                        {node.label.clone()}
                                    </text>
                                    {sublabel}
                                </g>
                            }
                        })
                        .collect_view();

                    view! {
                        <g>{edges}</g>
                        <g>{packets}</g>
                        <g>{nodes}</g>
                    }
                }}
            </svg>
        </div>
    }
}
