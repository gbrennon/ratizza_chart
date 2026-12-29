use std::f64::consts::{PI, TAU};

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols::Marker,
    text::{Line, Span},
    widgets::{
        Block, Borders, List, ListItem, Paragraph,
        canvas::{Canvas, Points},
    },
};

use crate::app::{App, InputField, Slice};

const PALETTE: [Color; 8] = [
    Color::LightBlue,
    Color::LightYellow,
    Color::LightGreen,
    Color::LightMagenta,
    Color::LightCyan,
    Color::LightRed,
    Color::Blue,
    Color::Yellow,
];

pub fn slice_index_at_fraction(slices: &[Slice], fraction: f64) -> Option<usize> {
    let mut cumulative = 0.0;
    for (index, slice) in slices.iter().enumerate() {
        cumulative += slice.percentage / 100.0;
        if fraction < cumulative {
            return Some(index);
        }
    }
    None
}

pub fn draw(frame: &mut Frame, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Percentage(45),
            Constraint::Percentage(25),
        ])
        .split(frame.area());

    draw_form(frame, app, layout[0]);
    draw_pizza(frame, app, layout[1]);
    draw_legend(frame, app, layout[2]);
}

fn draw_form(frame: &mut Frame, app: &App, area: Rect) {
    let focused = |field| {
        if app.focused_field == field {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        }
    };
    let form = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(4),
            Constraint::Length(3),
        ])
        .split(area);

    frame.render_widget(
        Paragraph::new(app.label_input.as_str())
            .block(Block::default().borders(Borders::ALL).title("Label"))
            .style(focused(InputField::Label)),
        form[0],
    );
    frame.render_widget(
        Paragraph::new(app.percentage_input.as_str())
            .block(Block::default().borders(Borders::ALL).title("Percentage"))
            .style(focused(InputField::Percentage)),
        form[1],
    );
    frame.render_widget(
        Paragraph::new(vec![
            Line::from("Enter: add slice"),
            Line::from("Tab: switch field"),
            Line::from("↑/↓: select  Ctrl-E: edit  Ctrl-D: delete"),
            Line::from("Ctrl-Q / Esc: quit"),
        ])
        .block(Block::default().borders(Borders::ALL).title("Controls")),
        form[2],
    );
    frame.render_widget(
        Paragraph::new(app.status.as_str())
            .block(Block::default().borders(Borders::ALL).title("Status"))
            .style(Style::default().fg(Color::LightRed)),
        form[3],
    );
}

fn draw_pizza(frame: &mut Frame, app: &App, area: Rect) {
    let slices = app.slices.clone();
    let canvas = Canvas::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!("Pizza ({:.1}%)", app.total_percentage())),
        )
        .marker(Marker::Block)
        .x_bounds([-1.0, 1.0])
        .y_bounds([-1.0, 1.0])
        .paint(move |ctx| {
            let mut points: Vec<Vec<(f64, f64)>> = vec![Vec::new(); slices.len() + 1];
            let samples_x = 90;
            let samples_y = 45;
            for y in 0..samples_y {
                for x in 0..samples_x {
                    let px = (x as f64 / (samples_x - 1) as f64) * 2.0 - 1.0;
                    let py = 1.0 - (y as f64 / (samples_y - 1) as f64) * 2.0;
                    if px * px + py * py > 1.0 {
                        continue;
                    }
                    let angle = py.atan2(px);
                    let fraction = ((PI / 2.0 - angle).rem_euclid(TAU)) / TAU;
                    let index = slice_index_at_fraction(&slices, fraction).unwrap_or(slices.len());
                    points[index].push((px, py));
                }
            }
            for (index, coords) in points.iter().enumerate() {
                let color = if index < slices.len() {
                    PALETTE[index % PALETTE.len()]
                } else {
                    Color::DarkGray
                };
                ctx.draw(&Points { coords, color });
            }
        });
    frame.render_widget(canvas, area);
}

fn draw_legend(frame: &mut Frame, app: &App, area: Rect) {
    let mut entries = Vec::with_capacity(app.slices.len() + 1);
    for (index, slice) in app.slices.iter().enumerate() {
        let marker = if index == app.selected { "▶" } else { " " };
        entries.push(ListItem::new(Line::from(vec![
            Span::styled(format!("{marker} "), Style::default().fg(Color::Yellow)),
            Span::styled("■ ", Style::default().fg(PALETTE[index % PALETTE.len()])),
            Span::raw(format!("{} ({:.1}%)", slice.label, slice.percentage)),
        ])));
    }
    if app.unfilled_percentage() > 0.000_001 {
        entries.push(ListItem::new(Line::from(vec![
            Span::raw("  "),
            Span::styled("■ ", Style::default().fg(Color::DarkGray)),
            Span::raw(format!("Unfilled ({:.1}%)", app.unfilled_percentage())),
        ])));
    }
    frame.render_widget(
        List::new(entries).block(Block::default().borders(Borders::ALL).title("Legend")),
        area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Slice;

    #[test]
    fn angle_maps_to_slice_or_unfilled_gap() {
        let slices = vec![Slice::new("A", 25.0), Slice::new("B", 25.0)];
        assert_eq!(slice_index_at_fraction(&slices, 0.10), Some(0));
        assert_eq!(slice_index_at_fraction(&slices, 0.35), Some(1));
        assert_eq!(slice_index_at_fraction(&slices, 0.60), None);
    }
}
