use color_eyre::eyre::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{
        Axis, Block, Borders, Cell, Chart, Dataset, Gauge, List, ListItem, Paragraph, Row, Table,
    },
    Frame, Terminal,
};
use std::{
    io,
    time::{Duration, Instant},
};
use sysinfo::{CpuExt, System, SystemExt};

struct App {
    system: System,
    cpu_history: Vec<(f64, f64)>,
    start_time: Instant,
    last_tick: Instant,
}

impl App {
    fn new() -> App {
        let mut system = System::new_all();
        system.refresh_all();
        App {
            system,
            cpu_history: Vec::new(),
            start_time: Instant::now(),
            last_tick: Instant::now(),
        }
    }

    fn on_tick(&mut self) {
        self.system.refresh_cpu();
        self.system.refresh_memory();
        let cpu_usage = self.system.global_cpu_info().cpu_usage() as f64;
        let elapsed = self.start_time.elapsed().as_secs_f64();
        
        self.cpu_history.push((elapsed, cpu_usage));
        if self.cpu_history.len() > 100 {
            self.cpu_history.remove(0);
        }
        self.last_tick = Instant::now();
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;
    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // create app and run it
    let app = App::new();
    let res = run_app(&mut terminal, app);

    // restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, mut app: App) -> io::Result<()> {
    let tick_rate = Duration::from_millis(250);
    loop {
        terminal.draw(|f| ui(f, &app))?;

        let timeout = tick_rate
            .checked_sub(app.last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));
        if crossterm::event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if let KeyCode::Char('q') = key.code {
                    return Ok(());
                }
            }
        }
        if app.last_tick.elapsed() >= tick_rate {
            app.on_tick();
        }
    }
}

fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(f.size());

    // Title Block
    let title = Paragraph::new(Line::from(vec![
        Span::styled(" SPECTRAL PATHFINDER ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::styled(" v0.1.0 ", Style::default().fg(Color::DarkGray)),
    ]))
    .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Cyan)));
    f.render_widget(title, chunks[0]);

    // Main Content
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(chunks[1]);

    // Left Panel: Stats and Info
    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(main_chunks[0]);

    // Memory Gauge
    let total_mem = app.system.total_memory() as f64;
    let used_mem = app.system.used_memory() as f64;
    let mem_percentage = (used_mem / total_mem * 100.0) as u16;
    
    let mem_gauge = Gauge::default()
        .block(Block::default().title(" MEMORY USAGE ").borders(Borders::ALL))
        .gauge_style(Style::default().fg(Color::Magenta))
        .percent(mem_percentage);
    f.render_widget(mem_gauge, left_chunks[0]);

    // Process List (Simplified for demo)
    let processes: Vec<ListItem> = app.system.processes().values().take(10).map(|p| {
        ListItem::new(format!("{:<20} | {:>10}", p.name(), p.cpu_usage()))
    }).collect();
    let process_list = List::new(processes)
        .block(Block::default().title(" ACTIVE PROCESSES (TOP 10) ").borders(Borders::ALL))
        .style(Style::default().fg(Color::White));
    f.render_widget(process_list, left_chunks[1]);

    // Right Panel: CPU Chart
    let x_bounds = [app.cpu_history.first().map(|p| p.0).unwrap_or(0.0), app.cpu_history.last().map(|p| p.0).unwrap_or(100.0)];
    let dataset = Dataset::default()
        .name("CPU %")
        .marker(symbols::Marker::Braille)
        .style(Style::default().fg(Color::Yellow))
        .data(&app.cpu_history);

    let chart = Chart::new(vec![dataset])
        .block(Block::default().title(" RESOURCE SPECTRUM (CPU) ").borders(Borders::ALL))
        .x_axis(Axis::default().title("Time").bounds(x_bounds))
        .y_axis(Axis::default().title("Usage").bounds([0.0, 100.0]));
    f.render_widget(chart, main_chunks[1]);

    // Help Block
    let help = Paragraph::new("Press [q] to Exit | [s] Settings | [n] Network Mode")
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::NONE));
    f.render_widget(help, chunks[2]);
}
