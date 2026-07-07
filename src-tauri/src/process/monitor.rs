use std::time::Duration;

use serde::Serialize;
use sysinfo::{ProcessesToUpdate, System};
use tauri::{AppHandle, Emitter, Manager};
use tokio::time::sleep;

/// The actual League of Legends game client, not the launcher/patcher.
const LOL_PROCESS_NAME: &str = "League of Legends.exe";
const POLL_INTERVAL: Duration = Duration::from_millis(1500);
/// Number of consecutive polls the process must be seen before we treat it as
/// "really running" rather than a launcher flash or false positive.
const CONFIRM_POLLS: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GameState {
    Idle,
    Detecting,
    Recording,
    Ended,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorStatus {
    pub state: GameState,
    pub process_found: bool,
    pub pid: Option<u32>,
}

/// Spawns the background process-monitor task. If the monitor loop ever
/// panics, it is logged and restarted after a short delay instead of taking
/// down the whole app.
pub fn spawn(app_handle: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            let handle = app_handle.clone();
            let result = tauri::async_runtime::spawn(async move {
                run_loop(handle).await;
            })
            .await;

            if let Err(err) = result {
                eprintln!("[process-monitor] task stopped unexpectedly: {err:?}, restarting");
                let _ = app_handle.emit("monitor-error", err.to_string());
                sleep(Duration::from_secs(2)).await;
            }
        }
    });
}

/// Side effects the state machine wants performed for this poll. Kept
/// separate from `next_state` so the transition logic can be unit tested
/// without a real `AppHandle` or OS process table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StateEvent {
    None,
    GameStarted,
    GameEnded,
}

/// Pure state-machine step: given the current state, the debounce counter,
/// and whether the process was seen this poll, returns the next state, the
/// updated debounce counter, and any event that should be emitted.
fn next_state(state: GameState, confirm_count: u32, process_found: bool) -> (GameState, u32, StateEvent) {
    match (state, process_found) {
        (GameState::Idle, true) => (GameState::Detecting, 1, StateEvent::None),
        (GameState::Detecting, true) => {
            let confirm_count = confirm_count + 1;
            if confirm_count >= CONFIRM_POLLS {
                (GameState::Recording, confirm_count, StateEvent::GameStarted)
            } else {
                (GameState::Detecting, confirm_count, StateEvent::None)
            }
        }
        (GameState::Detecting, false) => (GameState::Idle, 0, StateEvent::None),
        (GameState::Recording, true) => (GameState::Recording, confirm_count, StateEvent::None),
        (GameState::Recording, false) => (GameState::Ended, confirm_count, StateEvent::GameEnded),
        (GameState::Ended, _) => (GameState::Idle, 0, StateEvent::None),
        (GameState::Idle, false) => (GameState::Idle, 0, StateEvent::None),
    }
}

async fn run_loop(app_handle: AppHandle) {
    let mut system = System::new();
    let mut state = GameState::Idle;
    let mut confirm_count: u32 = 0;

    loop {
        system.refresh_processes(ProcessesToUpdate::All, true);

        let found = system
            .processes()
            .values()
            .find(|process| process.name().to_string_lossy() == LOL_PROCESS_NAME);
        let process_found = found.is_some();
        let pid = found.map(|process| process.pid().as_u32());

        let event;
        (state, confirm_count, event) = next_state(state, confirm_count, process_found);

        match event {
            StateEvent::GameStarted => {
                println!("[process-monitor] League of Legends.exe confirmed (pid {pid:?}), recording");
                let _ = app_handle.emit("game-started", pid);

                if let Some(pid) = pid {
                    let handle = app_handle.clone();
                    tauri::async_runtime::spawn(async move {
                        if let Err(err) = crate::recorder::service::start_recording(&handle, pid).await {
                            eprintln!("[recorder] failed to start recording: {err:?}");
                            let _ = handle.emit("recording-error", err.to_string());
                        }
                    });
                }
            }
            StateEvent::GameEnded => {
                println!("[process-monitor] League of Legends.exe terminated, ending recording");
                let _ = app_handle.emit("game-ended", ());

                let handle = app_handle.clone();
                tauri::async_runtime::spawn(async move {
                    match crate::recorder::service::stop_recording(&handle).await {
                        Ok(Some(session)) => {
                            let session_path = session.path.clone();
                            let _ = handle.emit("recording-saved", session);

                            if let Some(window) = handle.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }

                            match crate::recorder::clips::extract_all_for_session(
                                &handle,
                                &session_path,
                            )
                            .await
                            {
                                Ok(clips) => {
                                    println!(
                                        "[clips] extracted {} clip(s) for {}",
                                        clips.len(),
                                        session_path
                                    );
                                    let _ = handle.emit("clips-ready", session_path);
                                }
                                Err(err) => {
                                    eprintln!("[clips] failed to extract clips: {err:?}");
                                }
                            }
                        }
                        Ok(None) => {}
                        Err(err) => {
                            eprintln!("[recorder] failed to stop recording: {err:?}");
                            let _ = handle.emit("recording-error", err.to_string());
                        }
                    }
                });
            }
            StateEvent::None => {}
        }

        let _ = app_handle.emit(
            "monitor-status",
            MonitorStatus {
                state,
                process_found,
                pid,
            },
        );

        sleep(POLL_INTERVAL).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs a sequence of `process_found` polls through the state machine and
    /// returns the (state, event) observed after each poll.
    fn simulate(polls: &[bool]) -> Vec<(GameState, StateEvent)> {
        let mut state = GameState::Idle;
        let mut confirm_count = 0;
        polls
            .iter()
            .map(|&found| {
                let event;
                (state, confirm_count, event) = next_state(state, confirm_count, found);
                (state, event)
            })
            .collect()
    }

    #[test]
    fn stays_idle_when_process_never_seen() {
        let result = simulate(&[false, false, false]);
        assert!(result.iter().all(|(s, _)| *s == GameState::Idle));
    }

    #[test]
    fn requires_two_consecutive_polls_before_recording() {
        let result = simulate(&[true, true]);
        assert_eq!(result[0].0, GameState::Detecting);
        assert_eq!(result[0].1, StateEvent::None);
        assert_eq!(result[1].0, GameState::Recording);
        assert_eq!(result[1].1, StateEvent::GameStarted);
    }

    #[test]
    fn a_single_flash_does_not_trigger_recording() {
        // Simulates a launcher process that briefly matches the name once
        // then disappears before the debounce window confirms it.
        let result = simulate(&[true, false, false]);
        assert!(result.iter().all(|(_, e)| *e != StateEvent::GameStarted));
        assert_eq!(result.last().unwrap().0, GameState::Idle);
    }

    #[test]
    fn emits_game_ended_when_process_disappears_while_recording() {
        let result = simulate(&[true, true, true, false]);
        assert_eq!(result[1].1, StateEvent::GameStarted);
        assert_eq!(result[3].0, GameState::Ended);
        assert_eq!(result[3].1, StateEvent::GameEnded);
    }

    #[test]
    fn returns_to_idle_and_can_detect_a_new_match_after_ended() {
        // After `Ended` the machine resets to `Idle` for one poll before it
        // can start re-confirming a fresh match.
        let result = simulate(&[true, true, false, true, true, true]);
        assert_eq!(result[1].1, StateEvent::GameStarted);
        assert_eq!(result[2].0, GameState::Ended);
        assert_eq!(result[3].0, GameState::Idle);
        assert_eq!(result[4].0, GameState::Detecting);
        assert_eq!(result[5].1, StateEvent::GameStarted);
    }
}
