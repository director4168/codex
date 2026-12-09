// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
// Release builds exceed rustc's default query depth when laying out the async
// MessageProcessor::handle_initialized_client_request future.
#![recursion_limit = "256"]

use clap::CommandFactory;
use clap::FromArgMatches;
use clap::Parser;

mod standalone_help;
use codex_arg0::Arg0DispatchPaths;
use codex_arg0::arg0_dispatch_or_else;
use codex_config::LoaderOverrides;
use codex_tui::Cli;
use codex_tui::ExitReason;
use codex_tui::run_main;
use codex_utils_cli::CliConfigOverrides;
use std::io::Write;

#[derive(Parser, Debug)]
struct TopCli {
    #[clap(flatten)]
    config_overrides: CliConfigOverrides,

    #[clap(flatten)]
    inner: Cli,
}

fn main() -> anyhow::Result<()> {
    codex_build_info::initialize!();
    arg0_dispatch_or_else(|arg0_paths: Arg0DispatchPaths| async move {
        let mut command = standalone_help::localize(TopCli::command());
        let matches = command
            .clone()
            .get_matches_from(standalone_help::normalize_args(std::env::args_os()));
        let top_cli = TopCli::from_arg_matches(&matches)
            .unwrap_or_else(|error| error.format(&mut command).exit());
        let mut inner = top_cli.inner;
        inner.shared.override_usage =
            codex_utils_cli::OverrideUsage::capture(&top_cli.config_overrides)
                .map_err(anyhow::Error::msg)?;
        inner
            .config_overrides
            .raw_overrides
            .splice(0..0, top_cli.config_overrides.raw_overrides);
        let exit_info = run_main(
            inner,
            arg0_paths,
            LoaderOverrides::default(),
            /*explicit_remote_endpoint*/ None,
        )
        .await?;
        let is_fatal = match &exit_info.exit_reason {
            ExitReason::Fatal(message) => {
                eprintln!("错误：{message}");
                true
            }
            ExitReason::UserRequested | ExitReason::TurnInterrupted => false,
        };

        exit_info.print_exit_messages();
        if is_fatal {
            std::io::stdout().flush()?;
            std::process::exit(1);
        }
        Ok(())
    })
}
