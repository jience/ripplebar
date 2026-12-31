//! Dashboard editing works on the exact ordering drawn at press time. No file
//! paths, calendar titles, weather locations or provider data leave this model.
use super::{Action, Panel, Tools};
use crate::dashboard::Board;

#[cfg(test)]
mod tests;

pub const DWELL: f64 = 0.55;

#[derive(Default)]
pub struct Arrange {
    pub drag: Option<Drag>,
    waiting: Option<(Panel, f64)>,
    pub feedback: Option<(&'static str, f64)>,
}

pub struct Drag {
    original: Vec<Panel>,
    pub source: Panel,
    pub moving: bool,
    pub point: Option<(f64, f64)>,
    origin_page: usize,
    over_since: Option<f64>,
    turned: bool,
}

#[derive(Debug, PartialEq)]
pub enum Drop {
    Click,
    Cancel,
    Save(Panel, String),
}

impl Board {
    pub fn card_at(&self, x: f64, y: f64) -> Option<Panel> {
        self.visible()
            .iter()
            .enumerate()
            .find_map(|(index, &panel)| {
                let (left, top, w, h) = self.rect(index);
                ((left..left + w).contains(&x) && (top..top + h).contains(&y)).then_some(panel)
            })
    }

    pub fn move_card(&self, from: Panel, to: Panel) -> Option<String> {
        if from == to {
            return None;
        }
        let mut panels = self.panels.clone();
        let i = panels.iter().position(|p| *p == from)?;
        let j = panels.iter().position(|p| *p == to)?;
        let item = panels.remove(i);
        panels.insert(j, item);
        Some(
            panels
                .into_iter()
                .map(Panel::key)
                .collect::<Vec<_>>()
                .join(","),
        )
    }

    pub fn shift_card(&self, slot: usize, delta: isize) -> Option<(Panel, String)> {
        let from = *self.visible().get(slot)?;
        let index = (self.page * self.capacity() + slot).checked_add_signed(delta)?;
        let to = *self.panels.get(index)?;
        Some((from, self.move_card(from, to)?))
    }
}

impl Drag {
    pub fn dwell(&self, now: f64) -> Option<f64> {
        self.over_since
            .map(|since| ((now - since) / DWELL).clamp(0., 1.))
    }
    pub fn target(&self, b: &Board) -> Option<Panel> {
        self.point
            .and_then(|(x, y)| b.card_at(x, y))
            .filter(|&p| p != self.source)
    }
}

impl Tools {
    pub fn begin_card(&mut self, panel: Panel, x: f64, y: f64) {
        let board = self.dashboard();
        if self.hub.sharing
            || self.hub.more_cursor.is_some()
            || board.hit(x, y) != Some(Action::Select(panel))
        {
            return;
        }
        self.arrange.drag = Some(Drag {
            original: board.panels,
            source: panel,
            moving: false,
            point: Some((x, y)),
            origin_page: board.page,
            over_since: None,
            turned: false,
        });
    }
    pub fn drag_card(&mut self, point: Option<(f64, f64)>, distance: f64, at: f64) {
        let board = self.dashboard();
        let Some(drag) = self.arrange.drag.as_mut() else {
            return;
        };
        drag.point = point;
        drag.moving |= distance >= 8.;
        if !drag.moving {
            return;
        }
        let pager = point.is_some_and(|(x, y)| board.hit(x, y) == Some(Action::Next));
        if !pager {
            drag.over_since = None;
            drag.turned = false;
        } else if !drag.turned {
            drag.over_since.get_or_insert(at);
        }
    }
    // Request extra frames only during the short dwell over the page switch.
    pub fn update_card_page(&mut self, at: f64) -> bool {
        let Some(drag) = &mut self.arrange.drag else {
            return false;
        };
        let Some(progress) = drag.dwell(at) else {
            return false;
        };
        if progress < 1. {
            return true;
        }
        drag.over_since = None;
        drag.turned = true;
        let board = self.dashboard();
        if board.paged() {
            self.hub.dashboard.page = 1 - board.page;
        }
        false
    }
    pub fn cancel_card(&mut self) {
        if let Some(drag) = self.arrange.drag.take() {
            self.hub.dashboard.page = drag.origin_page;
        }
    }
    pub fn card_still_valid(&self) -> bool {
        self.arrange.drag.as_ref().is_none_or(|d| {
            !self.hub.sharing
                && self.hub.more_cursor.is_none()
                && self.dashboard().panels == d.original
        })
    }
    pub fn finish_card(&mut self, point: Option<(f64, f64)>, distance: f64) -> Drop {
        let Some(drag) = self.arrange.drag.take() else {
            return Drop::Cancel;
        };
        let board = self.dashboard();
        if !self.hub.sharing && self.hub.more_cursor.is_none() && board.panels == drag.original {
            if let Some((x, y)) = point {
                if !drag.moving
                    && distance < 8.
                    && board.hit(x, y) == Some(Action::Select(drag.source))
                {
                    return Drop::Click;
                }
                if drag.moving || distance >= 8. {
                    if let Some(order) = board
                        .card_at(x, y)
                        .and_then(|to| board.move_card(drag.source, to))
                    {
                        return Drop::Save(drag.source, order);
                    }
                }
            }
        }
        self.hub.dashboard.page = drag.origin_page;
        Drop::Cancel
    }
    pub fn feature_key(&self, card: Panel) -> &'static str {
        let d = &self.hub.dashboard;
        if d.layout_key() == "auto" && d.featured_key() == card.key() {
            "auto"
        } else {
            card.key()
        }
    }
    pub fn wait_for_layout(&mut self, card: Panel, at: f64) -> bool {
        if self.hub.sharing || self.arrange.waiting.is_some_and(|(_, until)| at < until) {
            return false;
        }
        self.arrange.waiting = Some((card, at + 2.));
        self.arrange.feedback = None;
        true
    }
    pub fn layout_saved(&mut self, kind: &str, at: f64) {
        let message = match kind {
            "order" => "顺序已保存",
            "feature" => "主卡已更新",
            "error" => "布局未保存",
            _ => return,
        };
        let Some((card, until)) = self.arrange.waiting.take() else {
            return;
        };
        if self.hub.sharing || at >= until {
            return;
        }
        let board = self.dashboard();
        if let Some(i) = board.panels.iter().position(|p| *p == card) {
            self.hub.dashboard.page = i / board.capacity();
            self.hub.cursor = i % board.capacity();
        }
        self.arrange.feedback = Some((message, at + 1.6));
    }
    pub fn expire_layout_message(&mut self, at: f64) -> bool {
        if self.arrange.waiting.is_some_and(|(_, until)| at >= until) {
            self.arrange.waiting = None;
            self.arrange.feedback = Some(("布局未保存", at + 1.6));
            return true;
        }
        if self.arrange.feedback.is_some_and(|(_, until)| at >= until) {
            self.arrange.feedback = None;
            return true;
        }
        false
    }
}
