//! The playing cover as a movable overlay inside the main window.

use egui::{Context, Id, Pos2, Rect, Response, Sense, Ui, Vec2, pos2, vec2};

use crate::app::App;
use crate::i18n::gettext;
use crate::model::Action;
use crate::theme::{self, Icon, Palette};

pub(crate) const DEFAULT_SIZE: [f32; 2] = [360.0, 360.0];
const MIN_SIZE: f32 = 120.0;

pub(crate) fn usable_size(size: Option<[f32; 2]>) -> Option<[f32; 2]> {
    size.filter(|size| size.iter().all(|side| (MIN_SIZE..=16_384.0).contains(side)))
}

fn fit(bounds: Rect, position: Pos2, side: f32, minimum: f32) -> Rect {
    let maximum = bounds.width().min(bounds.height()).max(0.0);
    let size = Vec2::splat(side.clamp(minimum.min(maximum), maximum));
    Rect::from_min_size(position.clamp(bounds.min, bounds.max - size), size)
}

pub(super) fn show(app: &mut App, ctx: &Context, bounds: Rect) {
    let Some(size) = app.floating_art else {
        return;
    };
    if bounds.width().min(bounds.height()) < 36.0 {
        return;
    }
    let zoom = ctx.zoom_factor();
    let side = size[0] / zoom;
    let minimum = MIN_SIZE / zoom;
    let id = Id::unique("floating-album-cover");
    let position_id = id.with("position");
    let position = ctx
        .data(|data| data.get_temp::<Pos2>(position_id))
        .unwrap_or(bounds.left_bottom() + vec2(12.0, -side - theme::PLAYER_BAR_HEIGHT - 12.0));
    let rect = fit(bounds, position, side, minimum);
    let mut next = rect.min;
    egui::Area::new(id)
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .show(ctx, |ui| {
            ui.set_clip_rect(bounds);
            let (rect, _) = ui.allocate_exact_size(rect.size(), Sense::hover());
            paint_cover(app, ui, rect);
            let art = ui
                .interact(rect, id.with("cover-drag"), Sense::drag())
                .on_hover_and_drag_cursor(egui::CursorIcon::Grab);
            if art.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
            let corner =
                Rect::from_min_size(rect.right_bottom() - Vec2::splat(24.0), Vec2::splat(24.0));
            let resize = ui
                .interact(corner, id.with("resize"), Sense::drag())
                .on_hover_and_drag_cursor(egui::CursorIcon::ResizeNwSe);
            paint_resize_handle(ui, &app.palette, corner);
            let dock = Rect::from_center_size(
                pos2(rect.right() - 16.0, rect.top() + 16.0),
                Vec2::splat(22.0),
            );
            if button(
                ui,
                &app.palette,
                dock,
                Icon::PanelLeft,
                "floating-cover-dock",
                &gettext(app.locale, "Return to sidebar"),
            )
            .clicked()
            {
                app.actions.push(Action::SetFloatingArt(false));
            }
            if art.dragged() {
                next = fit(bounds, rect.min + art.drag_delta(), side, minimum).min;
            }
            if resize.dragged() {
                let delta = resize.drag_delta();
                let change = if delta.x.abs() > delta.y.abs() {
                    delta.x
                } else {
                    delta.y
                };
                let resized = fit(bounds, rect.min, rect.width() + change, minimum);
                let logical_side = (resized.width() * zoom).round();
                if resized.size() != rect.size() && logical_side >= MIN_SIZE {
                    next = resized.min;
                    app.actions
                        .push(Action::RememberFloatingArtSize([logical_side; 2]));
                    ctx.request_repaint();
                }
            }
        });
    if next != position {
        ctx.data_mut(|data| data.insert_temp(position_id, next));
    }
    if next != rect.min {
        ctx.request_repaint();
    }
}

fn paint_resize_handle(ui: &Ui, palette: &Palette, corner: Rect) {
    ui.painter()
        .circle_filled(corner.center(), 10.0, palette.panel);
    for offset in [0.0, 4.0, 8.0] {
        let start = corner.center() + vec2(offset - 5.0, 5.0);
        let end = corner.center() + vec2(5.0, offset - 5.0);
        ui.painter()
            .line_segment([start, end], egui::Stroke::new(1.0, palette.text));
    }
}

fn paint_cover(app: &App, ui: &Ui, rect: Rect) {
    ui.painter().rect_filled(rect, 0.0, app.palette.window);
    let now = app.now_playing();
    let art = now
        .as_ref()
        .and_then(|now| now.art_url.as_deref().or(now.art_small.as_deref()));
    super::widgets::playing_cover(
        ui,
        &app.palette,
        app.backend.art(),
        "floating-art",
        art,
        rect,
        6.0,
    );
}

pub(super) fn button(
    ui: &Ui,
    palette: &Palette,
    rect: Rect,
    icon: Icon,
    id: &str,
    label: &str,
) -> Response {
    ui.painter().circle_filled(
        rect.center(),
        rect.width() / 2.0,
        palette.panel.gamma_multiply(0.9),
    );
    theme::icon_button_in_cell(
        ui,
        Id::unique(id),
        rect,
        icon,
        14.0,
        palette.text,
        palette.text,
        false,
        label,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floating_cover_stays_inside_the_window_at_its_edges() {
        let bounds = Rect::from_min_size(pos2(0.0, 40.0), vec2(640.0, 420.0));
        let rect = fit(bounds, pos2(900.0, -20.0), 240.0, MIN_SIZE);
        assert_eq!(rect.min, pos2(400.0, 40.0));
        assert_eq!(rect.size(), Vec2::splat(240.0));
        let grown = fit(bounds, pos2(400.0, 400.0), 800.0, MIN_SIZE);
        assert!(bounds.contains_rect(grown));
        assert_eq!(grown.size(), Vec2::splat(420.0));
    }
}
