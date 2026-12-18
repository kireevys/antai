use antai_core::{Simulation, SimulationPlugin, TICKS_PER_SECOND};
use bevy_app::App;
use bevy_time::{TimePlugin, TimeUpdateStrategy};
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let seed = args.next().map(|arg| arg.parse()).transpose()?.unwrap_or(0);
    let ticks = args
        .next()
        .map(|arg| arg.parse())
        .transpose()?
        .unwrap_or(u64::from(TICKS_PER_SECOND));
    if args.next().is_some() {
        return Err("usage: antai_sim [seed] [ticks]".into());
    }
    let mut app = App::new();
    app.add_plugins((TimePlugin, SimulationPlugin { seed }))
        .insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
    // The first update establishes Bevy's time origin.
    app.update();
    for _ in 0..ticks {
        app.update();
    }
    let simulation = app.world().resource::<Simulation>();
    writeln!(
        io::stdout().lock(),
        "seed={} tick={}",
        simulation.seed,
        simulation.tick
    )?;
    Ok(())
}
