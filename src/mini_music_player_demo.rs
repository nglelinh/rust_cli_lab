// Mini Music Player UI Demo (no audio)
// Features: Play/Pause, progress bar, track list
// Teaches: State sync, UI composition

use gpui::*;

const TRACKS: &[&str] = &[
    "Track 1 - Sunrise",
    "Track 2 - Chill",
    "Track 3 - Night Drive",
    "Track 4 - Focus",
];

struct MusicPlayerState {
    playing: bool,
    progress: f32,
    track: usize,
}

impl MusicPlayerState {
    fn new() -> Self {
        Self {
            playing: false,
            progress: 0.0,
            track: 0,
        }
    }
}

fn mini_music_player_app(cx: &mut WindowContext) {
    let state = cx.state(|| MusicPlayerState::new());
    let state_handle = state.handle();
    // Simulate progress
    cx.spawn(async move {
        loop {
            gpui::timeout(std::time::Duration::from_millis(200)).await;
            state_handle.mutate(|s| {
                if s.playing {
                    s.progress += 0.01;
                    if s.progress >= 1.0 {
                        s.progress = 0.0;
                        s.track = (s.track + 1) % TRACKS.len();
                    }
                }
            });
        }
    });
    cx.column(|cx| {
        cx.text("Mini Music Player").heading();
        cx.text(TRACKS[state.track]);
        cx.row(|cx| {
            if cx.button(if state.playing { "Pause" } else { "Play" }).clicked() {
                state.playing = !state.playing;
            }
            cx.text(format!("{:.0}%", state.progress * 100.0));
        });
        cx.boxed(|cx| {
            cx.size(200.0, 10.0);
            cx.background("#eee");
            cx.boxed(|cx| {
                cx.size(200.0 * state.progress, 10.0);
                cx.background("#4caf50");
            });
        });
        cx.text("Tracks:");
        for (i, t) in TRACKS.iter().enumerate() {
            if cx.button(t).selected(i == state.track).clicked() {
                state.track = i;
                state.progress = 0.0;
            }
        }
    });
}

pub fn run_mini_music_player_demo() {
    App::new().run(mini_music_player_app);
}
