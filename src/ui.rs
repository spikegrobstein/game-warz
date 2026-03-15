//! Terminal UI rendering and input handling.

use std::error::Error;
use std::io::{self, stdout};
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

use crate::app::{AppState, Side};

/// Number of frames used for the selection transition animation.
const ANIMATION_FRAMES: [u16; 3] = [64, 82, 100];

/// Delay between animation frames after the user makes a selection.
const ANIMATION_FRAME_DELAY: Duration = Duration::from_millis(25);

/// Snapshot of the current matchup used for transient selection feedback.
struct SelectionFeedback {
    /// Name shown in the left pane during the animation.
    left_name: String,
    /// Name shown in the right pane during the animation.
    right_name: String,
    /// Side chosen by the user.
    selected_side: Side,
    /// Number of comparisons already completed before this choice is applied.
    comparisons: u64,
}

/// Data needed to render either the normal matchup screen or an animated selection frame.
struct MatchupView<'a> {
    /// Name shown in the left pane.
    left_name: &'a str,
    /// Name shown in the right pane.
    right_name: &'a str,
    /// Width percentage used by the selected side during animation.
    selected_fill_percentage: u16,
    /// Side currently highlighted, if any.
    selected_side: Option<Side>,
    /// Comparison count shown in the footer.
    comparisons: u64,
}

/// Runs the interactive terminal UI until the user quits.
pub fn run_ui(app: &mut AppState) -> Result<(), Box<dyn Error>> {
    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout());
    let mut terminal = Terminal::new(backend)?;

    let result = run_event_loop(&mut terminal, app);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

/// Processes terminal events and updates application state in response to key presses.
fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut AppState,
) -> Result<(), Box<dyn Error>> {
    loop {
        terminal.draw(|frame| render(frame, app))?;

        if !event::poll(Duration::from_millis(250))? {
            continue;
        }

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match key.code {
                KeyCode::Left => {
                    animate_choice(terminal, app, Side::Left)?;
                    app.choose(Side::Left);
                }
                KeyCode::Right => {
                    animate_choice(terminal, app, Side::Right)?;
                    app.choose(Side::Right);
                }
                KeyCode::Backspace | KeyCode::Delete => {
                    app.undo();
                }
                KeyCode::Esc => app.skip(),
                KeyCode::Char('q') => return Ok(()),
                _ => {}
            }
        }
    }
}

/// Plays a short transition that expands the chosen side before the next matchup appears.
fn animate_choice(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &AppState,
    selected_side: Side,
) -> Result<(), Box<dyn Error>> {
    let feedback = SelectionFeedback {
        left_name: app.left_entry().name.clone(),
        right_name: app.right_entry().name.clone(),
        selected_side,
        comparisons: app.comparisons(),
    };

    for fill_percentage in ANIMATION_FRAMES {
        terminal.draw(|frame| render_selection_feedback(frame, &feedback, fill_percentage))?;
        std::thread::sleep(ANIMATION_FRAME_DELAY);
    }

    Ok(())
}

/// Draws the split-pane interface and status footer for the current matchup.
fn render(frame: &mut ratatui::Frame<'_>, app: &AppState) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(3)])
        .split(frame.area());

    render_matchup(
        frame,
        outer[0],
        outer[1],
        MatchupView {
            left_name: app.left_entry().name.as_str(),
            right_name: app.right_entry().name.as_str(),
            selected_fill_percentage: 50,
            selected_side: None,
            comparisons: app.comparisons(),
        },
    );
}

/// Draws an animated intermediate frame that highlights the user's selected side.
fn render_selection_feedback(
    frame: &mut ratatui::Frame<'_>,
    feedback: &SelectionFeedback,
    fill_percentage: u16,
) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(3)])
        .split(frame.area());

    render_matchup(
        frame,
        outer[0],
        outer[1],
        MatchupView {
            left_name: &feedback.left_name,
            right_name: &feedback.right_name,
            selected_fill_percentage: fill_percentage,
            selected_side: Some(feedback.selected_side),
            comparisons: feedback.comparisons + 1,
        },
    );
}

/// Draws the comparison panes and footer using either a neutral or animated layout.
fn render_matchup(
    frame: &mut ratatui::Frame<'_>,
    body_area: Rect,
    footer_area: Rect,
    view: MatchupView<'_>,
) {
    let (left_percentage, right_percentage) = match view.selected_side {
        Some(Side::Left) => (
            view.selected_fill_percentage,
            100 - view.selected_fill_percentage,
        ),
        Some(Side::Right) => (
            100 - view.selected_fill_percentage,
            view.selected_fill_percentage,
        ),
        None => (50, 50),
    };

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(left_percentage),
            Constraint::Percentage(right_percentage),
        ])
        .split(body_area);

    let left_style = pane_style();
    let right_style = pane_style();

    let left = Paragraph::new(Text::from(view.left_name))
        .block(
            Block::default()
                .title("Left")
                .borders(Borders::ALL)
                .border_style(left_style),
        )
        .style(left_style)
        .wrap(Wrap { trim: true });

    let right = Paragraph::new(Text::from(view.right_name))
        .block(
            Block::default()
                .title("Right")
                .borders(Borders::ALL)
                .border_style(right_style),
        )
        .style(right_style)
        .wrap(Wrap { trim: true });

    let status_message = match view.selected_side {
        Some(Side::Left) => {
            format!(
                "Comparisons: {}    Selected left    Esc skip    Backspace/Delete undo    q quit",
                view.comparisons
            )
        }
        Some(Side::Right) => {
            format!(
                "Comparisons: {}    Selected right    Esc skip    Backspace/Delete undo    q quit",
                view.comparisons
            )
        }
        None => format!(
            "Comparisons: {}    <- choose left    -> choose right    Esc skip    Backspace/Delete undo    q quit",
            view.comparisons
        ),
    };

    let status = Paragraph::new(vec![Line::from(status_message)])
        .block(Block::default().title("Status").borders(Borders::ALL));

    frame.render_widget(left, columns[0]);
    frame.render_widget(right, columns[1]);
    frame.render_widget(status, footer_area);
}

/// Returns the shared pane style used during normal rendering and animation.
fn pane_style() -> Style {
    Style::default().add_modifier(Modifier::BOLD)
}
