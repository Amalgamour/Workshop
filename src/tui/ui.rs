use super::app::App;
use crate::shop::Status;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(8),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(f.area());

    let title = Paragraph::new(vec![
        Line::from(Span::styled(
            "workstation board  ·  Step 1 (t918u)  ·  levels 0–4  ·  type help",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("shop: {}", app.shop.root.display())),
    ])
    .block(Block::default().borders(Borders::ALL).title("workstation"));
    f.render_widget(title, chunks[0]);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .split(chunks[1]);

    draw_col(f, cols[0], app, Status::Open, "OPEN");
    draw_col(f, cols[1], app, Status::Assigned, "ASSIGNED");
    draw_col(f, cols[2], app, Status::Blocked, "BLOCKED");
    draw_col(f, cols[3], app, Status::Done, "DONE");

    let detail = Paragraph::new(app.detail.clone())
        .wrap(Wrap { trim: false })
        .block(Block::default().borders(Borders::ALL).title("task / level card"));
    f.render_widget(detail, chunks[2]);

    let prompt = Paragraph::new(Line::from(vec![
        Span::styled("workstation> ", Style::default().fg(Color::Yellow)),
        Span::raw(app.input.clone()),
        Span::styled("█", Style::default().fg(Color::Yellow)),
    ]))
    .block(Block::default().borders(Borders::ALL).title("command"));
    f.render_widget(prompt, chunks[3]);

    let status = Paragraph::new(app.status_line.clone()).style(Style::default().fg(Color::Gray));
    f.render_widget(status, chunks[4]);
}

fn draw_col(f: &mut Frame, area: Rect, app: &App, st: Status, title: &str) {
    let items: Vec<ListItem> = app
        .shop
        .by_status(st)
        .into_iter()
        .map(|t| {
            let sel = app.selected.as_deref() == Some(t.id.as_str());
            let line = format!("{} P{} {}", t.id, t.primary, short(&t.title, 22));
            let style = if sel {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(Line::from(Span::styled(line, style)))
        })
        .collect();
    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    f.render_widget(list, area);
}

fn short(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{t}…")
    }
}
