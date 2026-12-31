# CLI and TUI shells: clap and ratatui

A command (`src/adapters/inbound/cli/`) or a screen (`src/tui/`) is an entry boundary, like an HTTP route. Both call the same flow. `std::process::exit`, `println!` and `std::env` stay out of `domain/`, `application/` and `tui/**/state.rs`.

## Command (`src/adapters/inbound/cli/cancel_order.rs`)

```rust
use std::io::{self, Write};

use clap::Args;

use crate::application::orders::flows::cancel::cancel_order_flow::{
    CancelOrderError, CancelOrderFlow,
};
use crate::domain::orders::decisions::cancel_order::CancelRejected;
use crate::domain::orders::models::order::{CustomerId, Order};

#[derive(Debug, Args)]
pub struct CancelOrderArgs {
    /// Order identifier
    pub order_id: String,
    /// Format output as JSON
    #[arg(long)]
    pub json: bool,
}

pub async fn run(
    args: &CancelOrderArgs,
    actor: &CustomerId,
    flow: &CancelOrderFlow,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    let outcome = flow.execute(actor, &args.order_id).await;
    render(outcome, args.json, out, err)
}

/// Writes the outcome and returns the process exit code.
pub fn render(
    outcome: Result<Order, CancelOrderError>,
    json: bool,
    out: &mut impl Write,
    err: &mut impl Write,
) -> io::Result<u8> {
    match outcome {
        Ok(order) => {
            let id = order.id.get();
            if json {
                writeln!(out, "{}", serde_json::json!({ "id": id, "status": "cancelled" }))?;
            } else {
                writeln!(out, "Order {id} cancelled.")?;
            }
            Ok(0)
        }
        Err(error) => {
            let (code, exit_code) = describe(&error);
            if json {
                writeln!(err, "{}", serde_json::json!({ "error": code }))?;
            } else {
                writeln!(err, "Error: {code}")?;
            }
            Ok(exit_code)
        }
    }
}

pub fn describe(error: &CancelOrderError) -> (&'static str, u8) {
    match error {
        CancelOrderError::InvalidInput(_) => ("invalid_order_id", 2),
        CancelOrderError::NotFound => ("order_not_found", 3),
        CancelOrderError::Rejected(CancelRejected::AlreadyShipped) => ("already_shipped", 5),
        CancelOrderError::Rejected(CancelRejected::AlreadyCancelled) => ("already_cancelled", 5),
        CancelOrderError::Conflict => ("concurrent_update", 5),
        CancelOrderError::Infrastructure(_) => ("unavailable", 75), // EX_TEMPFAIL
    }
}
```

- The adapter writes to `impl Write` and returns the exit code, so tests check stdout, stderr and code in memory. `println!` would also panic when the reader closes the pipe (`mycli ... | head`); `writeln!` returns the error.
- Keep `order_id: String` in `Args`. A clap `value_parser` would validate the id for the CLI only, and the flow must validate it for every entry point.
- clap exits with code 2 on usage errors, which matches `invalid_order_id`.

## Bootstrap (`src/bootstrap/cli.rs`)

```rust
/// Single error boundary: anything unexpected becomes one redacted line and exit code 75.
pub async fn main() -> ExitCode {
    let cli = Cli::parse(); // usage errors exit with code 2
    match run(cli).await {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            tracing::debug!(?error, "unhandled CLI failure");
            let _ = writeln!(io::stderr(), "Error: service temporarily unavailable");
            ExitCode::from(75)
        }
    }
}

async fn run(cli: Cli) -> anyhow::Result<u8> {
    let Some(actor) = load_session(&cli.session)? else {
        writeln!(io::stderr(), "Error: unauthorized")?;
        return Ok(4);
    };
    let pool = PgPoolOptions::new()
        .acquire_timeout(Duration::from_secs(3)) // the default is 30 s
        .connect_lazy(&cli.database_url)
        .context("database url")?;
    let flow = CancelOrderFlow::new(OrderStore::new(pool));
    let (mut out, mut err) = (io::stdout(), io::stderr());
    match cli.command {
        Command::Cancel(args) => {
            Ok(cancel_order::run(&args, &actor, &flow, &mut out, &mut err).await?)
        }
        Command::CancelInteractive { order_id } => {
            let mut terminal = ratatui::try_init()?;
            let finished = screen::run(&mut terminal, next_key, &flow, &actor, &order_id).await;
            ratatui::restore(); // before `?`, or an error leaves the terminal in raw mode
            match finished? {
                CancelScreen::Done(order) => {
                    Ok(cancel_order::render(Ok(order), false, &mut out, &mut err)?)
                }
                CancelScreen::Failed(error) => {
                    Ok(cancel_order::render(Err(error), false, &mut out, &mut err)?)
                }
                CancelScreen::Confirm | CancelScreen::Submitting | CancelScreen::Aborted => Ok(1),
            }
        }
    }
}
```

`main` returns `ExitCode` instead of calling `process::exit`, which skips destructors. Set `acquire_timeout` on the pool: with the 30 s default, a CLI looks frozen when the database is down.

## ratatui

Split each screen into pure state and a shell loop.

### State (`src/tui/cancel_order/state.rs`)

```rust
//! Pure screen state: no ratatui, no crossterm, no I/O.
#![deny(clippy::disallowed_methods, clippy::disallowed_macros, clippy::disallowed_types)]

use crate::application::orders::flows::cancel::cancel_order_flow::CancelOrderError;
use crate::domain::orders::models::order::Order;

#[derive(Debug)]
pub enum CancelScreen {
    Confirm,
    Submitting,
    Done(Order),
    Failed(CancelOrderError),
    Aborted,
}

#[derive(Debug)]
pub enum CancelEvent {
    Confirmed,
    Declined,
    Resolved(Result<Order, CancelOrderError>),
}

pub fn update(state: CancelScreen, event: CancelEvent) -> CancelScreen {
    match (state, event) {
        (CancelScreen::Confirm, CancelEvent::Confirmed) => CancelScreen::Submitting,
        (CancelScreen::Confirm, CancelEvent::Declined) => CancelScreen::Aborted,
        (CancelScreen::Submitting, CancelEvent::Resolved(Ok(order))) => CancelScreen::Done(order),
        (CancelScreen::Submitting, CancelEvent::Resolved(Err(e))) => CancelScreen::Failed(e),
        // Every other pair leaves the screen unchanged; states are listed so a new one must decide.
        (state @ CancelScreen::Confirm, CancelEvent::Resolved(_))
        | (state @ CancelScreen::Submitting, CancelEvent::Confirmed | CancelEvent::Declined)
        | (state @ (CancelScreen::Done(_) | CancelScreen::Failed(_) | CancelScreen::Aborted), _) => {
            state
        }
    }
}
```

The last arm lists the states instead of using `_`, so a new state must decide what each event does.

### Screen (`src/tui/cancel_order/screen.rs`)

```rust
/// Runs the screen to a final state. `next_key` is a parameter so tests can script keystrokes.
pub async fn run<B>(
    terminal: &mut Terminal<B>,
    mut next_key: impl FnMut() -> io::Result<KeyCode>,
    flow: &CancelOrderFlow,
    actor: &CustomerId,
    raw_order_id: &str,
) -> io::Result<CancelScreen>
where
    B: Backend<Error: Error + Send + Sync + 'static>,
{
    let mut state = CancelScreen::Confirm;
    loop {
        terminal.draw(|frame| render(frame, &state, raw_order_id)).map_err(io::Error::other)?;
        let event = match state {
            CancelScreen::Confirm => {
                let key = next_key()?;
                if key == KeyCode::Char('y') {
                    CancelEvent::Confirmed
                } else if key == KeyCode::Char('n') || key == KeyCode::Esc {
                    CancelEvent::Declined
                } else {
                    continue;
                }
            }
            CancelScreen::Submitting => {
                CancelEvent::Resolved(flow.execute(actor, raw_order_id).await)
            }
            CancelScreen::Done(_) | CancelScreen::Failed(_) | CancelScreen::Aborted => {
                return Ok(state);
            }
        };
        state = update(state, event);
    }
}

fn render(frame: &mut Frame, state: &CancelScreen, raw_order_id: &str) {
    let text = match state {
        CancelScreen::Confirm => format!("Cancel order #{raw_order_id}? [y/n]"),
        CancelScreen::Submitting => "Cancelling...".to_owned(),
        CancelScreen::Done(order) => format!("Cancelled #{}", order.id.get()),
        CancelScreen::Failed(error) => format!("Failed: {error}"),
        CancelScreen::Aborted => "Aborted.".to_owned(),
    };
    frame.render_widget(text, frame.area());
}
```

- `run` returns the final state and `bootstrap/` turns it into output and an exit code, so `tui/` does not import `adapters/`.
- Import crossterm as `ratatui::crossterm`; a separate dependency can resolve to another version, whose types do not match.
- Restore the terminal before propagating an error. `ratatui::try_init` also installs a panic hook that restores it.
- This loop blocks on input while it waits for a key and awaits the flow while it submits. That fits confirm-and-run screens. For a spinner or cancellation during the call, use crossterm's `EventStream` with `tokio::select!`, and keep `update` as it is.

### Tests

`update` needs plain unit tests only. For the screen, script the keys and compare the buffer:

```rust
#[tokio::test]
async fn tui_confirms_then_reports_the_flow_outcome() {
    let pool = sqlx::postgres::PgPoolOptions::new()
        .connect_lazy("postgres://nobody@127.0.0.1:1/none")
        .unwrap();
    let flow = CancelOrderFlow::new(OrderStore::new(pool));
    let actor = CustomerId::try_from("alice".to_owned()).unwrap();
    let mut terminal = Terminal::new(TestBackend::new(44, 1)).unwrap();
    let mut keys = [KeyCode::Char('x'), KeyCode::Char('y')].into_iter();

    let end = screen::run(&mut terminal, || Ok(keys.next().unwrap()), &flow, &actor, "abc")
        .await
        .unwrap();

    assert!(matches!(end, CancelScreen::Failed(CancelOrderError::InvalidInput(_))));
    terminal.backend().assert_buffer_lines(["Failed: order id must be a positive integer "]);
}
```
