use leptos::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

const SPEEDS: [f64; 5] = [0.25, 0.5, 1.0, 2.0, 4.0];
const BASE_STEP_MS: f64 = 680.0;
const NO_RAF: i32 = -1;

type RafCallbackSlot = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

#[derive(Clone, Copy, Debug)]
pub struct PlayerController {
    pub step_index: RwSignal<usize>,
    pub sub_progress: RwSignal<f64>,
    pub is_playing: RwSignal<bool>,
    pub speed_idx: RwSignal<usize>,
    pub total_steps: Signal<usize>,
    reduced_motion: bool,
}

impl PlayerController {
    #[must_use]
    pub fn new(total_steps: Signal<usize>) -> Self {
        let step_index = RwSignal::new(0usize);
        let sub_progress = RwSignal::new(1.0f64);
        let is_playing = RwSignal::new(false);
        let speed_idx = RwSignal::new(1usize); // 0.5x default
        let reduced_motion = detect_reduced_motion();

        let raf_id = Arc::new(AtomicI32::new(NO_RAF));
        let raf_id_cleanup = Arc::clone(&raf_id);

        on_cleanup(move || {
            cancel_raf(&raf_id_cleanup);
        });

        let raf_id_effect = Arc::clone(&raf_id);
        Effect::new(move |_| {
            let playing = is_playing.get();
            cancel_raf(&raf_id_effect);
            if !playing {
                return;
            }

            let Some(window) = web_sys::window() else {
                is_playing.set(false);
                return;
            };

            let callback_slot: RafCallbackSlot = Rc::new(RefCell::new(None));
            let callback_slot_inner = Rc::clone(&callback_slot);
            let raf_id_loop = Arc::clone(&raf_id_effect);
            let last_ts: Rc<Cell<Option<f64>>> = Rc::new(Cell::new(None));
            let elapsed_progress: Rc<Cell<f64>> = Rc::new(Cell::new(0.0));

            let closure = Closure::wrap(Box::new(move |timestamp: f64| {
                if !is_playing.get_untracked() {
                    raf_id_loop.store(NO_RAF, Ordering::Release);
                    let _ = callback_slot_inner.borrow_mut().take();
                    return;
                }

                let max_index = total_steps.get_untracked().saturating_sub(1);
                let current_step = step_index.get_untracked();
                if current_step >= max_index {
                    sub_progress.set(1.0);
                    is_playing.set(false);
                    raf_id_loop.store(NO_RAF, Ordering::Release);
                    let _ = callback_slot_inner.borrow_mut().take();
                    return;
                }

                let dt = match last_ts.get() {
                    Some(prev) => (timestamp - prev).clamp(0.0, 100.0),
                    None => 16.0,
                };
                last_ts.set(Some(timestamp));

                let speed = SPEEDS
                    .get(speed_idx.get_untracked())
                    .copied()
                    .unwrap_or(0.5);
                let step_duration = BASE_STEP_MS / speed;
                let next_progress = elapsed_progress.get() + (dt / step_duration);

                if next_progress >= 1.0 {
                    let next_step = (current_step + 1).min(max_index);
                    step_index.set(next_step);
                    if next_step >= max_index {
                        elapsed_progress.set(1.0);
                        sub_progress.set(1.0);
                        is_playing.set(false);
                        raf_id_loop.store(NO_RAF, Ordering::Release);
                        let _ = callback_slot_inner.borrow_mut().take();
                        return;
                    }
                    let remainder = next_progress - 1.0;
                    elapsed_progress.set(remainder);
                    sub_progress.set(if reduced_motion { 1.0 } else { remainder });
                } else {
                    elapsed_progress.set(next_progress);
                    sub_progress.set(if reduced_motion { 1.0 } else { next_progress });
                }

                if let Some(win) = web_sys::window() {
                    let borrowed = callback_slot_inner.borrow();
                    if let Some(cb) = borrowed.as_ref() {
                        if let Ok(id) = win.request_animation_frame(cb.as_ref().unchecked_ref()) {
                            raf_id_loop.store(id, Ordering::Release);
                        } else {
                            is_playing.set(false);
                        }
                    }
                }
            }) as Box<dyn FnMut(f64)>);

            if let Ok(id) = window.request_animation_frame(closure.as_ref().unchecked_ref()) {
                raf_id_effect.store(id, Ordering::Release);
                *callback_slot.borrow_mut() = Some(closure);
            } else {
                is_playing.set(false);
            }
        });

        let controller = Self {
            step_index,
            sub_progress,
            is_playing,
            speed_idx,
            total_steps,
            reduced_motion,
        };

        let handle =
            window_event_listener(leptos::ev::keydown, move |ev: web_sys::KeyboardEvent| {
                if ev.meta_key() || ev.ctrl_key() || ev.alt_key() {
                    return;
                }
                if is_editable_target(ev.target()) {
                    return;
                }
                match ev.code().as_str() {
                    "Space" => {
                        ev.prevent_default();
                        controller.toggle_play();
                    }
                    "ArrowLeft" => {
                        controller.step_back();
                    }
                    "ArrowRight" => {
                        controller.step_forward();
                    }
                    "KeyR" => {
                        controller.reset();
                    }
                    _ => {}
                }
            });
        on_cleanup(move || handle.remove());

        controller
    }

    #[must_use]
    pub fn max_index(&self) -> usize {
        self.total_steps.get().saturating_sub(1)
    }

    #[must_use]
    pub fn speed_label(&self) -> &'static str {
        match self.speed_idx.get() {
            0 => "0.25×",
            1 => "0.5×",
            2 => "1×",
            3 => "2×",
            _ => "4×",
        }
    }

    pub fn toggle_play(&self) {
        if self.is_playing.get_untracked() {
            self.pause();
            return;
        }
        let max = self.total_steps.get_untracked().saturating_sub(1);
        if max == 0 {
            return;
        }
        if self.step_index.get_untracked() >= max {
            self.step_index.set(0);
        }
        self.sub_progress
            .set(if self.reduced_motion { 1.0 } else { 0.0 });
        self.is_playing.set(true);
    }

    pub fn pause(&self) {
        self.is_playing.set(false);
        self.sub_progress.set(1.0);
    }

    pub fn reset(&self) {
        self.is_playing.set(false);
        self.step_index.set(0);
        self.sub_progress.set(1.0);
    }

    pub fn step_forward(&self) {
        self.is_playing.set(false);
        let max = self.total_steps.get_untracked().saturating_sub(1);
        let next = (self.step_index.get_untracked() + 1).min(max);
        self.step_index.set(next);
        self.sub_progress.set(1.0);
    }

    pub fn step_back(&self) {
        self.is_playing.set(false);
        let prev = self.step_index.get_untracked().saturating_sub(1);
        self.step_index.set(prev);
        self.sub_progress.set(1.0);
    }

    pub fn seek(&self, target: usize) {
        self.is_playing.set(false);
        let max = self.total_steps.get_untracked().saturating_sub(1);
        self.step_index.set(target.min(max));
        self.sub_progress.set(1.0);
    }

    pub fn cycle_speed(&self) {
        self.speed_idx.update(|idx| {
            *idx = (*idx + 1) % SPEEDS.len();
        });
    }
}

fn cancel_raf(raf_id: &Arc<AtomicI32>) {
    let id = raf_id.swap(NO_RAF, Ordering::AcqRel);
    if id != NO_RAF
        && let Some(window) = web_sys::window()
    {
        let _ = window.cancel_animation_frame(id);
    }
}

fn detect_reduced_motion() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches())
}

fn is_editable_target(target: Option<web_sys::EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    if target.dyn_ref::<web_sys::HtmlInputElement>().is_some()
        || target.dyn_ref::<web_sys::HtmlTextAreaElement>().is_some()
    {
        return true;
    }
    target
        .dyn_ref::<web_sys::Element>()
        .is_some_and(|el| el.tag_name().eq_ignore_ascii_case("select"))
}
