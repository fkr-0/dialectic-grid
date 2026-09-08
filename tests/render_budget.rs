use std::time::{Duration, Instant};

use dialectic_grid::command::Command;
use dialectic_grid::render::{render_with_options, RenderOptions};
use dialectic_grid::Game;

const FRAMES: u32 = 256;
const FRAME_BUDGET: Duration = Duration::from_millis(16);

#[test]
fn terminal_render_average_stays_inside_sixteen_millisecond_budget() {
    let mut game = Game::starter();
    let options = RenderOptions::new(120, 32, true);

    // Warm allocations/cache paths before timing. Gameplay mutation between frames
    // keeps this representative of the real render loop rather than one static frame.
    let _ = render_with_options(&game, options);
    let start = Instant::now();
    let mut rendered_bytes = 0_usize;
    for frame in 0..FRAMES {
        game.execute(if frame % 2 == 0 {
            Command::Move(1, 0)
        } else {
            Command::Move(-1, 0)
        });
        rendered_bytes = rendered_bytes.saturating_add(render_with_options(&game, options).len());
    }
    let elapsed = start.elapsed();
    let total_budget = FRAME_BUDGET.saturating_mul(FRAMES);

    assert!(rendered_bytes > 0);
    assert!(
        elapsed < total_budget,
        "render loop exceeded average 16ms frame budget: {elapsed:?} for {FRAMES} frames (budget {total_budget:?})"
    );
}
