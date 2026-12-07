use crate::theme::{
    ACCENT_AMBER, ACCENT_BLUE, ACCENT_GREEN, ACCENT_PURPLE, ACCENT_RED, BG_CANVAS, BG_ELEVATED,
    BORDER_HAIRLINE, TEXT_MUTED, TEXT_PRIMARY,
};
use gitrutero_core::{CommitNode, TrafficDay};
use iced::mouse;
use iced::widget::canvas::{self, event, Event, Frame, Path, Stroke, Text};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme};

pub fn ease_out_cubic(t: f32) -> f32 {
    let clamped = t.clamp(0.0, 1.0);
    1.0 - (1.0 - clamped).powi(3)
}

/// Dual-series animated & interactive Traffic & Clones chart showing GitHub's 14-day cutoff
/// vs. GitRutero's permanently archived local history.
pub struct TrafficChartProgram<Message> {
    pub series: Vec<TrafficDay>,
    pub reveal_progress: f32,
    pub anim_clock: f32,
    pub selected_date: Option<String>,
    pub is_preview_data: bool,
    pub on_select_day: fn(String) -> Message,
}

impl<Message> canvas::Program<Message> for TrafficChartProgram<Message> {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (event::Status, Option<Message>) {
        let n = self.series.len();
        if n < 2 {
            return (event::Status::Ignored, None);
        }
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
            if let Some(pos) = cursor.position_in(bounds) {
                let pad_l = 40.0;
                let pad_r = 16.0;
                let plot_w = (bounds.width - pad_l - pad_r).max(10.0);
                if pos.x >= pad_l && pos.x <= bounds.width - pad_r {
                    let ratio = ((pos.x - pad_l) / plot_w).clamp(0.0, 1.0);
                    let idx = (ratio * (n - 1) as f32).round() as usize;
                    if let Some(day) = self.series.get(idx) {
                        return (
                            event::Status::Captured,
                            Some((self.on_select_day)(day.date.clone())),
                        );
                    }
                }
            }
        }
        (event::Status::Ignored, None)
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if self.series.len() >= 2 && cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let h = bounds.height;
        let pad_l = 40.0;
        let pad_r = 16.0;
        let pad_t = 24.0;
        let pad_b = 26.0;
        let plot_w = (w - pad_l - pad_r).max(10.0);
        let plot_h = (h - pad_t - pad_b).max(10.0);

        if self.series.len() < 2 {
            frame.fill_text(Text {
                content: "Sign in & sync repos to populate Traffic & Clones history".into(),
                position: Point::new(pad_l, h * 0.45),
                color: TEXT_MUTED,
                size: 13.0.into(),
                ..Default::default()
            });
            return vec![frame.into_geometry()];
        }

        let max_v = self
            .series
            .iter()
            .map(|d| d.views.max(d.clones))
            .max()
            .unwrap_or(10)
            .max(10) as f32
            * 1.18;

        for step in 0..=3 {
            let y = pad_t + (step as f32 / 3.0) * plot_h;
            let line = Path::line(Point::new(pad_l, y), Point::new(w - pad_r, y));
            frame.stroke(&line, Stroke::default().with_color(BORDER_HAIRLINE).with_width(1.0));
        }

        let eased = ease_out_cubic(self.reveal_progress);
        let n = self.series.len();
        let exact_pos = ((n - 1) as f32) * eased;
        let visible_count = (exact_pos.ceil() as usize + 1).clamp(2, n);

        // 14-day GitHub boundary marker when series exceeds 14 days
        if n > 14 {
            let cutoff_idx = n - 14;
            let cx = pad_l + (cutoff_idx as f32 / (n - 1) as f32) * plot_w;
            frame.fill_rectangle(
                Point::new(pad_l, pad_t),
                Size::new((cx - pad_l).max(0.0), plot_h),
                Color::from_rgba(0.184, 0.506, 0.969, 0.08),
            );
            let cutoff_line = Path::line(Point::new(cx, pad_t), Point::new(cx, pad_t + plot_h));
            frame.stroke(&cutoff_line, Stroke::default().with_color(ACCENT_AMBER).with_width(1.5));
            frame.fill_text(Text {
                content: "Saved Locally (>14d)".into(),
                position: Point::new(pad_l + 6.0, pad_t + 3.0),
                color: TEXT_MUTED,
                size: 11.0.into(),
                ..Default::default()
            });
            frame.fill_text(Text {
                content: "GitHub 14d Window".into(),
                position: Point::new(cx + 6.0, pad_t + 3.0),
                color: ACCENT_AMBER,
                size: 11.0.into(),
                ..Default::default()
            });
        }

        let point_for = |i: usize, val: u64| -> Point {
            let x = pad_l + (i as f32 / (n - 1) as f32) * plot_w;
            let y = pad_t + (1.0 - (val as f32 * eased / max_v)) * plot_h;
            Point::new(x, y)
        };

        // Translucent area under Views curve
        let base_y = pad_t + plot_h;
        let views_area = Path::new(|b| {
            let first = point_for(0, self.series[0].views);
            b.move_to(Point::new(first.x, base_y));
            for (i, d) in self.series.iter().take(visible_count).enumerate() {
                b.line_to(point_for(i, d.views));
            }
            let last_i = visible_count - 1;
            let last = point_for(last_i, self.series[last_i].views);
            b.line_to(Point::new(last.x, base_y));
            b.close();
        });
        frame.fill(&views_area, Color::from_rgba(0.184, 0.506, 0.969, 0.14));

        // Translucent area under Clones curve
        let clones_area = Path::new(|b| {
            let first = point_for(0, self.series[0].clones);
            b.move_to(Point::new(first.x, base_y));
            for (i, d) in self.series.iter().take(visible_count).enumerate() {
                b.line_to(point_for(i, d.clones));
            }
            let last_i = visible_count - 1;
            let last = point_for(last_i, self.series[last_i].clones);
            b.line_to(Point::new(last.x, base_y));
            b.close();
        });
        frame.fill(&clones_area, Color::from_rgba(0.180, 0.627, 0.263, 0.16));

        // Views & Clones strokes
        let views_path = Path::new(|b| {
            for (i, d) in self.series.iter().take(visible_count).enumerate() {
                let p = point_for(i, d.views);
                if i == 0 {
                    b.move_to(p);
                } else {
                    b.line_to(p);
                }
            }
        });
        frame.stroke(&views_path, Stroke::default().with_color(ACCENT_BLUE).with_width(2.5));

        let clones_path = Path::new(|b| {
            for (i, d) in self.series.iter().take(visible_count).enumerate() {
                let p = point_for(i, d.clones);
                if i == 0 {
                    b.move_to(p);
                } else {
                    b.line_to(p);
                }
            }
        });
        frame.stroke(&clones_path, Stroke::default().with_color(ACCENT_GREEN).with_width(2.5));

        // Live pulsing endpoint on latest day
        if visible_count == n {
            let latest = &self.series[n - 1];
            let lp = point_for(n - 1, latest.views);
            let pulse = 0.5 + 0.5 * (self.anim_clock * 3.2).sin();
            frame.fill(
                &Path::circle(lp, 6.0 + pulse * 4.5),
                Color::from_rgba(0.184, 0.506, 0.969, 0.25 * (1.0 - pulse * 0.6)),
            );
            frame.fill(&Path::circle(lp, 4.0), ACCENT_BLUE);
        }

        // Hover crosshair & tooltip pill
        if let Some(pos) = cursor.position_in(bounds) {
            if pos.x >= pad_l && pos.x <= w - pad_r {
                let ratio = ((pos.x - pad_l) / plot_w).clamp(0.0, 1.0);
                let idx = (ratio * (n - 1) as f32).round() as usize;
                if let Some(day) = self.series.get(idx) {
                    let vp = point_for(idx, day.views);
                    let cp = point_for(idx, day.clones);
                    frame.stroke(
                        &Path::line(Point::new(vp.x, pad_t), Point::new(vp.x, pad_t + plot_h)),
                        Stroke::default().with_color(TEXT_MUTED).with_width(1.2),
                    );
                    frame.fill(
                        &Path::circle(vp, 8.0),
                        Color::from_rgba(0.184, 0.506, 0.969, 0.28),
                    );
                    frame.fill(&Path::circle(vp, 4.5), ACCENT_BLUE);
                    frame.fill(
                        &Path::circle(cp, 8.0),
                        Color::from_rgba(0.180, 0.627, 0.263, 0.28),
                    );
                    frame.fill(&Path::circle(cp, 4.5), ACCENT_GREEN);

                    let box_w = 215.0;
                    let box_x = (vp.x - box_w * 0.5).clamp(pad_l, w - box_w - 6.0);
                    frame.fill_rectangle(
                        Point::new(box_x, h - 22.0),
                        Size::new(box_w, 19.0),
                        BG_ELEVATED,
                    );
                    frame.fill_text(Text {
                        content: format!(
                            "{} • {} views • {} clones",
                            day.date, day.views, day.clones
                        ),
                        position: Point::new(box_x + 8.0, h - 19.0),
                        color: TEXT_PRIMARY,
                        size: 11.5.into(),
                        ..Default::default()
                    });
                }
            }
        } else if let Some(ref sel) = self.selected_date {
            if let Some(idx) = self.series.iter().position(|d| &d.date == sel) {
                let vp = point_for(idx, self.series[idx].views);
                frame.fill(&Path::circle(vp, 5.0), ACCENT_AMBER);
            }
        }

        if self.is_preview_data {
            frame.fill_text(Text {
                content: "Preview Curve (Sign in to stream live GitHub views/clones)".into(),
                position: Point::new(pad_l + 6.0, h - 18.0),
                color: TEXT_MUTED,
                size: 11.0.into(),
                ..Default::default()
            });
        }

        vec![frame.into_geometry()]
    }
}

/// Interactive Metro Commit Graph Canvas with hover highlight, click selection, and pulsing Blast-Radius preview.
pub struct MetroGraphProgram<Message> {
    pub commits: Vec<CommitNode>,
    pub selected_sha: Option<String>,
    pub blast_preview: bool,
    pub reveal_progress: f32,
    pub anim_clock: f32,
    pub on_select_commit: fn(String) -> Message,
}

impl<Message> canvas::Program<Message> for MetroGraphProgram<Message> {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (event::Status, Option<Message>) {
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
            if let Some(pos) = cursor.position_in(bounds) {
                let row_h = 38.0;
                if pos.y >= 4.0 {
                    let idx = ((pos.y - 4.0) / row_h).floor() as usize;
                    if let Some(c) = self.commits.get(idx) {
                        if idx < 14 {
                            return (
                                event::Status::Captured,
                                Some((self.on_select_commit)(c.sha.clone())),
                            );
                        }
                    }
                }
            }
        }
        (event::Status::Ignored, None)
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if let Some(pos) = cursor.position_in(bounds) {
            let idx = ((pos.y - 4.0) / 38.0).floor() as isize;
            if idx >= 0 && (idx as usize) < self.commits.len().min(14) {
                return mouse::Interaction::Pointer;
            }
        }
        mouse::Interaction::default()
    }

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let row_h = 38.0;
        let lane_colors = [
            ACCENT_BLUE,
            ACCENT_PURPLE,
            ACCENT_GREEN,
            ACCENT_AMBER,
            ACCENT_RED,
        ];

        let eased = ease_out_cubic(self.reveal_progress);
        let max_rows = self.commits.len().min(14);
        let visible_rows = ((max_rows as f32) * eased).ceil().max(1.0) as usize;
        let hover_idx = cursor.position_in(bounds).and_then(|pos| {
            let idx = ((pos.y - 4.0) / row_h).floor() as isize;
            if idx >= 0 && (idx as usize) < max_rows {
                Some(idx as usize)
            } else {
                None
            }
        });

        let pulse = 0.5 + 0.5 * (self.anim_clock * 3.5).sin();

        for (idx, commit) in self.commits.iter().take(visible_rows.min(max_rows)).enumerate() {
            let y = 22.0 + idx as f32 * row_h;
            let x = 22.0 + commit.lane as f32 * 18.0;
            let is_selected = self.selected_sha.as_deref() == Some(commit.sha.as_str());
            let is_hovered = hover_idx == Some(idx);

            if is_selected || is_hovered {
                frame.fill_rectangle(
                    Point::new(4.0, y - 16.0),
                    Size::new((bounds.width - 8.0).max(10.0), 32.0),
                    if is_selected {
                        Color::from_rgba(0.184, 0.506, 0.969, 0.14)
                    } else {
                        BG_ELEVATED
                    },
                );
            }

            let color = if self.blast_preview && idx < 2 {
                ACCENT_AMBER
            } else {
                lane_colors[commit.lane % lane_colors.len()]
            };

            if idx + 1 < visible_rows.min(max_rows) {
                let next_lane = self.commits[idx + 1].lane;
                let nx = 22.0 + next_lane as f32 * 18.0;
                let ny = 22.0 + (idx + 1) as f32 * row_h;
                let curve = Path::new(|b| {
                    b.move_to(Point::new(x, y));
                    b.bezier_curve_to(
                        Point::new(x, y + row_h * 0.55),
                        Point::new(nx, ny - row_h * 0.55),
                        Point::new(nx, ny),
                    );
                });
                frame.stroke(&curve, Stroke::default().with_color(color).with_width(2.0));
            }

            if self.blast_preview && idx < 2 {
                // Pulsing ghost target ring for Blast Radius dry-run
                frame.fill(
                    &Path::circle(Point::new(x + 28.0, y), 6.0 + pulse * 3.5),
                    Color::from_rgba(0.824, 0.600, 0.133, 0.30),
                );
                let arrow = Path::line(Point::new(x + 6.0, y), Point::new(x + 22.0, y));
                frame.stroke(&arrow, Stroke::default().with_color(ACCENT_AMBER).with_width(1.5));
            }

            if is_selected {
                frame.fill(
                    &Path::circle(Point::new(x, y), 10.0),
                    Color::from_rgba(color.r, color.g, color.b, 0.28),
                );
            }
            frame.fill(&Path::circle(Point::new(x, y), 5.5), color);

            if idx == 0 {
                frame.stroke(
                    &Path::circle(Point::new(x, y), 7.5 + pulse * 2.5),
                    Stroke::default()
                        .with_color(Color::from_rgba(0.184, 0.506, 0.969, 0.65))
                        .with_width(1.5),
                );
            }

            let label_x = 128.0;
            let msg: String = commit.message.chars().take(50).collect();
            frame.fill_text(Text {
                content: msg,
                position: Point::new(label_x, y - 8.0),
                color: TEXT_PRIMARY,
                size: 13.0.into(),
                ..Default::default()
            });

            let meta = format!("{}  •  {}", commit.short_sha, commit.relative_time);
            frame.fill_text(Text {
                content: meta,
                position: Point::new((bounds.width - 175.0).max(label_x + 260.0), y - 7.0),
                color: TEXT_MUTED,
                size: 11.5.into(),
                ..Default::default()
            });
        }

        if self.commits.is_empty() {
            frame.fill_text(Text {
                content: "Open a Git repository to view its live Metro Commit Graph".into(),
                position: Point::new(20.0, 24.0),
                color: TEXT_MUTED,
                size: 13.0.into(),
                ..Default::default()
            });
        }

        vec![frame.into_geometry()]
    }
}

/// Interactive Activity Heatmap Canvas with hover highlight, tooltip, and click-to-filter day.
pub struct HeatmapProgram<Message> {
    pub counts: Vec<u32>,
    pub reveal_progress: f32,
    pub selected_cell: Option<usize>,
    pub anim_clock: f32,
    pub on_select_cell: fn(usize, u32) -> Message,
}

impl<Message> HeatmapProgram<Message> {
    fn hit_test(&self, bounds: Rectangle, pos: Point) -> Option<usize> {
        let cols = 14usize;
        let rows = 4usize;
        let gap = 5.0;
        let cell_w = ((bounds.width - gap * (cols as f32 - 1.0)) / cols as f32).clamp(10.0, 28.0);
        let cell_h = ((bounds.height - 20.0 - gap * (rows as f32 - 1.0)) / rows as f32).clamp(10.0, 20.0);
        let c = (pos.x / (cell_w + gap)).floor() as isize;
        let r = (pos.y / (cell_h + gap)).floor() as isize;
        if c >= 0 && c < cols as isize && r >= 0 && r < rows as isize {
            Some((c as usize) * rows + (r as usize))
        } else {
            None
        }
    }
}

impl<Message> canvas::Program<Message> for HeatmapProgram<Message> {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (event::Status, Option<Message>) {
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
            if let Some(pos) = cursor.position_in(bounds) {
                if let Some(idx) = self.hit_test(bounds, pos) {
                    let count = self.counts.get(idx).copied().unwrap_or(0);
                    return (
                        event::Status::Captured,
                        Some((self.on_select_cell)(idx, count)),
                    );
                }
            }
        }
        (event::Status::Ignored, None)
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if let Some(pos) = cursor.position_in(bounds) {
            if self.hit_test(bounds, pos).is_some() {
                return mouse::Interaction::Pointer;
            }
        }
        mouse::Interaction::default()
    }

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let cols = 14usize;
        let rows = 4usize;
        let gap = 5.0;
        let cell_w = ((bounds.width - gap * (cols as f32 - 1.0)) / cols as f32).clamp(10.0, 28.0);
        let cell_h = ((bounds.height - 20.0 - gap * (rows as f32 - 1.0)) / rows as f32).clamp(10.0, 20.0);
        let total = cols * rows;
        let eased = ease_out_cubic(self.reveal_progress);
        let limit = ((total as f32) * eased.clamp(0.15, 1.0)).ceil() as usize;

        let hovered = cursor
            .position_in(bounds)
            .and_then(|pos| self.hit_test(bounds, pos));

        for i in 0..total.min(limit) {
            let c = i / rows;
            let r = i % rows;
            let x = c as f32 * (cell_w + gap);
            let y = r as f32 * (cell_h + gap);
            let val = self.counts.get(i).copied().unwrap_or(0);
            let color = match val {
                0 => BG_ELEVATED,
                1..=2 => Color::from_rgba(0.184, 0.506, 0.969, 0.30),
                3..=5 => Color::from_rgba(0.184, 0.506, 0.969, 0.55),
                6..=9 => Color::from_rgba(0.184, 0.506, 0.969, 0.80),
                _ => ACCENT_BLUE,
            };
            frame.fill_rectangle(Point::new(x, y), Size::new(cell_w, cell_h), color);

            if self.selected_cell == Some(i) {
                frame.stroke(
                    &Path::rectangle(Point::new(x - 1.0, y - 1.0), Size::new(cell_w + 2.0, cell_h + 2.0)),
                    Stroke::default().with_color(ACCENT_AMBER).with_width(2.0),
                );
            } else if hovered == Some(i) {
                frame.stroke(
                    &Path::rectangle(Point::new(x - 1.0, y - 1.0), Size::new(cell_w + 2.0, cell_h + 2.0)),
                    Stroke::default().with_color(TEXT_PRIMARY).with_width(1.5),
                );
            }

            if i == total - 1 {
                let pulse = 0.45 + 0.45 * (self.anim_clock * 3.0).sin();
                frame.stroke(
                    &Path::rectangle(Point::new(x, y), Size::new(cell_w, cell_h)),
                    Stroke::default()
                        .with_color(Color::from_rgba(0.180, 0.627, 0.263, pulse))
                        .with_width(1.5),
                );
            }
        }

        let hint = if let Some(idx) = hovered {
            let val = self.counts.get(idx).copied().unwrap_or(0);
            let days_ago = (total - 1).saturating_sub(idx);
            if days_ago == 0 {
                format!("Today: {val} commits (click to filter)")
            } else {
                format!("{days_ago}d ago: {val} commits (click to filter)")
            }
        } else {
            "Hover or click any day cell to inspect commits".into()
        };
        frame.fill_text(Text {
            content: hint,
            position: Point::new(0.0, bounds.height - 15.0),
            color: TEXT_MUTED,
            size: 11.0.into(),
            ..Default::default()
        });

        vec![frame.into_geometry()]
    }
}

/// Animated thin horizontal progress / sparkline bar (original 4-field API, unchanged for app.rs compatibility).
pub struct AnimatedBarProgram {
    pub progress: f32,
    pub color: Color,
    pub indeterminate: bool,
    pub anim_clock: f32,
}

impl<Message> canvas::Program<Message> for AnimatedBarProgram {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), BG_CANVAS);

        if self.indeterminate {
            let bar_w = (bounds.width * 0.28).max(32.0);
            let t = (self.anim_clock * 0.85).fract();
            let x = -bar_w + t * (bounds.width + bar_w);
            frame.fill_rectangle(Point::new(x, 0.0), Size::new(bar_w, bounds.height), self.color);
        } else {
            let fill_w = (bounds.width * self.progress.clamp(0.0, 1.0)).max(0.0);
            frame.fill_rectangle(Point::ORIGIN, Size::new(fill_w, bounds.height), self.color);
        }

        vec![frame.into_geometry()]
    }
}

/// Determinate bar with spring-to-target easing.
/// Use instead of AnimatedBarProgram when you want progress to smoothly converge on a target.
pub struct SpringBarProgram<Message> {
    pub progress: f32,
    pub target_progress: f32,
    pub color: Color,
    pub anim_clock: f32,
    _marker: std::marker::PhantomData<Message>,
}

impl<Message> SpringBarProgram<Message> {
    pub fn new(progress: f32, target_progress: f32, color: Color, anim_clock: f32) -> Self {
        Self {
            progress,
            target_progress,
            color,
            anim_clock,
            _marker: std::marker::PhantomData,
        }
    }
}

impl<Message> canvas::Program<Message> for SpringBarProgram<Message> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), BG_CANVAS);

        let mut progress = self.progress.clamp(0.0, 1.0);
        let target = self.target_progress.clamp(0.0, 1.0);
        if (progress - target).abs() > 0.001 {
            // Critically-damped spring feel: move 15% toward target per frame
            progress += (target - progress) * 0.15;
        }
        let fill_w = (bounds.width * progress).max(0.0);
        frame.fill_rectangle(Point::ORIGIN, Size::new(fill_w, bounds.height), self.color);

        vec![frame.into_geometry()]
    }
}

/// Pulsing circle indicator for "syncing" state on sidebar daemon card.
/// Radius oscillates via anim_clock sine wave.
pub struct PulseProgram<Message> {
    pub anim_clock: f32,
    pub color: Color,
    _marker: std::marker::PhantomData<Message>,
}

impl<Message> canvas::Program<Message> for PulseProgram<Message> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let cx = bounds.width * 0.5;
        let cy = bounds.height * 0.5;
        let base_radius = 6.0;
        let pulse_amp = 3.0;
        let radius = base_radius + pulse_amp * (self.anim_clock * 2.0).sin().abs();
        frame.fill(
            &Path::circle(Point::new(cx, cy), radius),
            self.color,
        );
        vec![frame.into_geometry()]
    }
}

/// Breathing radial glow for command palette backdrop / onboarding card glow.
/// Draws concentric circles with fading alpha to approximate a radial gradient.
pub struct BreathingGlowProgram<Message> {
    pub anim_clock: f32,
    pub color: Color,
    pub rect: Rectangle,
    _marker: std::marker::PhantomData<Message>,
}

impl<Message> canvas::Program<Message> for BreathingGlowProgram<Message> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let cx = self.rect.width * 0.5;
        let cy = self.rect.height * 0.5;
        let max_r = self.rect.width.max(self.rect.height) * 0.75;

        let alpha = 0.6 + 0.4 * (self.anim_clock * 0.7).sin().abs();
        let base_color = Color::from_rgba(self.color.r, self.color.g, self.color.b, 0.15);

        // Draw multiple concentric circles to simulate radial gradient
        for i in 0..6 {
            let r = max_r * (i as f32 + 1.0) / 6.0;
            let a = alpha * (1.0 - (i as f32) * 0.15);
            frame.fill(
                &Path::circle(Point::new(cx, cy), r),
                Color::from_rgba(base_color.r, base_color.g, base_color.b, a),
            );
        }

        vec![frame.into_geometry()]
    }
}

/// Diagonal shimmer sweep across a rect (banner sheen, card hover shimmer).
pub struct ShimmerProgram<Message> {
    pub anim_clock: f32,
    pub color: Color,
    pub rect: Rectangle,
    _marker: std::marker::PhantomData<Message>,
}

impl<Message> canvas::Program<Message> for ShimmerProgram<Message> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = self.rect.width;
        let h = self.rect.height;
        let progress = (self.anim_clock * 0.15) % 1.0;

        // Create a linear gradient diagonal from top-left to bottom-right using absolute points
        let grad = canvas::gradient::Linear::new(Point::new(0.0, 0.0), Point::new(w, h))
            .add_stop((progress - 0.3).max(0.0), Color::from_rgba(self.color.r, self.color.g, self.color.b, 0.0))
            .add_stop(progress, Color::from_rgba(self.color.r, self.color.g, self.color.b, 0.12))
            .add_stop((progress + 0.3).min(1.0), Color::from_rgba(self.color.r, self.color.g, self.color.b, 0.0));

        frame.fill_rectangle(Point::ORIGIN, Size::new(w, h), canvas::Gradient::Linear(grad));
        vec![frame.into_geometry()]
    }
}

/// Returns the spring scale factor for a given normalized time t (0..1)
/// using critically-damped spring approximation (damping=0.8, stiffness=120).
pub fn spring_scale(t: f32) -> f32 {
    crate::theme::spring(t, 0.8, 120.0)
}
